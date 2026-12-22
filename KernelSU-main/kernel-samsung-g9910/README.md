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

Strip debug sections only (keep the symbol table, which `ksuinit` uses to
relocate undefined symbols from `/proc/kallsyms`):

```sh
llvm-objcopy --strip-debug kernelsu.ko samsung-g9910_kernelsu.ko
```
