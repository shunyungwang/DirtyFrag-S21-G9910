# KernelSU kernel module for Samsung SM-G9910 (non-GKI 5.4)

Kernel module source for the Galaxy S21 SM-G9910 vendor kernel
`5.4.274-qgki-30957850-abG9910ZHSGHZB1` (firmware G9910ZHSGHZB1). It adds a
non-GKI 5.4 target with data-only Samsung DEFEX/RKP handling (no kprobes or
text patching) alongside the GKI code in `../kernel/` (from diabl0w/KernelSU,
see the root `README.md`).

The prebuilt module is embedded in `ksud` as
`../userspace/ksud/bin/aarch64/samsung-g9910_kernelsu.ko` and loaded by
`ksud late-load --kmi samsung-g9910`. It is built with:

- `CONFIG_KSU=m CONFIG_KSU_S21_54=y CONFIG_KSU_SAMSUNG_KDP=y`
- `CONFIG_KSU_SAMSUNG_RKP=y CONFIG_KSU_SAMSUNG_DEFEX=y CONFIG_KSU_SAMSUNG_NO_PATCH_TEXT=y`
- `KSU_VERSION=32601 KSU_MANAGER_PACKAGE=me.weishu.kernelsu`
- debug manager certificate DER size `0x2E8`, SHA-256
  `31f7649d33b53bd7df2c33e1f2c35ea38069caf579f4f9ddd150c4b029e9baad`

Example build against a prepared kernel tree (`O=` output directory built
with the device config, its `include/config/kernel.release` set to the stock
vermagic):

```sh
PATH=/root/s21/toolchains/clang-r383902/bin:$PATH \
make -C /root/s21/ktree O=/root/s21/out-dev ARCH=arm64 \
  LLVM=1 LLVM_IAS=1 CC=clang LD=ld.lld \
  CROSS_COMPILE=aarch64-linux-gnu- CLANG_TRIPLE=aarch64-linux-gnu- \
  HOSTCFLAGS=-Wno-error M=/root/s21/ksu-dev-src src=/root/s21/ksu-dev-src \
  CONFIG_KSU=m CONFIG_KSU_S21_54=y CONFIG_KSU_SAMSUNG_KDP=y \
  CONFIG_KSU_SAMSUNG_RKP=y CONFIG_KSU_SAMSUNG_DEFEX=y \
  CONFIG_KSU_SAMSUNG_NO_PATCH_TEXT=y \
  KSU_VERSION=32601 KSU_MANAGER_PACKAGE=me.weishu.kernelsu \
  KSU_EXPECTED_SIZE=0x2E8 \
  KSU_EXPECTED_HASH=31f7649d33b53bd7df2c33e1f2c35ea38069caf579f4f9ddd150c4b029e9baad \
  modules
```

Two manager builds are supported by the same module tree:

- **KernelSU (diabl0w/KernelSU) Manager 32601** - the default build above
  (`KSU_VERSION=32601 KSU_MANAGER_PACKAGE=me.weishu.kernelsu`). This variant is
  embedded in `KernelSU-main`'s `ksud`.
- **KernelSU-Next v3.4.2 Manager 33355** - built with
  `KSU_VERSION=33355 KSU_MANAGER_PACKAGE=com.rifsxd.ksunext
  KSU_VERSION_TAG=v3.4.2-samsung-g9910` and the same `KSU_EXPECTED_SIZE` /
  `KSU_EXPECTED_HASH` values. `KSU_MANAGER_PACKAGE` must be set here as well:
  both managers are signed with the same debug certificate, and the manager
  lookup accepts the first APK under `/data/app` that passes the certificate
  check. Without the pin, with both managers installed, this variant crowned
  `me.weishu.kernelsu` and the Next Manager showed "unsupported / not
  integrated"; with the pin only `com.rifsxd.ksunext` is accepted (the
  KernelSU build does the same with `me.weishu.kernelsu`).
  The Next Manager calls two extra ioctls, `KSU_IOCTL_GET_HOOK_MODE` (98,
  `Tracepoint` or `Kprobes`) and `KSU_IOCTL_GET_VERSION_TAG` (99,
  `KERNEL_SU_VERSION_TAG` from the `KSU_VERSION_TAG` make variable; default
  `samsung-g9910`); both are implemented in `supercall/dispatch.c`.
  Two more changes came from running the Next Manager on the phone:

  - `hook/syscall_hook_manager.c`: when `nokprobe=1` skips the sucompat
    kprobes, `samsung_sucompat_hook_init()` still calls `ksu_sucompat_init()`
    so the `su_compat` feature handler is registered. The `su` redirect runs
    from the `sys_enter` tracepoint, but without the handler
    `GET_FEATURE(su_compat)` reported unsupported and the Next Manager home
    screen showed "SU compat disabled".
  - `supercall/dispatch.c` `do_get_feature()`: feature ids outside
    `KSU_FEATURE_MAX` (the Next Manager asks for 6 and 10003) now report
    `supported = 0` instead of returning the uninitialised `supported` flag.

  This variant is embedded in
  `KernelSU-Next-main/userspace/ksud/bin/aarch64/samsung-g9910_kernelsu.ko`
  (549,416 bytes, sha256
  `2add388fdd77f9a8f1b8486d9a886e5cc9c714687afddafdcc59d3d0daa0ca8f`).
  KernelSU-Next's `uapi/feature.h` adds two feature flags this module does not
  implement (`KSU_FEATURE_SHELL_SU_ADB_ONLY = 6`, `KSU_FEATURE_AVC_SPOOF =
  10003`), and its toolkit prctl commands (`CHANGE_MANAGER_UID` and the other
  100xx/10x codes in its `uapi/supercall.h`) are not implemented either; the
  Next `ksud` and Manager do not call them, and the Manager lists the two flags
  as unsupported.

  Verified on the SM-G9910 (2026-12-23 and 2026-12-24, firmware
  `G9910ZHSGHZB1`): with both managers installed and KernelSU-Next picked in
  DirtyFrag, the Next Manager reports "工作中" / `LKM (GKI1)` / "越獄模式",
  version `v3.4.2-samsung-g9910 (33355-5)`, hook mode `Tracepoint`, 9
  superusers and 6 modules, without the "SU compat disabled" warning; after
  the soft reboot Zygisk Next and LSPosed start. The two-concurrent-soft-reboot
  race seen on 2026-12-23 (Zygisk Next wrote `Last injection failed!` and
  marked its module disabled) is handled in the Next `ksud`
  (`KernelSU-Next-main/userspace/ksud/src/soft_reboot.rs`): a single-instance
  `flock` on `/data/adb/ksu/soft-reboot.lock` refuses a second concurrent run
  (verified 2026-12-24: the second request was refused, the Zygisk Next switch
  stayed on and injection succeeded). This kernel module did not change for
  that fix; the rebuilt `ksud`, `libksud.so` and APK hashes are in the root
  `README.md`, section 6 (section 5 for the KernelSU-main build).

Strip debug sections only (keep the symbol table, which `ksuinit` uses to
relocate undefined symbols from `/proc/kallsyms`):

```sh
llvm-objcopy --strip-debug kernelsu.ko samsung-g9910_kernelsu.ko
```

The KernelSU-Next variant uses the same command with `KSU_VERSION=33355`,
`KSU_MANAGER_PACKAGE=com.rifsxd.ksunext` and
`KSU_VERSION_TAG=v3.4.2-samsung-g9910` in place of `KSU_VERSION=32601` and
`KSU_MANAGER_PACKAGE=me.weishu.kernelsu`; its prebuilt file is
`KernelSU-Next-main/userspace/ksud/bin/aarch64/samsung-g9910_kernelsu.ko`
(549,416 bytes, sha256
`2add388fdd77f9a8f1b8486d9a886e5cc9c714687afddafdcc59d3d0daa0ca8f`).
