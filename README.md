<div align="center"><img src="tools/icon-source.png" alt="DirtyFrag grenade logo" width="116" /><h1>DirtyFrag</h1> <p><strong>Root without unlocking. Gone after reboot.</strong></p><p>
  An ephemeral Android root utility powered by <strong>CVE-2026-43284</strong>.<br />
  Built for Samsung devices, with a <strong>One UI-inspired interface</strong>, KernelSU integration,<br />
  and no custom kernel or unlocked bootloader required on vulnerable devices.
</p><p <p align="center">
  <a href="https://github.com/shunyungwang/DirtyFrag-S21-G9910/releases/latest"><img src="https://img.shields.io/github/v/release/shunyungwang/DirtyFrag-S21-G9910?label=Release&color=brightgreen" alt="Release"></a>
  <img src="https://img.shields.io/badge/Android-12%2B-3DDC84?logo=android&logoColor=white" alt="Android 12+">
<img src="https://img.shields.io/badge/%F0%9F%94%B5-One%20UI%209-555" alt="One UI 9">
  <img src="https://img.shields.io/badge/SU-KernelSU-555" alt="KernelSU">
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/License-GPL--2.0--only-555" alt="GPL-2.0-only">
  </a>
</p><p>
  <a href="https://github.com/shunyungwang/DirtyFrag-S21-G9910/releases/latest"><strong>Download APK</strong></a>
  &nbsp;·&nbsp; <a href="https://github.com/shunyungwang/DirtyFrag-S21-G9910/issues">Report an issue</a>
  &nbsp;·&nbsp; <a href="https://github.com/diabl0w/DFRoot">Upstream DFRoot</a>
</p></div>

<p align="center"><b>English</b> | <a href="README.zh-TW.md">繁體中文</a></p>

> [!IMPORTANT]
Compatibility depends on the device's kernel and security patches. Root is **ephemeral**. The kernel module, `su` and any loaded modules are gone the moment the
> device reboots. A reboot always returns the phone to a clean, unrooted state - which is also the
> recovery path if a run goes wrong.

## Install

1. Install the DirtyFrag APK from [Releases](https://github.com/shunyungwang/DirtyFrag-S21-G9910/releases/latest).
2. Install an SU manager that **ships `libksud.so`**:
   - Samsung - **required**:
     - [diabl0w's KernelSU](https://github.com/diabl0w/KernelSU/releases)
   - Other:
     - [KernelSU](https://github.com/tiann/KernelSU/releases/latest)
     - [KernelSU-Next](https://github.com/KernelSU-Next/KernelSU-Next/releases/latest)
     - [KowSU](https://github.com/KOWX712/KernelSU/releases/latest)
     - [BakaSU](https://github.com/Baka-SU/BakaSU/releases/latest) (formerly ReSukiSU)
3. Open DirtyFrag, pick your manager in the **SU Manager** card, then press **Run exploit**.

> [!WARNING]
> Since 1.10 (upstream 3.2) DirtyFrag no longer bundles `ksud` - it is staged from the selected
> manager's own `libksud.so`. A manager that does not ship that library cannot give you root. The
> older advice to install a CI / Actions build of the manager no longer applies.

> [!NOTE]
> **Galaxy S21 (SM-G9910)**: this fork adds support for the non-GKI 5.4 vendor kernel
> (`5.4.274-qgki-30957850-abG9910ZHSGHZB1`). DirtyFrag embeds `dfroot-samsung-g9910-5.4.ko` and
> `bootstrap` passes `--kmi samsung-g9910` to `ksud late-load`. Two manager builds work with it:
> **KernelSU Manager 32601-5** (`samsung-g9910-v2.2`, `KernelSU-samsung-g9910-32601.apk`, built from
> `KernelSU-main/manager`) and **KernelSU-Next v3.4.2** (`v3.4.2-samsung-g9910`, code `33355`,
> package `com.rifsxd.ksunext`, `KernelSU-Next-samsung-g9910-33355.apk`, built from
> `KernelSU-Next-main/manager`); both are verified on the phone. Both are signed with the Android
> debug key that the embedded `kernelsu.ko` expects, so neither installs over an official KernelSU
> build. Each build's `kernelsu.ko` is pinned to its own manager package (`me.weishu.kernelsu` or
> `com.rifsxd.ksunext`), so the two managers can be installed side by side: pick the one you want
> root for in DirtyFrag's **SU Manager** card. Zygisk Next 1.5.3 and LSPosed 2.2.3 are verified
> working on this phone; how the pieces fit together is described in
> [Non-GKI kernel support](#non-gki-kernel-support-galaxy-s21-sm-g9910).

> [!NOTE]
> Pre-release builds of `master` are not published to Releases. Take the **`DFRoot`** artifact of the
> latest green [Build](https://github.com/shunyungwang/DirtyFrag-S21-G9910/actions/workflows/build.yml) run: it is a
> signed release build - the workflow restores the `KEYSTORE` secret into `app/keystore.jks` and runs
> `assembleRelease` - and inside the artifact the APK is at
> `app/build/outputs/apk/release/dirtyfrag.apk`. Tagged and untagged builds go through that same
> keystore step, so a `master` build carries the released app's signing key and installs over it as an
> update rather than a fresh install.

A fresh install of DirtyFrag gets a new Android UID, so the grant in the manager has to be given
again after every reinstall.

| DirtyFrag 1.19 (rooted) | KernelSU Manager 32601-5 | KernelSU-Next Manager 33355-5 | LSPosed Manager 2.2.3 |
| --- | --- | --- | --- |
| <img width="230" height="511" alt="DirtyFrag rooted on Galaxy S21 SM-G9910" src="docs/screenshots/dirtyfrag-s21.webp"> | <img width="230" height="511" alt="KernelSU Manager in jailbreak mode on Galaxy S21 SM-G9910" src="docs/screenshots/kernelsu-s21.webp"> | <img width="230" height="511" alt="KernelSU-Next Manager v3.4.2-samsung-g9910 in jailbreak mode on Galaxy S21 SM-G9910" src="docs/screenshots/kernelsu-next-s21.webp"> | <img width="230" height="511" alt="LSPosed Manager 2.2.3 enabled on Galaxy S21 SM-G9910" src="docs/screenshots/lsposed-s21.webp"> |

Screenshots taken on a Galaxy S21 SM-G9910 (non-GKI kernel 5.4, see [below](#non-gki-kernel-support-galaxy-s21-sm-g9910)).



## Features

- Choose your SU manager inside the app
- **Autorun** (start on boot), gated behind Expert mode, with a failed-run interlock that disables
  itself after a failed attempt so a bad run cannot boot-loop you
- **Auto reboot** (soft reboot) - since 1.11 (upstream 4.1) this works with every KernelSU
  derivative: `dfroot.ko` is unloaded after late-load and ksud's own `soft-reboot` is run
- **KernelSU Modules** on/off - works without root, applied by the kernel module before ksud starts
- RO Partition Protection
- Advanced log, with one tap to save it to Downloads
- **Odin** pill in the toolbar: its dot says whether the device will answer a download-mode request on
  this boot, and tapping it opens the three facts that decision is made from
- **Odin access you can write** - since 1.17, behind Expert mode and needing root: the **Recovery Writer**
  switch on that same pill authorises or clears download mode for the current boot by changing one
  authorisation byte in Samsung's vault, then reading it back to confirm the write actually took. The
  vendor clears that byte on its own schedule and a reboot drops DirtyFrag's root with it, so
  **Autorun Writer** asks for the same write again at every reroot
- When a newer release is published, the headline itself becomes a lime **Update** pill - one tap from the release
- **English, Simplified Chinese, Vietnamese UI**
- Shizuku not needed

## FAQ

**Q: Log says patching failed and that my device isn't vulnerable**

A: Sorry, there is no fix. Either:
  - your device's kernel is too new
  - your device manufacturer backported the official mitigation
  - [accidental mitigation](https://github.com/V4bel/dirtyfrag/issues/23#issuecomment-4405314290)
    (typically seen on kernel 6.1)

**Q: Log says "SUCCESS" or "ksud exited with error", but I don't have root**

A: Turn off **Auto reboot** on the Autorun card if it is enabled - a soft reboot that the manager
cannot complete leaves the loaded module unloaded again. Otherwise see
[upstream discussion 69](https://github.com/diabl0w/DFRoot/discussions/69).

**Q: I installed a module and now I can't launch root without crashing**

A: Set the **KernelSU Modules** card to Disabled and reroot. The switch works without root, which is
the point - it is the escape hatch when a module is the thing that is crashing the run.

**Q: Module + Autorun and now I am bootlooping**

A: Android usually detects the bootloop and offers Safe Mode; otherwise hold **Volume Down** during
boot. From Safe Mode turn Autorun off and set KernelSU Modules to Disabled, or just uninstall
DirtyFrag until you stabilise. If you cannot get far enough into the system, `adb uninstall df.root`
from any PC works on user builds without root.

**Q: The progress bar sits at 0 percent**

A: That is the app's log-marker mapping, not the exploit. The run window is 70 seconds - do not
re-run a "slow" run, the daemon may still be working.

**Q: How do I remove root cleanly?**

A: Before unrooting, use file manager with root and delete /data/adb/ksu, ksud, module residue.

## Building

```sh
JAVA_HOME="<Android Studio jbr>" ./gradlew assembleRelease
```

The APK is written to `app/build/outputs/apk/release/dirtyfrag.apk`.

Release builds are signed with `app/keystore.jks`, which is gitignored (the signing config expects
alias `dirtyfrag` and `dirtyfrag` for both passwords). Generate your own before building:

```sh
keytool -genkeypair -v -keystore app/keystore.jks -alias dirtyfrag \
  -keyalg RSA -keysize 2048 -validity 10000 \
  -storepass dirtyfrag -keypass dirtyfrag
```

The nine prebuilt kernel modules are committed under `app/src/main/jni/ko/`: eight GKI modules and
`dfroot-samsung-g9910-5.4.ko` for the Galaxy S21 SM-G9910 non-GKI 5.4 vendor kernel. Upstream
gitignores GKI modules and builds them per-KMI in CI; this fork commits them so a plain clone builds
without a DDK toolchain. The GKI ones are built by this repo's `Build` workflow (the `LKMs / <kmi>`
jobs) from the current `lkm/dfroot.c`, so they must be rebuilt whenever that file changes: run the
workflow, download the `df-lkm-<kmi>` artifacts and drop them in this directory. The S21 module is
built from `lkm/dfroot_s21.c`; `lkm/Makefile.s21` shows the kbuild invocation against the SM-G9910
kernel source tree and `out/` config. To build them yourself instead, use upstream's `make` / podman
DDK flow for GKI and the S21 toolchain for `dfroot_s21.c`.

## How it works

The Android kernel decrypts AES-CBC ESP packets directly into the page cache of files open for
`splice()`. By crafting `IV = AES_ECB_DEC(key, current_content) XOR desired_content`, any
16-byte-aligned block in a mapped shared library can be overwritten without write permission and
without copy-on-write.

The exploit uses this primitive to patch shellcode into `libc++.so` in the kernel's page cache. The
next privileged call to the hooked function runs the shellcode, which loads the kernel module via
`insmod`.

### Exploit chain

1. **IpSec transform** - the app allocates a `UdpEncapsulationSocket` plus an SPI and builds an
   AES-CBC/HMAC-SHA256 ESP transform through `IpSecManager`.
2. **splicehelper -> crash_dump64** - splicehelper is spliced into `crash_dump64` using the CBC
   primitive. `crash_dump64` runs in the `crash_dump` SELinux domain, which can open `vendor_file`
   labelled files that `untrusted_app` cannot read - the bridge we need.
3. **dfroot.ko -> vendor_file** - the kernel module is written through that bridge into a
   `vendor_file`-labelled file.
4. **libc++ hook** (fires in init, uid=0, tid=1) - shellcode patched at
   `std::ostream::sentry::sentry()`. It checks uid and tid, creates `/dev/df` as a one-shot mutex so
   it cannot re-enter, then execs `insmod` in the `vendor_modprobe` domain.
5. **dfroot.ko init** - sets SELinux permissive, bypasses DEFEX via kprobes where present, then uses
   `call_usermodehelper` to run the bootstrap. On the S21 SM-G9910 non-GKI 5.4 kernel,
   `dfroot_s21.c` instead derives the KASLR slide from `init_task`, resolves symbols through
   `kallsyms_lookup_name`, clears `selinux_state` / `selinux_enforcing`, adds a DEFEX exception for
   `/system/bin/sh` in a cloned secondary rules tree, and then runs the same bootstrap through
   `call_usermodehelper`.
6. **bootstrap** - reads the app's device-protected settings, adopts the zygote environment, sets
   partitions read-only, optionally disables all modules, and finally launches the SU daemon from
   your installed SU manager.

## Non-GKI kernel support (Galaxy S21 SM-G9910)

This fork adds one non-GKI target: the stock Samsung Galaxy S21 (SM-G9910) vendor kernel
`5.4.274-qgki-30957850-abG9910ZHSGHZB1` (Android 15, firmware G9910ZHSGHZB1). None of the upstream
GKI building blocks fit it as they are:

- `uname -r` has no `androidNN` token, so the GKI module table has no row for it.
- The kernel is built with LTO, CFI and `CONFIG_MODVERSIONS`, and Samsung RKP protects kernel text
  and rodata. Kprobes and text patching - used by both upstream `dfroot.ko` and the GKI KernelSU
  module - hang or reboot this phone.
- SELinux enforcement also reads a plain `selinux_enforcing` int and serves `libselinux` from a
  shared status page; both must be cleared.
- Samsung DEFEX blocks root execution from `/data` and user-mode-helper binaries unless the paths
  are whitelisted in its rules tree, and `CONFIG_STATIC_USERMODEHELPER` routes every helper through
  a fixed binary.

Support is spread over these parts of the repository: the DirtyFrag app (selecting and delivering
the LKM), the S21 LKM (`lkm/dfroot_s21.c`), `bootstrap` with `mrun.sh`, the KernelSU fork under
`KernelSU-main/` (a non-GKI kernel module, `ksud` and the Manager), and `KernelSU-Next-main/`
(KernelSU-Next v3.4.2 `ksud` and Manager with the same S21 patches, section 6).

`KernelSU-main/` is based on [diabl0w/KernelSU](https://github.com/diabl0w/KernelSU), diabl0w's
Samsung fork of [tiann/KernelSU](https://github.com/tiann/KernelSU): tag `samsung-v2.2` (commit
`b38f4096`, 2026-10-15) plus the two commits up to `76a088c5` (2026-10-22). That fork is where the
Manager, `ksud`, the KernelSU kernel module and the Samsung jailbreak support (DEFEX / RKP / KDP,
`kernel/compat/`) come from; this fork's changes sit on top of it.

`KernelSU-Next-main/` is [KernelSU-Next](https://github.com/KernelSU-Next/KernelSU-Next) tag `v3.4.2`
(commit `4c706b59`, `.git` removed), with the S21 changes applied to its `ksud` and Manager so the
KernelSU-Next v3.4.2 manager runs against the same kernel module.

### Real-device verification (SM-G9910, 2026-12-22 to 2026-12-24)

Tested on a Galaxy S21 SM-G9910 with firmware `G9910ZHSGHZB1` (kernel
`5.4.274-qgki-30957850-abG9910ZHSGHZB1`, Android 15), including a full power-off and cold boot:

- **DirtyFrag 1.19** roots the phone with the KernelSU Manager selected and ends at "Rooted" /
  "Verified" (screenshot 1 above). With Autorun off it does not run after a full power-off; a
  manual run gives root until the next power-off.
- **KernelSU Manager 32601-5** (`samsung-g9910-v2.2`) reports "已開始運作 [越獄模式]" with the
  module loaded and the modules enabled (screenshot 2 above).
- **Zygisk Next 1.5.3 (880) works**: it injects both zygotes and loads the Zygisk modules in
  32-bit and 64-bit (`zygiskd status`: `zygote_states:2`, `inject_state:1`, `modules64/32:
  zygisk-sui, zygisk_lsposed`). After a soft reboot ksud logs `CHECK zygisk_injection=true` and
  `CHECK zygisk_lsposed_loaded=true`.
- **LSPosed 2.2.3 (7982) works**: the manager shows "已啟用", API 102, the Dex optimiser wrapper
  as injected, and the manager package `com.android.shell` (screenshot 4 above). After a soft
  reboot ksud logs `CHECK lspd_running=true`, `CHECK lsposed_service_started=true`,
  `CHECK lsposed_serial_registration=true`, `CHECK lsposed_system_server_bridge=true` and
  `CHECK lsposed_secret_code_receiver=true`; the LSPosed module's **執行** button in KernelSU
  Manager opens LSPosed Manager.
- **Soft reboot** (DirtyFrag Auto reboot, or KernelSU Manager -> Soft restart) takes 26-29 s in
  total, with `refresh-mounts-init` in 1.8-1.9 s. Boot completes and both Zygisk Next and LSPosed
  are up again without a full reboot.
- **KernelSU-Next v3.4.2 Manager 33355-5** (`v3.4.2-samsung-g9910`, package `com.rifsxd.ksunext`,
  2026-12-23/24): with both managers installed and **KernelSU-Next** picked in DirtyFrag's SU Manager
  card, `ksud` loads the pinned module and restarts the Next Manager. Its home screen (screenshot 3
  above) shows "工作中" / `LKM (GKI1)` / "越獄模式", version `v3.4.2-samsung-g9910 (33355-5)`, hook
  mode `Tracepoint`, 9 superusers, 6 modules and Zygisk injection "已啟用", without the "SU compat
  disabled" warning.
- **Zygisk Next and LSPosed under the Next Manager** (2026-12-23): with Auto reboot on, the soft
  reboot restarts zygote and starts both. `zygiskd` (zn-daemon), zn-nsdaemon-zygote and
  zn-nsdaemon-zygote_secondary run; the `zygisk_lsposed` and `zygisk-sui` companions are loaded in
  zygote; `lspd` runs and logs `Zygisk Next monitor ready` and `dex2oat mode: exec hook`; ksud logs
  `CHECK lspd_running=true pids=[29001]` and `CHECK lspd_serial_proxy_registered=deferred`; the
  Zygisk Next module card shows `zygote`, `zygote_secondary` and `Root: KernelSU (33355)` checked.
  In that first run (2026-12-23) the soft reboot was requested twice within 3 s (01:18:34 and
  01:18:37); the two concurrent runs raced and Zygisk Next wrote `Last injection failed!` and marked
  its module disabled. Both `ksud` builds now take a non-blocking `flock` on
  `/data/adb/ksu/soft-reboot.lock` at the start of `soft_reboot()` (single-instance lock). Verified
  on 2026-12-24: a first request (01:49:42.815) held the lock and completed at 01:50:14.983, and a
  second request 1 s later (01:49:43.510) was refused with `another soft reboot is already in
  progress; refusing this one`. The completed run logged `CHECK zygisk_injection=true zygote_states=2
  inject_state=Some(1)`, `CHECK zygisk_lsposed_loaded=true`,
  `modules64/32: zygisk-sui, zygisk_lsposed`, `CHECK lspd_running=true pids=[26637]` and all four
  LSPosed checks true; afterwards the Zygisk Next switch on the Next Manager's Modules page stayed on
  (card: `zygote`, `zygote_secondary`, `Root: KernelSU (33355)`, `1 service(s) injected`) and no
  `zygisksu is disabled` line appeared after the refused request.

### 1. App: module selection and delivery

- `app/src/main/jni/ko_select.h` has a ninth row, `{15, 5, 4}`. Its `kmi` is the Android release
  level read from the system properties (`15` here), because the kernel version string carries no
  GKI token. `tests/ko_select_test.c` covers the row: a wrong level on kernel 5.4 still lands on
  this module, because the 5.4 line has only one.
- `app/src/main/jni/ko/dfroot-samsung-g9910-5.4.ko` is built from `lkm/dfroot_s21.c` and embedded
  into `libdfroot.so` by the `.incbin` block in `app/src/main/jni/exp.c`
  (`dfroot_ko_15_5_4_start` / `_end`; listed in `CMakeLists.txt` under `KO_FILES`).
- The exploit chain itself is unchanged: `patch_ko()` picks the image, writes it into a readable
  vendor file through the `crash_dump64` bridge, and the `libc++` shellcode loads it. Only the
  payload differs.

### 2. Stage-1 LKM: `lkm/dfroot_s21.c`

The S21 module is a separate file from the GKI `lkm/dfroot.c`, built with `lkm/Makefile.s21`
against the phone's own kernel tree (LTO build: `LLVM=1 LD=ld.lld`). It avoids kprobes and text
patching and works on data only:

- **KASLR** - the slide comes from the exported `init_task` against the firmware's stock link
  address. The runtime address of `kallsyms_lookup_name` is checked against its prologue
  (`sub sp, sp, #304`) before use; all other symbols are resolved through it by name.
- **SELinux** - clears `selinux_state[0..1]` and the `selinux_enforcing` int, then calls
  `selinux_status_update_setenforce(state, 0)` so `libselinux`'s mmap status page also reads
  permissive. Without that last call, init's property service keeps enforcing and rejects
  operations such as LSPosed's `ctl.start=artd`.
- **DEFEX** - clears the permissive feature status bytes, copies the secondary rules tree into a
  private buffer, appends whitelist entries (`/system/bin/sh`, bootstrap, ksud, and directory
  wildcards for `/data/`, `/system/bin/`, `/system/xbin/`, `/system_ext/bin/`, `/vendor/bin/`,
  `/apex/`, `/sbin/`) with the `UMHBIN_PATH`, `PED_EXCEPTION` and `SAFEPLACE_PATH` features, and
  repoints `packed_rules_secondary` at the copy. No text is patched.
- **Page cache** - invalidates the spliced `crash_dump64` page cache, like the GKI module.
- **Bootstrap** - starts `/system/bin/sh -c "... exec /data/user_de/0/df.root/bootstrap"` with
  `call_usermodehelper_setup` / `call_usermodehelper_exec` (`UMH_WAIT_EXEC`); overwrites
  `info->path` with the shell to get past `CONFIG_STATIC_USERMODEHELPER`, then returns `-ENODEV` so
  the module unloads itself at once.

### 3. Bootstrap and `mrun.sh`

`app/src/main/jni/bootstrap.c` recognises the phone in `is_samsung_g9910()` (`uname -r` starts with
`5.4.`, contains `-qgki-` and `G9910`) and adds `--kmi samsung-g9910` to
`ksud late-load --package-name <manager>`. It also deploys the app's `mrun.sh` to
`/data/adb/ksu/mrun.sh` and, when the app's soft-reboot preference is set, waits for `late-load`
to finish and then runs `/data/adb/ksud soft-reboot`. Without that soft reboot the phone has `su`
only: Zygisk Next and LSPosed start from the module scripts that the soft reboot runs.

`mrun.sh` is the module runner for this port. The kernel module answers KernelSU's
`EVENT_SERVICES` with "skip" (`supercall/dispatch.c`), because `mrun.sh` owns the module mount and
service stage; a second start by ksud was seen to end in a watchdog reset. For soft reboots,
`mrun.sh` has the `refresh-mounts-init` stage (`INIT_ONLY=1`): the old zygotes are frozen and
about to be killed, so only init's mount namespace needs updating; new zygotes inherit it. That
cut the mount refresh from 17-36 s (measured on two runs of the old path) to about 2 s.

### 4. KernelSU kernel module: `KernelSU-main/kernel-samsung-g9910/`

`KernelSU-main/kernel/` stays the KernelSU module as it is in diabl0w/KernelSU commit `76a088c5`
(including its Samsung jailbreak code in `kernel/compat/{jailbreak,kdp,rkp,defex}.c`). The non-GKI
5.4 module is a separate tree, `KernelSU-main/kernel-samsung-g9910/`, built with:

```
CONFIG_KSU=m CONFIG_KSU_S21_54=y CONFIG_KSU_SAMSUNG_KDP=y
CONFIG_KSU_SAMSUNG_RKP=y CONFIG_KSU_SAMSUNG_DEFEX=y CONFIG_KSU_SAMSUNG_NO_PATCH_TEXT=y
KSU_VERSION=32601 KSU_MANAGER_PACKAGE=me.weishu.kernelsu
```

`KernelSU-main/kernel-samsung-g9910/README.md` has the exact kbuild command and the pinned manager
certificate values. The same tree also builds the module for the KernelSU-Next manager: set
`KSU_VERSION=33355 KSU_MANAGER_PACKAGE=com.rifsxd.ksunext KSU_VERSION_TAG=v3.4.2-samsung-g9910`.
`KSU_MANAGER_PACKAGE` must be set for this variant too. Both managers are signed with the same debug
certificate, and the kernel's manager lookup accepts the first APK under `/data/app` that passes the
certificate check; without the pin, a module built for Next crowned `me.weishu.kernelsu` when both
managers were installed and the Next Manager showed "unsupported / not integrated". Two ioctls that
the KernelSU-Next Manager calls are implemented for it: `KSU_IOCTL_GET_HOOK_MODE` (98, answers
`Tracepoint` or `Kprobes`) and `KSU_IOCTL_GET_VERSION_TAG` (99, answers `KERNEL_SU_VERSION_TAG`,
which comes from the `KSU_VERSION_TAG` make variable; default `samsung-g9910`). Two more changes
came out of the on-device run:

- **`su_compat` feature handler in the `nokprobe` path** (`hook/syscall_hook_manager.c`): when
  `nokprobe=1` skips the sucompat kprobes, `samsung_sucompat_hook_init()` still calls
  `ksu_sucompat_init()`. The `su` redirect itself runs from the `sys_enter` tracepoint, but without
  the feature handler `GET_FEATURE(su_compat)` reported unsupported and the Next Manager home
  screen showed "SU compat disabled".
- **Unknown feature ids** (`supercall/dispatch.c`, `do_get_feature()`): feature ids outside
  `KSU_FEATURE_MAX` (the Next Manager asks for 6 and 10003) now report `supported = 0` instead of
  returning the uninitialised `supported` flag.

What differs from the GKI module:

- **5.4 compatibility layer** (`compat/s21_54.h`, `compat/mount_ns_54.c`, `compat/selinux_*_54.c`,
  `compat/ss/`): Samsung's 5.4 tree exports almost nothing from `security/selinux/`, so the module
  carries its own renamed copies of the policy helpers (`ksu_s21_*`), its own policy snapshot and
  publish code for the G9910 layout, and 5.4 mount-namespace helpers.
- **Samsung DEFEX / RKP / KDP** (`compat/samsung_defex.c`, `compat/samsung_kdp.c`, adapted from
  diabl0w/KernelSU's `kernel/compat/`): data-only handling. Root credentials are built as
  read-only copies through `prepare_ro_creds` with the KDP PGD helper and KDP reference counting.
  With `nokprobe=1` every kprobe/kretprobe is skipped; the su path uses the `sys_enter` tracepoint
  and the dispatcher, so no kernel text is patched.
- **`nopolicy=1`**: skips publishing a new SELinux policy, which wedges AVC on this firmware.
- **Symbol resolution** (`infra/symbol_resolver.c`, `infra/ksu_bridges.c`): `kallsyms_lookup_name`
  is not exported, so symbols are found through `kallsyms_on_each_symbol` and a bootstrap scan.
  The build keeps the module's symbol table (`llvm-objcopy --strip-debug`).
- **Late-load mode** (`core/init.c`): `ksu_late_loaded` skips the kprobe hooks and policy rules;
  `ksud` loads the module with `nokprobe=1 nopolicy=1`.

The prebuilt `userspace/ksud/bin/aarch64/samsung-g9910_kernelsu.ko` is this module (already
stripped of debug sections). `ksud` embeds it as an asset; `ksuinit` loads it from memory, resolves
its undefined symbols from `/proc/kallsyms`, relocates them, and retries with the kernel's required
vermagic if `init_module` reports a vermagic mismatch.

The KernelSU-Next variant is `KernelSU-Next-main/userspace/ksud/bin/aarch64/samsung-g9910_kernelsu.ko`
(549,416 bytes, sha256 `2add388fdd77f9a8f1b8486d9a886e5cc9c714687afddafdcc59d3d0daa0ca8f`; built with
`KSU_MANAGER_PACKAGE=com.rifsxd.ksunext`), embedded in the KernelSU-Next `ksud`. KernelSU-Next's
`uapi/feature.h` adds two feature flags this module does not implement (`KSU_FEATURE_SHELL_SU_ADB_ONLY = 6`, `KSU_FEATURE_AVC_SPOOF = 10003`), and its toolkit
prctl commands (`CHANGE_MANAGER_UID` and the other 100xx/10x codes in its `uapi/supercall.h`) are
not implemented either; the Next `ksud` and Manager do not call them, and the Manager lists the two
features as unsupported.

### 5. `ksud` and Manager

- **Base**: `userspace/` and `manager/` come from diabl0w/KernelSU (`samsung-v2.2`), including its
  Samsung / jailbreak handling in the Manager. The items below are this fork's changes on top.
- **KMI detection** (`userspace/ksud/src/boot_patch.rs`): `parse_kmi_from_uname()` returns
  `samsung-g9910` when `uname -r` starts with `5.4.` and contains `-qgki-` and `G9910`, so the
  asset `samsung-g9910_kernelsu.ko` is chosen. `bootstrap` also passes `--kmi` explicitly.
- **late-load** (`userspace/ksud/src/late_load.rs`): loads the module with `nokprobe=1 nopolicy=1`
  (plus `allow_shell=1` when requested); does not run the `service` and `boot-completed` script
  stages itself, because on this port the soft reboot and `mrun.sh` own them; restarts the Manager
  afterwards.
- **su redirect** (`userspace/ksud/src/utils.rs`): `install()` also writes a world-executable ksud
  copy to `/data/local/tmp/dfroot-ksud`. The kernel redirects `/system/bin/su` there for allowed
  apps; the staged copy inside DirtyFrag's 0700 data directory is not reachable by other apps.
- **Soft reboot** (`userspace/ksud/src/soft_reboot.rs`): rewritten for this port. It starts with a
  non-blocking `flock` on `/data/adb/ksu/soft-reboot.lock` (single-instance lock): a second
  `ksud soft-reboot` started while one is running is refused with `another soft reboot is already
  in progress; refusing this one`, so two concurrent runs cannot stop lspd/zygiskd or start a second
  zygiskd. The lock is inherited across `daemonize_with`'s forks and released when the daemon exits.
  It then stops the old lspd and zygiskd, runs `mrun.sh refresh-mounts-init`, runs `mrun.sh services`,
  waits for lspd (LSPosed 2.2.3 registers its "serial" bridge on demand, so the check is deferred
  once lspd is up), kills the frozen zygotes, waits for the new system_server and `sys.boot_completed`,
  checks Zygisk Next injection through `zygiskd status`, and checks LSPosed (lspd process, service
  start, bridge, receiver) from a logcat stream started before the framework restarted and buffered
  in memory. The stream avoids a slow one-shot `logcat -d` on a busy boot and reports `unknown`, not
  `false`, when it ends early. Measured on the SM-G9910: 26-29 s for the whole soft reboot,
  `refresh-mounts-init` 1.8-1.9 s and verification 0.16 s (with the in-memory stream).
- **Manager**: `manager/build.gradle.kts` and `userspace/ksud/build.rs` carry the version fallbacks
  `32601` / `samsung-g9910-v2.2` (overridable with `KSU_MANAGER_VERSION_CODE` /
  `KSU_MANAGER_VERSION_NAME`), matching the kernel module's `KSU_VERSION=32601`. `KsuCli.kt` runs
  `ksud soft-reboot` in a root shell and shows a toast when it is refused.
- **Prebuilt artefacts**: `userspace/ksud/bin/aarch64/samsung-g9910_kernelsu.ko`,
  `manager/app/src/main/jniLibs/arm64-v8a/libksud.so` (built from `userspace/ksud`, 5,264,672
  bytes, sha256 `94e038234b892cd9a63f14a8780f715b4950a86536c25277c610ca34c84e8929`; the copy inside
  the APK is stripped to 3,837,936 bytes, sha256
  `c157f02e5f9d26ea6d5c598d79c18c569b36a7eee8bd9a55f60db6914b2816e6`) and the root
  `KernelSU-samsung-g9910-32601.apk` (built from `manager/`, 6,461,607 bytes, sha256
  `51ac6e24a2e00920f3c8c06a728920ed6101b120a52228a7a8eb4df1d78a03ba`), signed with the Android
  debug key whose certificate the module pins (`KSU_EXPECTED_SIZE=0x2E8`, SHA-256
  `31f7649d33b53bd7df2c33e1f2c35ea38069caf579f4f9ddd150c4b029e9baad`). The APK is package
  `me.weishu.kernelsu`, versionCode `32601`, versionName `samsung-g9910-v2.2`. The ksud, libksud
  and APK were rebuilt on 2026-12-24 with the soft-reboot lock (build-verified only; the APK
  verified on the phone is the earlier 2026-12-22 build). It does not install over an official
  KernelSU build. `KernelSU-main.zip` in the root keeps the unmodified snapshot of
  diabl0w/KernelSU at commit `76a088c5` (tag `samsung-v2.2` plus the two following commits) that
  this tree is based on.

### 6. KernelSU-Next v3.4.2 manager support: `KernelSU-Next-main/`

`KernelSU-Next-main/` is KernelSU-Next tag `v3.4.2` (`4c706b59`, `.git` removed) with these S21
changes on top, so the KernelSU-Next v3.4.2 Manager and `ksud` work with the module above. The
DirtyFrag app needs no change: it picks any installed app that ships `libksud.so`, and `bootstrap`
passes `--kmi samsung-g9910 --package-name <package>` to `ksud late-load`.

- **`ksud`** (`userspace/ksud/`): `boot_patch.rs` returns `samsung-g9910` from `parse_kmi_from_uname()`
  on the SM-G9910; `late_load.rs` loads the embedded module with `nokprobe=1 nopolicy=1` (plus
  `allow_shell=1` when requested), skips the `service` and `boot-completed` script stages (the soft
  reboot and `mrun.sh` own them, as in `KernelSU-main`) and restarts
  `{package_name}/com.rifsxd.ksunext.ui.MainActivity`; `utils.rs` adds `install_public_su()`, which
  copies `/proc/self/exe` to `/data/local/tmp/dfroot-ksud` for the kernel's `su` redirect;
  `soft_reboot.rs` is the S21 rewrite from `KernelSU-main`, including its single-instance `flock` on
  `/data/adb/ksu/soft-reboot.lock` (`mrun.sh refresh-mounts-init` and `services`, lspd/zygiskd
  checks, LSPosed verification from a buffered logcat stream); `build.rs` falls back to version
  `33355` / `v3.4.2-samsung-g9910` without git metadata.
- **Manager** (`manager/`): `build.gradle.kts` takes `KSU_MANAGER_VERSION_CODE` /
  `KSU_MANAGER_VERSION_NAME` and falls back to `33355` / `v3.4.2-samsung-g9910` (the v3.4.2 release's
  versionCode is `33355`, which the module must also report); `androidBuildToolsVersion` is `36.0.0`
  instead of `36.1.0`. `app/src/main/cpp/uapi` is a copy of the root `uapi/` directory: upstream keeps
  it as a symlink, and a Windows checkout without symlink support turns it into a text file, so the
  CMake build cannot find `uapi/ksu.h` (the same copy exists in `KernelSU-main`). The rest of the
  Manager, including the `soft-reboot` call in `KsuCli.kt`, is unchanged; the Next Manager already
  runs `ksud soft-reboot` in a root shell.
- **Pinned manager package**: the Next build of the module is compiled with
  `KSU_MANAGER_PACKAGE=com.rifsxd.ksunext` (see section 4), so it crowns the Next Manager even when
  the KernelSU Manager is installed as well; the KernelSU build pins `me.weishu.kernelsu` the same
  way.
- **Artefacts**: `KernelSU-Next-main/userspace/ksud/bin/aarch64/samsung-g9910_kernelsu.ko` (549,416
  bytes, sha256 `2add388fdd77f9a8f1b8486d9a886e5cc9c714687afddafdcc59d3d0daa0ca8f`; the module above,
  built with `KSU_MANAGER_PACKAGE=com.rifsxd.ksunext`),
  `KernelSU-Next-main/manager/app/src/main/jniLibs/arm64-v8a/libksud.so` (built from
  `KernelSU-Next-main/userspace/ksud`, 4,375,976 bytes, sha256
  `c4e62f04fb6a2001975197ea2266049fe3263c2c08a60c8a72834aa62a1a4a16`; the copy inside the APK is
  stripped to 4,375,968 bytes, sha256
  `21a008988c592d2ef11b8d7fd975eefa61982902de3f2bd0c17a5bc91179e77e`) and the root
  `KernelSU-Next-samsung-g9910-33355.apk` (7,480,344 bytes, sha256
  `9904e8fd0092bf0ed12be0b717777688f46d1cbfe1cf48eeb38af12dd13bcb3d`; the Gradle output is
  `KernelSU_Next_v3.4.2-samsung-g9910_33355-release.apk`). The APK is package `com.rifsxd.ksunext`,
  versionCode `33355`, versionName `v3.4.2-samsung-g9910`, launcher
  `com.rifsxd.ksunext.ui.MainActivity`, signed (V2) with the Android debug certificate
  `31f7649d33b53bd7df2c33e1f2c35ea38069caf579f4f9ddd150c4b029e9baad` that the module pins.
- **Module installer script fix (2026-12-24)**: `KernelSU-Next-main/userspace/ksud/src/installer.sh`
  is embedded in `ksud` with `include_str!`. The earlier 2026-12-24 build was compiled from a CRLF
  copy of that file, so installing a module in the Next Manager failed with
  `sh: umask: line 7: illegal mode: 022` and `sh: syntax error: unexpected word (expecting "do")`.
  The file is LF now (`.gitattributes` already forces LF for `*.sh`), and `ksud`, `libksud.so` and
  the APK were rebuilt. The embedded script in the APK has no CRLF (`umask 022` followed by LF), the
  V2 signature and badging checks pass. Device verification of a module install with the rebuilt APK
  is pending.
- **Status**: run on the SM-G9910 on 2026-12-23 with both managers installed and KernelSU-Next
  selected in DirtyFrag. `ksud late-load --kmi samsung-g9910 --package-name com.rifsxd.ksunext` loaded
  the module and restarted the Next Manager; the home screen shows "工作中" / `LKM (GKI1)` /
  "越獄模式", version `v3.4.2-samsung-g9910 (33355-5)`, hook mode `Tracepoint`, superusers 9, modules 6
  and Zygisk injection "已啟用", with no "SU compat disabled" warning (the `/data/local/tmp/dfroot-ksud`
  staged by `ksud` is the build with the lock, sha256 `ea442f0d...98e1ef`). With Auto reboot on, the
  soft reboot restarted zygote and brought up Zygisk Next (zn-daemon, zn-nsdaemon-zygote/
  zygote_secondary, `zygisk_lsposed` and `zygisk-sui` companions) and LSPosed (`lspd`, logs `Zygisk
  Next monitor ready` and `dex2oat mode: exec hook`); ksud logged `CHECK lspd_running=true
  pids=[29001]`. The Zygisk Next module card shows `zygote`, `zygote_secondary` and `Root: KernelSU
  (33355)` checked.
  The first run on 2026-12-23 asked for the soft reboot twice within 3 s (01:18:34 and 01:18:37);
  the two concurrent runs raced, Zygisk Next wrote `Last injection failed!` and marked its module
  disabled. The Next `ksud` therefore takes a non-blocking `flock` on
  `/data/adb/ksu/soft-reboot.lock` at the start of `soft_reboot()` (the `KernelSU-main` `ksud` got
  the same lock). Verified on 2026-12-24: the first request (01:49:42.815) held the lock and
  completed at 01:50:14.983, and the second request 1 s later (01:49:43.510) was refused with
  `another soft reboot is already in progress; refusing this one`. The completed run logged
  `CHECK zygisk_injection=true zygote_states=2 inject_state=Some(1)`,
  `CHECK zygisk_lsposed_loaded=true`, `modules64/32: zygisk-sui, zygisk_lsposed`,
  `CHECK lspd_running=true pids=[26637]` and all four LSPosed checks true; the Zygisk Next switch on
  the Modules page stayed on (card: `zygote`, `zygote_secondary`, `Root: KernelSU (33355)`,
  `1 service(s) injected`) and no `zygisksu is disabled` line appeared after the refused request.

### Building the non-GKI pieces

1. **LKM**: build `lkm/dfroot_s21.c` with `lkm/Makefile.s21` against the SM-G9910 kernel tree (the
   Makefile header has the full command), strip with `llvm-objcopy --strip-debug`, install it as
   `app/src/main/jni/ko/dfroot-samsung-g9910-5.4.ko`, then rebuild the app with
   `./gradlew assembleRelease`.
2. **KernelSU module**: `KernelSU-main/kernel-samsung-g9910/README.md` lists the flags, pinned
   certificate values and the kbuild invocation; the result goes to
   `userspace/ksud/bin/aarch64/samsung-g9910_kernelsu.ko`.
3. **ksud**: build `userspace/ksud` for `aarch64-linux-android` with
   `KSU_PACKAGE_NAME=me.weishu.kernelsu`, then copy the `ksud` binary to
   `manager/app/src/main/jniLibs/arm64-v8a/libksud.so`.
4. **Manager**: build `KernelSU-main/manager` (`assembleRelease`). In a checkout without git
   metadata, set `KSU_MANAGER_VERSION_CODE=32601` and
   `KSU_MANAGER_VERSION_NAME=samsung-g9910-v2.2`. Install the resulting
   `KernelSU_samsung-g9910-v2.2_32601-release.apk` and pick it in DirtyFrag's **SU Manager** card.
5. **KernelSU-Next**: the same flow in `KernelSU-Next-main/`: build the module with
   `KSU_VERSION=33355 KSU_MANAGER_PACKAGE=com.rifsxd.ksunext KSU_VERSION_TAG=v3.4.2-samsung-g9910`
   into `KernelSU-Next-main/userspace/ksud/bin/aarch64/samsung-g9910_kernelsu.ko`; build
   `KernelSU-Next-main/userspace/ksud` for `aarch64-linux-android` (no `KSU_PACKAGE_NAME` needed) and
   copy the binary to `KernelSU-Next-main/manager/app/src/main/jniLibs/arm64-v8a/libksud.so`; build
   `KernelSU-Next-main/manager` with `assembleRelease`. Build the Manager with JDK 21: Android
   Studio's JBR 25 makes the prefab CLI print Java 25's "A restricted method in java.lang.System has
   been called" warning, which AGP 8.13.1 reports as a CMake configure failure. This build used
   Gradle 9.3.1 (the wrapper pins 9.2.0). Without git metadata the version fallback produces
   `KernelSU_Next_v3.4.2-samsung-g9910_33355-release.apk`.

### Limits

- Only the SM-G9910 firmware `G9910ZHSGHZB1` (kernel `5.4.274-qgki-30957850-abG9910ZHSGHZB1`) is
  tested. `lkm/dfroot_s21.c` hard-codes that firmware's link addresses for `init_task` and
  `kallsyms_lookup_name`; another 5.4 firmware needs those values re-derived. The KernelSU module's
  SELinux compatibility layer was written against the Samsung S21 5.4 tree (the file headers name
  `G991BXXSJHZC2` / 5.4.242).
- Other non-GKI kernels are refused, not guessed: only the single 5.4 row exists, and kernels
  without a row fail in `patch_ko()` with "Non-GKI device? (unsupported)".
- On this port the module is loaded late (`late-load`) after boot. Without the soft reboot only
  `su` is available; Zygisk Next and LSPosed start with the soft reboot. A full power-off removes
  root until the exploit runs again.
- The KernelSU-Next v3.4.2 manager build is verified on the SM-G9910 for the same firmware (see the
  verification list above and section 6). The two-concurrent-soft-reboot race seen on 2026-12-23
  (Zygisk Next wrote `Last injection failed!` and marked its module disabled) is handled by the
  single-instance `flock` in both `ksud` builds; the 2026-12-24 run with a refused second request
  left the Zygisk Next switch on and the module injected. The rebuilt `KernelSU-main` APK
  (`51ac6e24...`) is build-verified only; the KernelSU Manager build verified on hardware is the
  earlier 2026-12-22 one.

## Credits

- Upstream project and exploit chain: https://github.com/diabl0w/DFRoot
- Original PoC and various code: https://github.com/lsposed/lspromise
- SELinux permissive kernel modules and various code: https://github.com/polygraphene/DFReroot
- Unprivileged XFRM socket method: https://github.com/combeng6th/DirtyInit
- S21 non-GKI port (o1s / G991B `HZC2`) and the original `mrun.sh`:
  https://github.com/kurtulusakyuz/dfroot-s21 - `app/src/main/assets/mrun.sh` is adapted from it
  (its licence status is described under
  [Licences of the non-GKI components](#licences-of-the-non-gki-components))
- Samsung KernelSU fork (Manager, `ksud`, KernelSU kernel module and Samsung jailbreak support):
  https://github.com/diabl0w/KernelSU - tag `samsung-v2.2` (`b38f4096`, 2026-10-15), included here
  at commit `76a088c5` (2026-10-22) (GPL-3.0-or-later for userspace and Manager; GPL-2.0-only for
  the kernel directory)
- Upstream KernelSU kernel module, `ksud` and Manager: https://github.com/tiann/KernelSU (kernel
  directory and the `kernel-samsung-g9910` port: GPL-2.0-only; userspace and Manager:
  GPL-3.0-or-later)
- KernelSU-Next v3.4.2 (Manager, `ksud`, kernel and `uapi` in `KernelSU-Next-main/`):
  https://github.com/KernelSU-Next/KernelSU-Next/tree/v3.4.2 - tag `v3.4.2` (commit `4c706b59`)
  (GPL-3.0-or-later for everything outside `kernel/`; GPL-2.0-only for the `kernel/` directory)
- Samsung SM-G9910 kernel source: the SELinux helpers under
  `KernelSU-main/kernel-samsung-g9910/compat/` are derived from it (GPL-2.0)

## License

GPL-2.0-only - the full text is in [LICENSE](LICENSE), the file upstream added in `4ec133c` because
the upstream maintainer asked for one. Upstream keeps its own copyright on its code; everything this
fork adds on top of it is licensed under the same GPL-2.0-only, from the 1.17 merge onward.

That single licence has one consequence worth stating before anyone ports code in: **GPL-2.0-only
cannot absorb GPL-3.0-only code**. A GPL-3 reference - the Samsung download-mode (Odin) work, for
example - may be read for behaviour, record formats and API naming, and none of its code may be
copied, translated or linked into this tree. The same rule is written down in
[docs/d2-download-mode-writer.md](docs/d2-download-mode-writer.md).

### Licences of the non-GKI components

The repository also carries KernelSU's tree, and that is not under one licence. Keep the parts
separate as they are here:

| Part | Licence | Notes |
| --- | --- | --- |
| DirtyFrag (`app/`, `lkm/`, `tests/`, `tools/`, `docs/`, `d2/`) | GPL-2.0-only | Fork additions, including `lkm/dfroot_s21.c`, `lkm/Makefile.s21`, `bootstrap.c` and this fork's changes to `mrun.sh`, stay under GPL-2.0-only. `lkm/dfroot_s21.c` carries `SPDX-License-Identifier: GPL-2.0` (the older SPDX spelling of GPL-2.0-only). `mrun.sh` is adapted from kurtulusakyuz/dfroot-s21, which states no licence (see below). |
| `KernelSU-main/kernel/` | GPL-2.0-only | KernelSU kernel module as carried in diabl0w/KernelSU commit `76a088c5` (Samsung fork of tiann/KernelSU, including `kernel/compat/{jailbreak,kdp,rkp,defex}.c`). `KernelSU-main/docs/README.md` states the per-directory split. |
| `KernelSU-main/kernel-samsung-g9910/` | GPL-2.0-only | Non-GKI 5.4 copy of the kernel module, with its own `LICENSE` (GPL-2.0); KDP / DEFEX handling adapted from diabl0w/KernelSU's `kernel/compat/`. Upstream notices are kept (`Copyright (C) 2023 bmax121` in `hook/*/patch_memory.c`). |
| `KernelSU-main/userspace/`, `KernelSU-main/manager/` | GPL-3.0-or-later | Base from diabl0w/KernelSU `samsung-v2.2` (fork of tiann/KernelSU). Per `KernelSU-main/docs/README.md`, everything outside `kernel/` is GPL-3.0-or-later. This covers the fork's changed files (`userspace/ksud/src/boot_patch.rs`, `late_load.rs`, `soft_reboot.rs`, `utils.rs`, `userspace/ksud/build.rs`, `manager/.../KsuCli.kt`, `manager/build.gradle.kts`, `values/strings.xml`, `values-zh-rTW/strings.xml`), the prebuilt `libksud.so` and `KernelSU-samsung-g9910-32601.apk`. |
| `KernelSU-Next-main/kernel/` | GPL-2.0-only | KernelSU-Next kernel module at tag `v3.4.2` (unmodified; `kernel/LICENSE` is GPL-2.0 and `KernelSU-Next-main/docs/README.md` states the per-directory split). The S21 module itself is the `KernelSU-main/kernel-samsung-g9910/` tree above, which is also used for the KernelSU-Next variant. |
| `KernelSU-Next-main/uapi/`, `KernelSU-Next-main/userspace/`, `KernelSU-Next-main/manager/` | GPL-3.0-or-later | KernelSU-Next tag `v3.4.2` (`4c706b59`); per its `docs/README.md`, everything outside `kernel/` is GPL-3.0-or-later (root `LICENSE` is GPL-3.0). This covers the fork's changed files (`userspace/ksud/src/boot_patch.rs`, `late_load.rs`, `soft_reboot.rs`, `utils.rs`, `userspace/ksud/build.rs`, `manager/build.gradle.kts`), the copied `manager/app/src/main/cpp/uapi/` headers, the prebuilt `userspace/ksud/bin/aarch64/samsung-g9910_kernelsu.ko`, `manager/app/src/main/jniLibs/arm64-v8a/libksud.so` and `KernelSU-Next-samsung-g9910-33355.apk`. |

What follows from this:

- **Do not mix the two licences.** `GPL-2.0-only` and `GPL-3.0-or-later` are not compatible for a
  combined or derivative work in either direction. They sit together here only as separate works:
  DirtyFrag runs the Manager's `libksud.so` as a separate program and passes data through files;
  it does not link or copy KernelSU userspace code. Do not copy code from
  `KernelSU-main/userspace/`, `KernelSU-main/manager/`, `KernelSU-Next-main/userspace/` or
  `KernelSU-Next-main/manager/` into DirtyFrag, `lkm/` or `kernel-samsung-g9910/`, and do not copy
  GPL-2.0-only kernel code into the GPL-3.0-or-later userspace.
- **Both KernelSU trees keep their own licences.** diabl0w/KernelSU and KernelSU-Next follow
  KernelSU's split: the root `LICENSE` is GPL-3.0 and `kernel/LICENSE` is GPL-2.0. Keep both files
  and the copyright notices when you copy or redistribute `KernelSU-main/` or `KernelSU-Next-main/`.
- **Prebuilt binaries need their sources.** `dirtyfrag.apk`, `dirtyfrag`'s embedded LKMs (source in
  `lkm/`),   `samsung-g9910_kernelsu.ko` (source in `kernel-samsung-g9910/`), `libksud.so` (source in
  `userspace/ksud/`) and `KernelSU-samsung-g9910-32601.apk` contain GPL code, and the same applies to
  `KernelSU-Next-main/userspace/ksud/bin/aarch64/samsung-g9910_kernelsu.ko`,
  `KernelSU-Next-main/manager/app/src/main/jniLibs/arm64-v8a/libksud.so` (source in
  `KernelSU-Next-main/userspace/ksud/`) and `KernelSU-Next-samsung-g9910-33355.apk`. When you
  redistribute them, ship the matching source and both licence texts. Each `.ko` is a GPL-2.0-only
  work embedded in the GPL-3.0-or-later `ksud` binary, the same way upstream KernelSU bundles its GKI
  modules; if that bundling is a concern for your distribution, ship the `.ko` as a separate file
  next to the APK together with both licence texts.
- **Copied files keep their notices.** `kernel-samsung-g9910/compat/ss/*.c` and the
  `compat/selinux_*_54.c` files are derived from Samsung's published GPL-2.0 kernel source
  (`security/selinux`). Their original copyright lines (Stephen Smalley, Tresys, Hewlett-Packard,
  Red Hat, Trusted Computer Solutions, Mellanox and others) and their
  `SPDX-License-Identifier: GPL-2.0` tags stay in place. The generator script named in their
  headers (`scripts/prepare-private-ss.py`) is not part of this tree.
- **Modification notices.** GPL-3.0 section 5(a) and GPL-2.0 section 2(a) require modified files
  to note that they were changed. The KernelSU files this fork changed are the ones listed in the
  table above. Each changed file starts with a short modification notice: the `KernelSU-main` files
  are dated 2026-12-22 (recorded here and in `CHANGELOG.md` as version 1.19) and its
  `userspace/ksud/src/soft_reboot.rs` has a 2026-12-24 note for the single-instance lock; the
  `KernelSU-Next-main` files are dated 2026-12-23 (`soft_reboot.rs` also 2026-12-24);
  `kernel-samsung-g9910` is this fork's own GPL-2.0-only tree, and its `include/uapi/supercall.h`,
  `supercall/dispatch.c`, `Kbuild` and `hook/syscall_hook_manager.c` gained the KernelSU-Next
  ioctls and fixes on 2026-12-23/24. Keep the upstream copyright and licence notices on every file
  you edit.
- **`mrun.sh` has no explicit licence from its original author.** `app/src/main/assets/mrun.sh` is
  modified from `app/src/main/assets/mrun.sh` in
  [kurtulusakyuz/dfroot-s21](https://github.com/kurtulusakyuz/dfroot-s21) (added in that
  repository's first S21 port commit on 2026-10-05; upstream `diabl0w/DFRoot` has no `mrun.sh`).
  That repository is a fork of GPL-2.0 `diabl0w/DFRoot`, but it has no root `LICENSE` file (only
  `kernel-ksu/LICENSE` for the KernelSU-derived kernel code), its README states no licence, and
  the script carries no copyright or licence header. Because `mrun.sh` is new S21 code, the
  GPL-2.0 of upstream DFRoot does not clearly cover it. Keep the credit to kurtulusakyuz wherever
  the file is used. This fork's own changes to `mrun.sh` (listed in the file header) are
  GPL-2.0-only. Before redistributing forked builds, ask the author to confirm the licence for
  the original script, or replace the file; do not describe the original script as GPL-2.0-only
  until the author confirms it.
- **No other unlicensed third-party code.** Apart from `mrun.sh` above, do not paste code from
  incompatible or unreleased sources into this tree. LSPosed, Zygisk Next and other modules are
  separate projects installed on the phone, not bundled here.
