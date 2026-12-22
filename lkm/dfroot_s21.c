// SPDX-License-Identifier: GPL-2.0
/*
 * DirtyFrag S21 (SM-G9910, G9910ZHSGHZB1) stage-1 LKM.
 *
 * Non-GKI vendor kernel 5.4.274-qgki-30957850-abG9910ZHSGHZB1:
 *  - CONFIG_MODVERSIONS=y, LTO + CFI, RKP protected text/rodata: no kprobe
 *    and no text patching.
 *  - SELinux enforcement reads the selinux_enforcing global int, so clear
 *    both the first two selinux_state bools and that int (data-.bss only).
 *  - CONFIG_STATIC_USERMODEHELPER routes UMH through a static helper; patch
 *    sub_info->path after setup, as the GKI module does.
 *  - DEFEX blocks UMH binaries unless /dpolicy has feature_umhbin_path for
 *    the path. Append it to a private copy of the secondary rules tree and
 *    repoint packed_rules_secondary (pure data, no text patch).
 *
 * The KASLR slide is derived from the runtime address of the exported
 * init_task symbol against this firmware's stock link address, then
 * kallsyms_lookup_name resolves the non-exported symbols by name.
 */
#include <linux/dcache.h>
#include <linux/errno.h>
#include <linux/fs.h>
#include <linux/init.h>
#include <linux/kernel.h>
#include <linux/kmod.h>
#include <linux/module.h>
#include <linux/namei.h>
#include <linux/sched/task.h>
#include <linux/string.h>
#include <linux/types.h>
#include <linux/umh.h>
#include <linux/vmalloc.h>

MODULE_LICENSE("GPL");
MODULE_DESCRIPTION("DFRoot S21 LKM");
MODULE_IMPORT_NS(VFS_internal_I_am_really_a_filesystem_and_am_NOT_a_driver);

/* Stock G9910ZHSGHZB1 link-time addresses (runtime = link + KASLR slide). */
#define S21_INIT_TASK_LINK	0xffffffc012d656c0UL
#define S21_KLN_LINK		0xffffffc0103df9ccUL
#define S21_KLN_PROLOGUE	0xd104c3ffU	/* sub sp, sp, #304 */

typedef unsigned long (*kln_t)(const char *name);

/* security/samsung/defex_lsm/include/defex_rules.h */
#define DP_FEAT_IS_FILE		1u
#define DP_FEAT_PED_EXCEPTION	8u
#define DP_FEAT_SAFEPLACE_PATH	32u
#define DP_FEAT_UMHBIN_PATH	2048u
#define DP_ROOT_NAME		16
#define DP_LOAD_SYSTEM_FIRST	0x04

static u16 dp_get16(const u8 *p)
{
	u16 v;

	memcpy(&v, p, 2);
	return v;
}

static void dp_set16(u8 *p, u16 v)
{
	memcpy(p, &v, 2);
}

/* Root item: bytes 2..5 are the u32 data_size. */
static u32 dp_root_size(const u8 *root)
{
	u32 v;

	memcpy(&v, root + 2, 4);
	return v;
}

static u32 dp_find_child(const u8 *blob, const u8 *parent,
			 const char *name, u16 l, u32 isz)
{
	u32 off = dp_get16(parent);
	u32 n;

	if (!off)
		return 0;
	for (n = 1; off; n++) {
		const u8 *it = blob + off;

		if (it[6] == l && !memcmp(it + isz, name, l))
			return off;
		off = dp_get16(it + 2);
		if (n > 8192)
			return 0;
	}
	return 0;
}

static u32 dp_append(u8 *blob, u32 cap, u32 *sz, u8 *parent,
		     const char *name, u16 l, u32 isz, u16 feature)
{
	u32 off = *sz;
	u8 *it;
	u32 first, sib;

	if (off > 0xfffe)
		return 0;
	if (*sz + isz + l > cap)
		return 0;
	it = blob + off;
	memset(it, 0, isz);
	dp_set16(it + 4, feature);
	it[6] = (u8)l;
	memcpy(it + isz, name, l);
	*sz += isz + l;

	first = dp_get16(parent);
	if (!first) {
		dp_set16(parent, (u16)off);
	} else {
		const u8 *c = blob + first;
		u32 n;

		for (n = 0; n < 8192; n++) {
			sib = dp_get16(c + 2);
			if (!sib)
				break;
			c = blob + sib;
		}
		dp_set16((u8 *)c + 2, (u16)off);
	}
	return off;
}

/* Whitelist one absolute path; the leaf gets leaf_feat. */
static int dp_whitelist(u8 *blob, u32 cap, u32 *sz, u32 isz,
			const char *path, u16 leaf_feat)
{
	const char *p = path;
	u8 *parent = blob;
	u32 off;

	if (*p != '/')
		return 0;
	p++;
	for (;;) {
		const char *sep = strchr(p, '/');
		size_t l = sep ? (size_t)(sep - p) : strlen(p);
		bool leaf = !sep;
		bool wild = sep && !sep[1];
		const char *tmp;

		if (!l || l > 255)
			return 0;
		if (!memcmp(p, "/", l))
			return 0;

		off = dp_find_child(blob, parent, p, (u16)l, isz);
		if (leaf && off) {
			u16 feat = dp_get16(blob + off + 4);

			feat |= leaf_feat;
			dp_set16(blob + off + 4, feat);
			return 1;
		}
		if (leaf) {
			off = dp_append(blob, cap, sz, parent, p, (u16)l, isz,
					leaf_feat);
		} else if (wild && off) {
			u16 feat = dp_get16(blob + off + 4);

			feat |= (u16)(DP_FEAT_PED_EXCEPTION |
				      DP_FEAT_SAFEPLACE_PATH);
			dp_set16(blob + off + 4, feat);
			return 1;
		} else if (!off) {
			off = dp_append(blob, cap, sz, parent, p, (u16)l, isz,
					wild ? (u16)(DP_FEAT_PED_EXCEPTION |
						     DP_FEAT_SAFEPLACE_PATH)
					     : 0);
		}
		if (!off)
			return 0;
		parent = blob + off;
		if (leaf || wild)
			return 1;

		tmp = p + l;
		p = *tmp ? tmp + 1 : tmp;
		if (!*p)
			return 0;
	}
}

static int s21_defex_add_umh(u8 *primary, u8 **secondary_sym,
			     const u32 *load_flags)
{
	/* The primary rules tree only covers the system/vendor trees; lookups
	 * for other paths (/data) fall back to the secondary tree when it
	 * exists, so whitelisting the bootstrap/ksud paths here is enough for
	 * both DEFEX safeplace (root exec from /data) and the hard PED check
	 * (task_defex_is_secured looks up feature_ped_exception by exe path). */
	static const struct {
		const char *path;
		u16 feat;
	} whitelist[] = {
		{ "/system/bin/sh",
		  (u16)(DP_FEAT_IS_FILE | DP_FEAT_PED_EXCEPTION |
			DP_FEAT_SAFEPLACE_PATH | DP_FEAT_UMHBIN_PATH) },
		{ "/data/user_de/0/df.root/bootstrap",
		  (u16)(DP_FEAT_IS_FILE | DP_FEAT_PED_EXCEPTION |
			DP_FEAT_SAFEPLACE_PATH) },
		{ "/data/user_de/0/df.root/ksud",
		  (u16)(DP_FEAT_IS_FILE | DP_FEAT_PED_EXCEPTION |
			DP_FEAT_SAFEPLACE_PATH) },
		{ "/data/adb/ksud",
		  (u16)(DP_FEAT_IS_FILE | DP_FEAT_PED_EXCEPTION |
			DP_FEAT_SAFEPLACE_PATH) },
		/* Directory wildcards (no IS_FILE bit): every descendant inherits
		 * PED and safeplace. Root shells need this for the manager's
		 * libksud.so under /data/app, modules under /data/adb, app helpers
		 * under /data/user*, and system commands under /system/bin. */
		{ "/data/",
		  (u16)(DP_FEAT_PED_EXCEPTION | DP_FEAT_SAFEPLACE_PATH) },
		{ "/system/bin/",
		  (u16)(DP_FEAT_PED_EXCEPTION | DP_FEAT_SAFEPLACE_PATH) },
		{ "/system/xbin/",
		  (u16)(DP_FEAT_PED_EXCEPTION | DP_FEAT_SAFEPLACE_PATH) },
		{ "/system_ext/bin/",
		  (u16)(DP_FEAT_PED_EXCEPTION | DP_FEAT_SAFEPLACE_PATH) },
		{ "/vendor/bin/",
		  (u16)(DP_FEAT_PED_EXCEPTION | DP_FEAT_SAFEPLACE_PATH) },
		{ "/apex/",
		  (u16)(DP_FEAT_PED_EXCEPTION | DP_FEAT_SAFEPLACE_PATH) },
		{ "/sbin/",
		  (u16)(DP_FEAT_PED_EXCEPTION | DP_FEAT_SAFEPLACE_PATH) },
	};
	u8 *src, *nbuf;
	u32 srcsz, isz, sz, cap;
	u16 root_next;
	unsigned int i;

	if (!primary || !secondary_sym)
		return -ENOENT;
	if (load_flags && (*load_flags & DP_LOAD_SYSTEM_FIRST))
		pr_warn("dfroot: DEFEX SYSTEM_FIRST set, secondary tree not used for /system\n");

	src = *secondary_sym ? *secondary_sym : primary;
	root_next = dp_get16(src);
	if (root_next < DP_ROOT_NAME)
		return -EINVAL;
	isz = root_next - DP_ROOT_NAME;
	srcsz = dp_root_size(src);
	if ((isz != 7 && isz != 39) || src[6] != DP_ROOT_NAME ||
	    memcmp(src + isz, "DEFEX_RULES_FILE", 16) != 0) {
		pr_warn("dfroot: DEFEX rules header mismatch (next=%u isz=%u size=%u)\n",
			root_next, isz, srcsz);
		return -EINVAL;
	}
	if (srcsz < isz * 4 || srcsz > 0xf000) {
		pr_warn("dfroot: DEFEX rules size out of range (%u)\n", srcsz);
		return -EINVAL;
	}

	cap = srcsz + 1024;
	if (cap > 0xfffe)
		cap = 0xfffe;
	nbuf = vmalloc(cap);
	if (!nbuf)
		return -ENOMEM;
	memcpy(nbuf, src, srcsz);
	memset(nbuf + srcsz, 0, cap - srcsz);
	sz = srcsz;

	for (i = 0; i < ARRAY_SIZE(whitelist); i++) {
		if (!dp_whitelist(nbuf, cap, &sz, isz, whitelist[i].path,
				  whitelist[i].feat)) {
			vfree(nbuf);
			pr_warn("dfroot: DEFEX whitelist failed for %s\n",
				whitelist[i].path);
			return -EINVAL;
		}
	}
	/* Root data_size: our tree is below 64K, high half stays zero. */
	memset(nbuf + 2, 0, 4);
	dp_set16(nbuf + 2, (u16)sz);
	smp_wmb();
	*secondary_sym = nbuf;
	smp_wmb();
	pr_info("dfroot: DEFEX secondary tree %u -> %u bytes (%s)\n",
		srcsz, sz, *secondary_sym == nbuf ? "installed" : "failed");
	return 0;
}

static int __init dfroot_init(void)
{
	unsigned long slide, kln_addr;
	kln_t kln_fn;
	u32 insn;
	u8 *selinux_state, *primary;
	int *selinux_enforcing;
	u8 **secondary_sym;
	u32 *load_flags;
	struct path p;
	struct subprocess_info *info;
	int ret;
	static const char sh[] = "/system/bin/sh";
	static const char bootstrap[] = "/data/user_de/0/df.root/bootstrap";
	static char cmd[256];
	static char *envp[] = { "PATH=/system/bin:/vendor/bin", NULL };
	static char *argv[] = { (char *)sh, "-c", cmd, NULL };

	slide = (unsigned long)&init_task - S21_INIT_TASK_LINK;
	if ((slide & 0xfffUL) || slide > 0x40000000UL) {
		pr_err("dfroot: bad KASLR slide %#lx\n", slide);
		return -EINVAL;
	}
	kln_addr = S21_KLN_LINK + slide;
	insn = READ_ONCE(*(volatile u32 *)kln_addr);
	if (insn != S21_KLN_PROLOGUE) {
		pr_err("dfroot: kln prologue mismatch at %#lx: %#x\n",
		       kln_addr, insn);
		return -EINVAL;
	}
	kln_fn = (kln_t)kln_addr;

	/* SELinux permissive: selinux_state.disabled/enforcing + global int. */
	selinux_state = (u8 *)(unsigned long)kln_fn("selinux_state");
	selinux_enforcing = (int *)(unsigned long)kln_fn("selinux_enforcing");
	if (!selinux_state || !selinux_enforcing) {
		pr_err("dfroot: SELinux symbols missing (%px, %px)\n",
		       selinux_state, selinux_enforcing);
		return -EINVAL;
	}
	WRITE_ONCE(selinux_state[0], 0);
	WRITE_ONCE(selinux_state[1], 0);
	WRITE_ONCE(*selinux_enforcing, 0);
	smp_wmb();
	pr_info("dfroot: SELinux permissive\n");

	/* Updating enforcing directly leaves the mmap status page at enforcing=1.
	 * libselinux's selinux_check_access() trusts that page, so init's property
	 * service keeps enforcing policy and rejects root writes such as lspd's
	 * ctl.start=artd. Sync the status page through the kernel helper. */
	{
		struct selinux_state;
		void (*status_setenforce)(struct selinux_state *, int) =
			(void (*)(struct selinux_state *, int))(unsigned long)
				kln_fn("selinux_status_update_setenforce");

		if (status_setenforce) {
			status_setenforce((struct selinux_state *)selinux_state, 0);
			pr_info("dfroot: SELinux status page enforcing=0\n");
		} else {
			pr_warn("dfroot: selinux_status_update_setenforce missing\n");
		}
	}

	/* Clear the runtime control bytes of the permissive DEFEX features
	 * (ignored if the stock kernel hard-codes the feature status). */
	{
		static const char *const defex_status[] = {
			"global_privesc_status",
			"global_safeplace_status",
			"global_integrity_status",
			"global_immutable_status",
		};
		unsigned int i;

		for (i = 0; i < ARRAY_SIZE(defex_status); i++) {
			u8 *st = (u8 *)(unsigned long)kln_fn(defex_status[i]);

			if (st)
				WRITE_ONCE(*st, 0);
		}
		pr_info("dfroot: DEFEX status bytes cleared\n");
	}

	/* DEFEX UMH whitelist in a private copy of the secondary tree. */
	primary = (u8 *)(unsigned long)kln_fn("packed_rules_primary");
	secondary_sym = (u8 **)(unsigned long)kln_fn("packed_rules_secondary");
	load_flags = (u32 *)(unsigned long)kln_fn("load_flags");
	ret = s21_defex_add_umh(primary, secondary_sym, load_flags);
	if (ret)
		pr_warn("dfroot: DEFEX dpolicy injection failed: %d\n", ret);

	/* Drop the spliced crash_dump64 page cache, like the GKI module. */
	if (kern_path("/apex/com.android.runtime/bin/crash_dump64",
		      LOOKUP_FOLLOW, &p) == 0) {
		invalidate_inode_pages2(p.dentry->d_inode->i_mapping);
		path_put(&p);
		pr_info("dfroot: cleared page cache for crash_dump64\n");
	} else {
		pr_warn("dfroot: kern_path failed for crash_dump64\n");
	}

	snprintf(cmd, sizeof(cmd),
		 "touch /dev/dfm0; echo -n 'u:r:init:s0' > /proc/self/attr/exec 2>/dev/null; "
		 "echo -n $? > /dev/dfa1; ( exec %s ); echo -n $? > /dev/dfa2",
		 bootstrap);
	info = call_usermodehelper_setup(sh, argv, envp, GFP_KERNEL,
					 NULL, NULL, NULL);
	if (!info) {
		pr_err("dfroot: call_usermodehelper_setup returned NULL\n");
		return -ENOMEM;
	}
	/* bypass CONFIG_STATIC_USERMODEHELPER_PATH */
	info->path = sh;
	ret = call_usermodehelper_exec(info, UMH_WAIT_EXEC);
	pr_info("dfroot: usermodehelper_exec returned %d\n", ret);

	/* intentionally fail init to unload immediately */
	return -ENODEV;
}

static void __exit dfroot_exit(void) {}

module_init(dfroot_init);
module_exit(dfroot_exit);
