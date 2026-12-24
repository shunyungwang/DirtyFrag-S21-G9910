<div align="center"><img src="tools/icon-source.png" alt="DirtyFrag grenade logo" width="116" /><h1>DirtyFrag</h1> <p><strong>不用解鎖就能取得 root，重新開機即消失。</strong></p><p>
  以 <strong>CVE-2026-43284</strong> 為基礎的臨時 Android root 工具。<br />
  專為 Samsung 裝置打造，採用<strong>類似 One UI 的介面</strong>、整合 KernelSU，<br />
  在存在漏洞的裝置上不需要自訂核心，也不需要解鎖 bootloader。
</p><p <p align="center">
  <a href="https://github.com/shunyungwang/DirtyFrag-S21-G9910/releases/latest"><img src="https://img.shields.io/github/v/release/shunyungwang/DirtyFrag-S21-G9910?label=Release&color=brightgreen" alt="Release"></a>
  <img src="https://img.shields.io/badge/Android-12%2B-3DDC84?logo=android&logoColor=white" alt="Android 12+">
<img src="https://img.shields.io/badge/%F0%9F%94%B5-One%20UI%209-555" alt="One UI 9">
  <img src="https://img.shields.io/badge/SU-KernelSU-555" alt="KernelSU">
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/License-GPL--2.0--only-555" alt="GPL-2.0-only">
  </a>
</p><p>
  <a href="https://github.com/shunyungwang/DirtyFrag-S21-G9910/releases/latest"><strong>下載 APK</strong></a>
  &nbsp;·&nbsp; <a href="https://github.com/shunyungwang/DirtyFrag-S21-G9910/issues">回報問題</a>
  &nbsp;·&nbsp; <a href="https://github.com/diabl0w/DFRoot">上游 DFRoot</a>
</p></div>

<p align="center"><a href="README.md">English</a> | <b>繁體中文</b></p>

> [!IMPORTANT]
> 相容性取決於裝置的核心與安全修補。Root 是**暫時性的**。裝置重新開機的那一刻，核心模組、`su`
> 與任何已載入的模組都會消失。重新開機一定會讓手機回到乾淨、未 root 的狀態——如果執行出了問題，
> 這也是復原的路徑。

## 安裝

1. 從 [Releases](https://github.com/shunyungwang/DirtyFrag-S21-G9910/releases/latest) 安裝 DirtyFrag APK。
2. 安裝一個**內建 `libksud.so`** 的 SU 管理器：
   - Samsung —— **必要**：
     - [diabl0w 的 KernelSU](https://github.com/diabl0w/KernelSU/releases)
   - 其他：
     - [KernelSU](https://github.com/tiann/KernelSU/releases/latest)
     - [KernelSU-Next](https://github.com/KernelSU-Next/KernelSU-Next/releases/latest)
     - [KowSU](https://github.com/KOWX712/KernelSU/releases/latest)
     - [BakaSU](https://github.com/Baka-SU/BakaSU/releases/latest)（前身 ReSukiSU）
3. 開啟 DirtyFrag，在 **SU Manager** 卡片選擇你的管理器，然後按下 **Run exploit**。

> [!WARNING]
> 自 1.10（上游 3.2）起，DirtyFrag 不再內建 `ksud` —— 它會從所選管理器自己的 `libksud.so` 暫存出來。
> 沒有提供該函式庫的管理器無法給你 root。舊版建議「安裝管理器的 CI / Actions 版本」已不再適用。

> [!NOTE]
> **Galaxy S21 (SM-G9910)**：本 fork 新增對非 GKI 5.4 原廠核心
> （`5.4.274-qgki-30957850-abG9910ZHSGHZB1`）的支援。DirtyFrag 內嵌 `dfroot-samsung-g9910-5.4.ko`，
> `bootstrap` 會把 `--kmi samsung-g9910` 傳給 `ksud late-load`。有兩種管理器建置可用：
> **KernelSU Manager 32601-5**（`samsung-g9910-v2.2`、`KernelSU-samsung-g9910-32601.apk`，由
> `KernelSU-main/manager` 建置）與 **KernelSU-Next v3.4.2**（`v3.4.2-samsung-g9910`、代碼 `33355`、
> 套件 `com.rifsxd.ksunext`、`KernelSU-Next-samsung-g9910-33355.apk`，由
> `KernelSU-Next-main/manager` 建置）；兩者都已實機驗證。兩者都以內嵌 `kernelsu.ko` 所預期的
> Android debug key 簽章，因此都無法覆蓋安裝在官方 KernelSU 版本上。每個版本的 `kernelsu.ko`
> 各自綁定自己的管理器套件（`me.weishu.kernelsu` 或 `com.rifsxd.ksunext`），所以兩個管理器可以
> 並存；在 DirtyFrag 的 **SU Manager** 卡片選哪一個，就由哪一個取得 root。Zygisk Next 1.5.3 與
> LSPosed 2.2.3 已在此手機實測可用；各元件如何配合請見
> [非 GKI 核心支援](#非-gki-核心支援-galaxy-s21-sm-g9910)。

> [!NOTE]
> `master` 的預發佈版本不會發佈到 Releases。請取最近一次成功
> [Build](https://github.com/shunyungwang/DirtyFrag-S21-G9910/actions/workflows/build.yml) 的 **`DFRoot`**
> artifact：它是已簽章的 release 建置（workflow 會把 `KEYSTORE` secret 還原到
> `app/keystore.jks` 並執行 `assembleRelease`），artifact 內的 APK 位於
> `app/build/outputs/apk/release/dirtyfrag.apk`。有 tag 與沒有 tag 的建置都經過同一道 keystore
> 步驟，所以 `master` 建置帶有正式版的簽章金鑰，可覆蓋安裝為更新，而不是全新安裝。

重新安裝 DirtyFrag 會取得新的 Android UID，所以每次重裝後都必須在管理器裡重新授予權限。

| DirtyFrag 1.19（已 root） | KernelSU Manager 32601-5 | KernelSU-Next Manager 33355-5 | LSPosed Manager 2.2.3 |
| --- | --- | --- | --- |
| <img width="230" height="511" alt="在 Galaxy S21 SM-G9910 上已 root 的 DirtyFrag" src="docs/screenshots/dirtyfrag-s21.webp"> | <img width="230" height="511" alt="在 Galaxy S21 SM-G9910 上處於越獄模式的 KernelSU Manager" src="docs/screenshots/kernelsu-s21.webp"> | <img width="230" height="511" alt="在 Galaxy S21 SM-G9910 上處於越獄模式的 KernelSU-Next Manager v3.4.2-samsung-g9910" src="docs/screenshots/kernelsu-next-s21.webp"> | <img width="230" height="511" alt="在 Galaxy S21 SM-G9910 上已啟用的 LSPosed Manager 2.2.3" src="docs/screenshots/lsposed-s21.webp"> |

截圖攝於 Galaxy S21 SM-G9910（非 GKI 核心 5.4，見[下文](#非-gki-核心支援-galaxy-s21-sm-g9910)）。

## 功能

- 在 App 內選擇你的 SU 管理器
- **Autorun**（開機自動執行）：需開啟 Expert mode，並有失敗鎖定機制，失敗一次後會自動關閉，
  避免一次錯誤的執行把手機弄成開機循環
- **Auto reboot**（軟重啟）：自 1.11（上游 4.1）起可用於所有 KernelSU 衍生版本：`dfroot.ko`
  在 late-load 後會被卸載，然後執行 ksud 自己的 `soft-reboot`
- **KernelSU Modules** 開關：不需 root 即可切換，由核心模組在 ksud 啟動前套用
- RO 分割區保護
- 進階日誌，一點即可存到 Downloads
- 工具列上的 **Odin** 標籤：圓點顯示本次開機裝置是否會回應下載模式請求，點一下可看到判斷所依據的三項資訊
- **可自行寫入的 Odin 存取權**：自 1.17 起，位於 Expert mode 之後且需要 root。同一個標籤上的
  **Recovery Writer** 開關，透過修改 Samsung vault 裡的一個授權位元組，來授權或清除本次開機的下載模式，
  再讀回確認寫入確實生效。原廠會照自己的排程清除該位元組，重新開機也會一併帶走 DirtyFrag 的 root，
  因此 **Autorun Writer** 會在每次重新 root 時再次要求同樣的寫入
- 發佈新版本時，標題本身會變成萊姆綠色的 **Update** 標籤，點一下即可前往 Release
- **英文、簡體中文、越南文介面**
- 不需要 Shizuku

## 常見問題

**Q：日誌顯示 patching 失敗，並說我的裝置沒有漏洞**

A：很遺憾，沒有解法。原因可能是：
  - 你的裝置核心太新
  - 你的裝置廠商回移植了官方緩解措施
  - [意外觸發的緩解措施](https://github.com/V4bel/dirtyfrag/issues/23#issuecomment-4405314290)
    （通常出現在核心 6.1）

**Q：日誌顯示 "SUCCESS" 或 "ksud exited with error"，但我沒有 root**

A：如果 Autorun 卡片上的 **Auto reboot** 已開啟，請先關閉它 —— 管理器無法完成的軟重啟會讓已載入的
模組再次變成未載入。否則請見
[上游討論 69](https://github.com/diabl0w/DFRoot/discussions/69)。

**Q：我安裝了模組，現在啟動 root 就會當掉**

A：把 **KernelSU Modules** 卡片設為 Disabled 後重新 root。這個開關不需要 root 就能切換，這正是重點
—— 當模組就是造成執行當掉的原因時，它是你的逃生門。

**Q：用了模組 + Autorun，現在手機開機循環**

A：Android 通常會偵測到開機循環並提供安全模式；否則在開機時按住 **Volume Down**。進入安全模式後
關閉 Autorun 並把 KernelSU Modules 設為 Disabled，或直接解除安裝 DirtyFrag，等系統穩定再說。
如果你連系統都進不去，從任何 PC 執行 `adb uninstall df.root`，在 user build 上不需要 root。

**Q：進度條停在 0%**

A：那是 App 的日誌標記對應，不是漏洞利用本身。執行視窗是 70 秒 —— 不要重跑「看起來很慢」的執行，
daemon 可能還在運作。

**Q：要怎麼乾淨地移除 root？**

A：取消 root 前，用有 root 權限的檔案管理器刪除 /data/adb/ksu、ksud 與模組殘留。

## 建置

```sh
JAVA_HOME="<Android Studio jbr>" ./gradlew assembleRelease
```

APK 會輸出到 `app/build/outputs/apk/release/dirtyfrag.apk`。

Release 建置以 `app/keystore.jks` 簽章，該檔案列在 gitignore（簽章設定預期別名為 `dirtyfrag`，
兩個密碼也都是 `dirtyfrag`）。建置前請先產生自己的 keystore：

```sh
keytool -genkeypair -v -keystore app/keystore.jks -alias dirtyfrag \
  -keyalg RSA -keysize 2048 -validity 10000 \
  -storepass dirtyfrag -keypass dirtyfrag
```

九個預先建置好的核心模組已提交於 `app/src/main/jni/ko/`：八個 GKI 模組，以及供 Galaxy S21
SM-G9910 非 GKI 5.4 原廠核心使用的 `dfroot-samsung-g9910-5.4.ko`。上游把 GKI 模組列在
gitignore 並在 CI 依 KMI 建置；本 fork 直接提交這些檔案，因此單純 clone 後不需 DDK 工具鏈即可建置。
GKI 模組由本 repo 的 `Build` workflow（`LKMs / <kmi>` jobs）以目前的 `lkm/dfroot.c` 建置，所以
只要該檔案變更就必須重建：執行 workflow，下載 `df-lkm-<kmi>` artifacts，放進這個目錄。S21 模組由
`lkm/dfroot_s21.c` 建置；`lkm/Makefile.s21` 列出對 SM-G9910 核心原始碼樹與 `out/` 設定的 kbuild
指令。若要自行建置，GKI 請用上游的 `make` / podman DDK 流程，`dfroot_s21.c` 則用 S21 工具鏈。

## 運作原理

Android 核心會把 AES-CBC ESP 封包直接解密到以 `splice()` 開啟的檔案的頁快取。透過構造
`IV = AES_ECB_DEC(key, current_content) XOR desired_content`，就能在沒有寫入權限、也不觸發
copy-on-write 的情況下，覆寫已映射共享函式庫中任何 16 位元組對齊的區塊。

漏洞利用以此原語把 shellcode patch 進核心頁快取中的 `libc++.so`。下一次特權程式呼叫被掛鉤的函式時
就會執行 shellcode，透過 `insmod` 載入核心模組。

### 漏洞利用鏈

1. **IpSec transform** —— App 配置一個 `UdpEncapsulationSocket` 與一個 SPI，並透過 `IpSecManager`
   建立 AES-CBC/HMAC-SHA256 ESP transform。
2. **splicehelper -> crash_dump64** —— 用 CBC 原語把 splicehelper splice 進 `crash_dump64`。
   `crash_dump64` 執行於 `crash_dump` SELinux 領域，可以開啟 `untrusted_app` 讀不到的
   `vendor_file` 標記檔案 —— 這正是我們需要的橋接。
3. **dfroot.ko -> vendor_file** —— 核心模組經由該橋接寫入一個標記為 `vendor_file` 的檔案。
4. **libc++ hook**（在 init 觸發，uid=0、tid=1）—— shellcode patch 在
   `std::ostream::sentry::sentry()`。它檢查 uid 與 tid，建立 `/dev/df` 作為一次性互斥鎖以防重入，
   然後在 `vendor_modprobe` 領域執行 `insmod`。
5. **dfroot.ko init** —— 將 SELinux 設為 permissive，在支援的地方透過 kprobes 繞過 DEFEX，再用
   `call_usermodehelper` 執行 bootstrap。在 S21 SM-G9910 的非 GKI 5.4 核心上，`dfroot_s21.c` 改為
   從 `init_task` 推算 KASLR slide、透過 `kallsyms_lookup_name` 解析符號、清除 `selinux_state` /
   `selinux_enforcing`、在複製的 secondary 規則樹中為 `/system/bin/sh` 加入 DEFEX 例外，然後經由
   `call_usermodehelper` 執行同一個 bootstrap。
6. **bootstrap** —— 讀取 App 的 device-protected 設定、沿用 zygote 環境、把分割區設為唯讀、視需要
   停用所有模組，最後從你安裝的 SU 管理器啟動 SU daemon。

## 非 GKI 核心支援 (Galaxy S21 SM-G9910)

本 fork 新增一個非 GKI 目標：Samsung Galaxy S21 (SM-G9910) 原廠核心
`5.4.274-qgki-30957850-abG9910ZHSGHZB1`（Android 15，韌體 G9910ZHSGHZB1）。上游的 GKI 元件
沒有一個能原樣套用：

- `uname -r` 沒有 `androidNN` 字樣，所以 GKI 模組表沒有對應的列。
- 核心以 LTO、CFI 與 `CONFIG_MODVERSIONS` 建置，且 Samsung RKP 保護核心 text 與 rodata。
  上游 `dfroot.ko` 與 GKI KernelSU 模組都使用的 kprobes 與 text patching，在這支手機上會卡死或重開機。
- SELinux 強制執行也會讀取一般的 `selinux_enforcing` 整數，並由共享 status page 提供 `libselinux`
  狀態；兩者都必須清除。
- Samsung DEFEX 會阻擋從 `/data` 與 user-mode-helper 二進位檔以 root 執行，除非路徑列入其規則樹白名單；
  而 `CONFIG_STATIC_USERMODEHELPER` 會讓每個 helper 都經由固定二進位檔執行。

支援分散在這些部分：DirtyFrag App（選擇並投遞 LKM）、S21 LKM（`lkm/dfroot_s21.c`）、`bootstrap`
與 `mrun.sh`、`KernelSU-main/` 下的 KernelSU fork（非 GKI 核心模組、`ksud` 與 Manager），以及
`KernelSU-Next-main/`（KernelSU-Next v3.4.2 的 `ksud` 與 Manager，加上同樣的 S21 修改，見第 6 節）。

`KernelSU-main/` 基於 [diabl0w/KernelSU](https://github.com/diabl0w/KernelSU)，也就是 diabl0w 為
Samsung 打造、[tiann/KernelSU](https://github.com/tiann/KernelSU) 的 fork：tag `samsung-v2.2`
（commit `b38f4096`，2026-10-15）再加上之後兩個 commit 到 `76a088c5`（2026-10-22）。Manager、
`ksud`、KernelSU 核心模組與 Samsung jailbreak 支援（DEFEX / RKP / KDP，`kernel/compat/`）都來自
這個 fork；本 fork 的改動疊在其上。

`KernelSU-Next-main/` 是 [KernelSU-Next](https://github.com/KernelSU-Next/KernelSU-Next) 的 tag
`v3.4.2`（commit `4c706b59`，已移除 `.git`），在其 `ksud` 與 Manager 上套用 S21 修改，讓
KernelSU-Next v3.4.2 管理器也能搭配同一個核心模組運作。

### 實機驗證 (SM-G9910, 2026-12-22 至 2026-12-24)

在韌體 `G9910ZHSGHZB1` 的 Galaxy S21 SM-G9910 上測試（核心
`5.4.274-qgki-30957850-abG9910ZHSGHZB1`，Android 15），包含完整關機後冷開機：

- **DirtyFrag 1.19** 在選取 KernelSU Manager 的情況下成功 root，最後顯示 "Rooted" /
  "Verified"（上方截圖 1）。關閉 Autorun 時，完整關機後不會自行執行；手動執行會取得 root，
  直到下一次關機。
- **KernelSU Manager 32601-5**（`samsung-g9910-v2.2`）顯示「已開始運作 [越獄模式]」，模組已載入、
  模組已啟用（上方截圖 2）。
- **Zygisk Next 1.5.3 (880) 可正常運作**：注入兩個 zygote，並在 32 位元與 64 位元載入 Zygisk
  模組（`zygiskd status`：`zygote_states:2`、`inject_state:1`、`modules64/32: zygisk-sui,
  zygisk_lsposed`）。軟重啟後 ksud 記錄 `CHECK zygisk_injection=true` 與
  `CHECK zygisk_lsposed_loaded=true`。
- **LSPosed 2.2.3 (7982) 可正常運作**：Manager 顯示「已啟用」、API 102、Dex 最佳化封裝器為
  「支援（已注入）」，管理員套件名稱為 `com.android.shell`（上方截圖 4）。軟重啟後 ksud 記錄
  `CHECK lspd_running=true`、`CHECK lsposed_service_started=true`、
  `CHECK lsposed_serial_registration=true`、`CHECK lsposed_system_server_bridge=true` 與
  `CHECK lsposed_secret_code_receiver=true`；KernelSU Manager 裡 LSPosed 模組的 **執行** 按鈕
  可開啟 LSPosed Manager。
- **軟重啟**（DirtyFrag Auto reboot，或 KernelSU Manager -> 軟重啟）全程 26-29 秒，其中
  `refresh-mounts-init` 佔 1.8-1.9 秒。開機完成後 Zygisk Next 與 LSPosed 都重新運作，不需完整重開機。
- **KernelSU-Next v3.4.2 Manager 33355-5**（`v3.4.2-samsung-g9910`、套件 `com.rifsxd.ksunext`，
  2026-12-23/24）：兩個管理器都安裝、且在 DirtyFrag 的 SU Manager 卡片選 **KernelSU-Next** 時，`ksud`
  會載入綁定套件的模組並重新啟動 Next Manager。首頁（上方截圖 3）顯示「工作中」/ `LKM (GKI1)` /
  「越獄模式」、版本 `v3.4.2-samsung-g9910 (33355-5)`、Hook 模式 `Tracepoint`、超級使用者 9、模組 6、
  Zygisk 注入「已啟用」，且沒有「SU 相容已停用」警告。
- **Next Manager 下的 Zygisk Next 與 LSPosed**（2026-12-23）：開啟 Auto reboot 後，軟重啟會重啟
  zygote 並啟動兩者。`zygiskd`（zn-daemon）、zn-nsdaemon-zygote 與 zn-nsdaemon-zygote_secondary
  在執行；`zygisk_lsposed` 與 `zygisk-sui` 的 companion 已載入 zygote；`lspd` 在執行並記錄
  `Zygisk Next monitor ready` 與 `dex2oat mode: exec hook`；ksud 記錄 `CHECK lspd_running=true
  pids=[29001]` 與 `CHECK lspd_serial_proxy_registered=deferred`；Zygisk Next 模組卡片顯示
  `zygote`、`zygote_secondary` 與 `Root: KernelSU (33355)` 都已勾選。2026-12-23 首次執行時，軟重啟
  在 3 秒內被要求了兩次（01:18:34 與 01:18:37）；兩次同時進行的執行互相競爭，Zygisk Next 寫下
  `Last injection failed!` 並把模組標記為停用。現在兩個 `ksud` 建置都會在 `soft_reboot()` 開頭對
  `/data/adb/ksu/soft-reboot.lock` 取非阻斷的 `flock`（單一實例鎖）。2026-12-24 驗證：第一個請求
  （01:49:42.815）持有鎖並於 01:50:14.983 完成，1 秒後（01:49:43.510）的第二個請求被拒絕，記錄
  `another soft reboot is already in progress; refusing this one`。完成的那次記錄
  `CHECK zygisk_injection=true zygote_states=2 inject_state=Some(1)`、
  `CHECK zygisk_lsposed_loaded=true`、`modules64/32: zygisk-sui, zygisk_lsposed`、
  `CHECK lspd_running=true pids=[26637]` 與四項 LSPosed 檢查皆為 true；之後 Next Manager 模組頁的
  Zygisk Next 開關保持開啟（卡片：`zygote`、`zygote_secondary`、`Root: KernelSU (33355)`、
  `1 service(s) injected`），被拒絕後也沒有出現 `zygisksu is disabled`。

### 1. App：模組選擇與投遞

- `app/src/main/jni/ko_select.h` 新增第九列 `{15, 5, 4}`。它的 `kmi` 是從系統屬性讀到的 Android
  release 等級（此處為 `15`），因為核心版本字串沒有 GKI 字樣。`tests/ko_select_test.c` 涵蓋此列：
  在 5.4 核心上等級填錯仍然會選到這個模組，因為 5.4 這條線只有一個模組。
- `app/src/main/jni/ko/dfroot-samsung-g9910-5.4.ko` 由 `lkm/dfroot_s21.c` 建置，並透過
  `app/src/main/jni/exp.c` 的 `.incbin` 區塊（`dfroot_ko_15_5_4_start` / `_end`；列在
  `CMakeLists.txt` 的 `KO_FILES`）內嵌進 `libdfroot.so`。
- 漏洞利用鏈本身沒有改變：`patch_ko()` 選出映像、經由 `crash_dump64` 橋接寫入可讀的 vendor 檔案，
  再由 `libc++` shellcode 載入。差別只在 payload。

### 2. 第一階段 LKM：`lkm/dfroot_s21.c`

S21 模組是獨立於 GKI `lkm/dfroot.c` 的檔案，以 `lkm/Makefile.s21` 對手機自己的核心樹建置
（LTO 建置：`LLVM=1 LD=ld.lld`）。它避開 kprobes 與 text patching，只操作資料：

- **KASLR** —— slide 由匯出的 `init_task` 對照韌體原始連結位址得出。`kallsyms_lookup_name` 的執行期
  位址在使用前會先核對其開頭指令（`sub sp, sp, #304`）；其他符號都透過它按名稱解析。
- **SELinux** —— 清除 `selinux_state[0..1]` 與 `selinux_enforcing` 整數，再呼叫
  `selinux_status_update_setenforce(state, 0)`，讓 `libselinux` 經 mmap 讀取的 status page 也顯示
  permissive。少了最後這個呼叫，init 的 property service 會繼續強制執行，並拒絕 LSPosed 的
  `ctl.start=artd` 之類操作。
- **DEFEX** —— 清除 permissive 功能狀態位元組，把 secondary 規則樹複製到私有緩衝區，附加白名單項目
  （`/system/bin/sh`、bootstrap、ksud，以及 `/data/`、`/system/bin/`、`/system/xbin/`、
  `/system_ext/bin/`、`/vendor/bin/`、`/apex/`、`/sbin/` 的目錄萬用字元），功能標記為
  `UMHBIN_PATH`、`PED_EXCEPTION` 與 `SAFEPLACE_PATH`，再把 `packed_rules_secondary` 指向複本。
  完全沒有修改 text。
- **頁快取** —— 使被 splice 的 `crash_dump64` 頁快取失效，做法與 GKI 模組相同。
- **Bootstrap** —— 以 `call_usermodehelper_setup` / `call_usermodehelper_exec`（`UMH_WAIT_EXEC`）
  啟動 `/system/bin/sh -c "... exec /data/user_de/0/df.root/bootstrap"`；覆寫 `info->path` 為 shell
  以繞過 `CONFIG_STATIC_USERMODEHELPER`，然後回傳 `-ENODEV` 讓模組立即自行卸載。

### 3. bootstrap 與 `mrun.sh`

`app/src/main/jni/bootstrap.c` 在 `is_samsung_g9910()`（`uname -r` 以 `5.4.` 開頭、含 `-qgki-`
與 `G9910`）辨識出這支手機，並在 `ksud late-load --package-name <manager>` 加上
`--kmi samsung-g9910`。它也會把 App 的 `mrun.sh` 部署到 `/data/adb/ksu/mrun.sh`，並在 App 的軟重啟
選項開啟時，等 `late-load` 完成後執行 `/data/adb/ksud soft-reboot`。沒有那次軟重啟，手機只有 `su`：
Zygisk Next 與 LSPosed 是由軟重啟所執行的模組腳本啟動的。

`mrun.sh` 是這個移植的模組執行器。核心模組對 KernelSU 的 `EVENT_SERVICES` 回應「略過」
（`supercall/dispatch.c`），因為模組掛載與服務階段由 `mrun.sh` 負責；曾觀察到 ksud 第二次啟動
導致 watchdog 重設。軟重啟時，`mrun.sh` 有 `refresh-mounts-init` 階段（`INIT_ONLY=1`）：舊 zygotes
已被凍結、即將被終止，因此只需更新 init 的掛載命名空間，新 zygotes 會繼承它。這讓掛載更新從
17-36 秒（舊路徑兩次執行的測量值）縮短到約 2 秒。

### 4. KernelSU 核心模組：`KernelSU-main/kernel-samsung-g9910/`

`KernelSU-main/kernel/` 保持 diabl0w/KernelSU commit `76a088c5` 中的 KernelSU 模組原樣
（包含 `kernel/compat/{jailbreak,kdp,rkp,defex}.c` 的 Samsung jailbreak 程式碼）。非 GKI 5.4 模組
是獨立的樹：`KernelSU-main/kernel-samsung-g9910/`，建置旗標如下：

```
CONFIG_KSU=m CONFIG_KSU_S21_54=y CONFIG_KSU_SAMSUNG_KDP=y
CONFIG_KSU_SAMSUNG_RKP=y CONFIG_KSU_SAMSUNG_DEFEX=y CONFIG_KSU_SAMSUNG_NO_PATCH_TEXT=y
KSU_VERSION=32601 KSU_MANAGER_PACKAGE=me.weishu.kernelsu
```

`KernelSU-main/kernel-samsung-g9910/README.md` 載有完整 kbuild 指令與固定的管理器憑證值。這棵樹也能
建置給 KernelSU-Next 管理器用的模組：設定 `KSU_VERSION=33355 KSU_MANAGER_PACKAGE=com.rifsxd.ksunext
KSU_VERSION_TAG=v3.4.2-samsung-g9910`。這個變體同樣必須設定 `KSU_MANAGER_PACKAGE`：兩個管理器以
同一張 debug 憑證簽章，而核心尋找管理器時，會採用 `/data/app` 下第一個通過憑證檢查的 APK；沒有
綁定套件時，兩個管理器都安裝的情況下，為 Next 建置的模組會選中 `me.weishu.kernelsu`，Next Manager
就顯示「不支援 / 未整合」。為此實作了 KernelSU-Next Manager 會呼叫的兩個 ioctl：
`KSU_IOCTL_GET_HOOK_MODE`（98，回覆 `Tracepoint` 或 `Kprobes`）與 `KSU_IOCTL_GET_VERSION_TAG`
（99，回覆 `KERNEL_SU_VERSION_TAG`，來自 make 變數 `KSU_VERSION_TAG`，預設 `samsung-g9910`）。
另外兩項修改是實機執行後才補上的：

- **`nokprobe` 路徑下的 `su_compat` 功能處理器**（`hook/syscall_hook_manager.c`）：當 `nokprobe=1`
  略過 sucompat kprobes 時，`samsung_sucompat_hook_init()` 仍會呼叫 `ksu_sucompat_init()`。`su`
  重新導向本身走 `sys_enter` tracepoint，但少了這個功能處理器，`GET_FEATURE(su_compat)` 會回報
  不支援，Next Manager 首頁就出現「SU 相容已停用」。
- **未知的功能 id**（`supercall/dispatch.c` 的 `do_get_feature()`）：超出 `KSU_FEATURE_MAX` 的
  feature id（Next Manager 會詢問 6 與 10003）現在固定回報 `supported = 0`，不再回傳未初始化的
  `supported` 旗標。

與 GKI 模組的差異：

- **5.4 相容層**（`compat/s21_54.h`、`compat/mount_ns_54.c`、`compat/selinux_*_54.c`、
  `compat/ss/`）：Samsung 5.4 核心樹幾乎不匯出 `security/selinux/` 的任何東西，所以模組自帶重新
  命名的 policy 輔助函式（`ksu_s21_*`）、針對 G9910 佈局的 policy 快照與發佈程式碼，以及 5.4 的
  掛載命名空間輔助函式。
- **Samsung DEFEX / RKP / KDP**（`compat/samsung_defex.c`、`compat/samsung_kdp.c`，改寫自
  diabl0w/KernelSU 的 `kernel/compat/`）：純資料處理。Root 憑證經由 `prepare_ro_creds` 建成唯讀
  複本，搭配 KDP PGD 輔助與 KDP 參照計數。使用 `nokprobe=1` 時會略過所有 kprobe/kretprobe；su
  路徑改用 `sys_enter` tracepoint 與 dispatcher，因此不會修改核心 text。
- **`nopolicy=1`**：略過發佈新的 SELinux policy，因為在這版韌體上會卡住 AVC。
- **符號解析**（`infra/symbol_resolver.c`、`infra/ksu_bridges.c`）：`kallsyms_lookup_name` 沒有匯出，
  因此透過 `kallsyms_on_each_symbol` 與 bootstrap 掃描尋找符號。建置時保留模組符號表
  （`llvm-objcopy --strip-debug`）。
- **Late-load 模式**（`core/init.c`）：`ksu_late_loaded` 會略過 kprobe 掛鉤與 policy 規則；
  `ksud` 以 `nokprobe=1 nopolicy=1` 載入模組。

預先建置的 `userspace/ksud/bin/aarch64/samsung-g9910_kernelsu.ko` 就是這個模組（已移除 debug
區段）。`ksud` 將它作為 asset 內嵌；`ksuinit` 從記憶體載入，從 `/proc/kallsyms` 解析未定義符號、
完成重定位，並在 `init_module` 回報 vermagic 不符時，以核心要求的 vermagic 重試。

KernelSU-Next 變體的模組是 `KernelSU-Next-main/userspace/ksud/bin/aarch64/samsung-g9910_kernelsu.ko`
（549,416 位元組，sha256 `2add388fdd77f9a8f1b8486d9a886e5cc9c714687afddafdcc59d3d0daa0ca8f`；以
`KSU_MANAGER_PACKAGE=com.rifsxd.ksunext` 建置），內嵌在 KernelSU-Next 的 `ksud`。KernelSU-Next 的 `uapi/feature.h` 多了兩個本模組未實作的功能旗標
（`KSU_FEATURE_SHELL_SU_ADB_ONLY = 6`、`KSU_FEATURE_AVC_SPOOF = 10003`），其 toolkit prctl 命令
（`CHANGE_MANAGER_UID` 與 `uapi/supercall.h` 中其他 100xx/10x 代碼）也未實作；Next 的 `ksud` 與
Manager 不會呼叫它們，Manager 會把這兩個功能列為不支援。

### 5. `ksud` 與 Manager

- **基礎**：`userspace/` 與 `manager/` 來自 diabl0w/KernelSU（`samsung-v2.2`），包含其 Manager 中的
  Samsung / jailbreak 處理。以下項目是本 fork 在其上的改動。
- **KMI 判斷**（`userspace/ksud/src/boot_patch.rs`）：`parse_kmi_from_uname()` 在 `uname -r` 以
  `5.4.` 開頭且含 `-qgki-` 與 `G9910` 時回傳 `samsung-g9910`，因此選用 asset
  `samsung-g9910_kernelsu.ko`。`bootstrap` 也會明確傳入 `--kmi`。
- **late-load**（`userspace/ksud/src/late_load.rs`）：以 `nokprobe=1 nopolicy=1` 載入模組（有要求時
  再加 `allow_shell=1`）；不自行執行 `service` 與 `boot-completed` 腳本階段，因為這個移植由軟重啟
  與 `mrun.sh` 負責；之後會重新啟動 Manager。
- **su 重新導向**（`userspace/ksud/src/utils.rs`）：`install()` 也會把一份所有人可執行的 ksud 複本
  寫到 `/data/local/tmp/dfroot-ksud`。核心會把已允許 App 的 `/system/bin/su` 導向該路徑；暫存在
  DirtyFrag 0700 私有資料目錄裡的複本，其他 App 無法進入。
- **軟重啟**（`userspace/ksud/src/soft_reboot.rs`）：為這個移植改寫。開頭會對
  `/data/adb/ksu/soft-reboot.lock` 取非阻斷的 `flock`（單一實例鎖）：在軟重啟進行中又啟動第二個
  `ksud soft-reboot` 時，第二個會因 `another soft reboot is already in progress; refusing this one`
  被拒絕，所以兩次同時執行不會停掉 lspd/zygiskd 或啟動第二個 zygiskd。此鎖會跨
  `daemonize_with` 的 fork 繼承，並在 daemon 結束時釋放。接著它會停止舊的 lspd 與 zygiskd、
  執行 `mrun.sh refresh-mounts-init`、執行 `mrun.sh services`、等待 lspd（LSPosed 2.2.3 依需求才註冊
  其 "serial" 橋接，所以 lspd 起來後會延後檢查）、終止被凍結的 zygotes、等待新的 system_server 與
  `sys.boot_completed`、透過 `zygiskd status` 檢查 Zygisk Next 注入，並從 framework 重新啟動前就開始
  收集、緩存在記憶體中的 logcat 串流檢查 LSPosed（lspd 程序、service 啟動、bridge、receiver）。串流
  避免了忙碌開機時緩慢的一次性 `logcat -d`，且在串流提早結束時回報 `unknown` 而不是 `false`。
  在 SM-G9910 上測量：整個軟重啟 26-29 秒、`refresh-mounts-init` 1.8-1.9 秒、驗證 0.16 秒
  （使用記憶體串流）。
- **Manager**：`manager/build.gradle.kts` 與 `userspace/ksud/build.rs` 帶有版本後備值
  `32601` / `samsung-g9910-v2.2`（可用 `KSU_MANAGER_VERSION_CODE` / `KSU_MANAGER_VERSION_NAME`
  覆寫），與核心模組的 `KSU_VERSION=32601` 一致。`KsuCli.kt` 會在 root shell 執行
  `ksud soft-reboot`，被拒絕時顯示 toast 通知。
- **預編譯產物**：`userspace/ksud/bin/aarch64/samsung-g9910_kernelsu.ko`、
  `manager/app/src/main/jniLibs/arm64-v8a/libksud.so`（由 `userspace/ksud` 建置，5,264,672
  位元組，sha256 `94e038234b892cd9a63f14a8780f715b4950a86536c25277c610ca34c84e8929`；APK 內的複本
  經精簡為 3,837,936 位元組，sha256
  `c157f02e5f9d26ea6d5c598d79c18c569b36a7eee8bd9a55f60db6914b2816e6`）與根目錄的
  `KernelSU-samsung-g9910-32601.apk`（由 `manager/` 建置，6,461,607 位元組，sha256
  `51ac6e24a2e00920f3c8c06a728920ed6101b120a52228a7a8eb4df1d78a03ba`），以模組所固定的 Android
  debug key 憑證簽章（`KSU_EXPECTED_SIZE=0x2E8`、SHA-256
  `31f7649d33b53bd7df2c33e1f2c35ea38069caf579f4f9ddd150c4b029e9baad`）。APK 的套件為
  `me.weishu.kernelsu`、versionCode `32601`、versionName `samsung-g9910-v2.2`。ksud、libksud 與 APK
  於 2026-12-24 加入軟重啟鎖後重建（只通過建置檢查；在實機驗證過的是 2026-12-22 的較早 APK）。
  它無法覆蓋安裝在官方 KernelSU 版本上。根目錄的 `KernelSU-main.zip` 保留了本樹所依據的
diabl0w/KernelSU 原始快照（commit `76a088c5`，即 tag `samsung-v2.2` 再加上之後兩個 commit）。

### 6. KernelSU-Next v3.4.2 管理器的支援：`KernelSU-Next-main/`

`KernelSU-Next-main/` 是 KernelSU-Next tag `v3.4.2`（`4c706b59`，已移除 `.git`），加上以下 S21
修改，讓 KernelSU-Next v3.4.2 的 Manager 與 `ksud` 能搭配上述模組運作。DirtyFrag App 不需要修改：
它會挑選任何內建 `libksud.so` 的 App，`bootstrap` 則把 `--kmi samsung-g9910 --package-name <套件>`
傳給 `ksud late-load`。

- **`ksud`**（`userspace/ksud/`）：`boot_patch.rs` 的 `parse_kmi_from_uname()` 在 SM-G9910 上回傳
  `samsung-g9910`；`late_load.rs` 以 `nokprobe=1 nopolicy=1`（有要求時再加 `allow_shell=1`）載入內嵌
  模組，不執行 `service` 與 `boot-completed` 腳本階段（與 `KernelSU-main` 一樣由軟重啟與 `mrun.sh`
  負責），之後重新啟動 `{package_name}/com.rifsxd.ksunext.ui.MainActivity`；`utils.rs` 新增
  `install_public_su()`，把 `/proc/self/exe` 複製到 `/data/local/tmp/dfroot-ksud` 供核心的 `su`
  重新導向使用；`soft_reboot.rs` 直接沿用 `KernelSU-main` 的 S21 改寫版，包含其單一實例 `flock`
  （`/data/adb/ksu/soft-reboot.lock`；`mrun.sh refresh-mounts-init` 與 `services`、lspd/zygiskd
  檢查、以記憶體緩衝的 logcat 串流驗證 LSPosed）；`build.rs` 在沒有 git metadata 時後備為版本
  `33355` / `v3.4.2-samsung-g9910`。
- **Manager**（`manager/`）：`build.gradle.kts` 接受 `KSU_MANAGER_VERSION_CODE` /
  `KSU_MANAGER_VERSION_NAME`，沒有 git metadata 時後備為 `33355` / `v3.4.2-samsung-g9910`（v3.4.2
  正式版的 versionCode 是 `33355`，模組也必須回報這個值）；`androidBuildToolsVersion` 由 `36.1.0`
  改為 `36.0.0`。`app/src/main/cpp/uapi` 是根目錄 `uapi/` 的複本：上游以符號連結保存，而 Windows
  上不支援符號連結的 checkout 會把它變成純文字檔，導致 CMake 找不到 `uapi/ksu.h`（`KernelSU-main`
  裡也有同樣的複本）。Manager 其餘部分（包括 `KsuCli.kt` 的 `soft-reboot` 呼叫）維持原樣；Next
  Manager 本身就會在 root shell 執行 `ksud soft-reboot`。
- **綁定管理器套件**：Next 版模組以 `KSU_MANAGER_PACKAGE=com.rifsxd.ksunext` 編譯（見第 4 節），
  所以即使同時安裝了 KernelSU Manager，也只有 Next Manager 會被認可；KernelSU 版模組同樣綁定
  `me.weishu.kernelsu`。
- **產物**：`KernelSU-Next-main/userspace/ksud/bin/aarch64/samsung-g9910_kernelsu.ko`（549,416 位元組，
  sha256 `2add388fdd77f9a8f1b8486d9a886e5cc9c714687afddafdcc59d3d0daa0ca8f`；上述模組，以
  `KSU_MANAGER_PACKAGE=com.rifsxd.ksunext` 建置）、
  `KernelSU-Next-main/manager/app/src/main/jniLibs/arm64-v8a/libksud.so`（由
  `KernelSU-Next-main/userspace/ksud` 建置，4,375,976 位元組，sha256
  `c4e62f04fb6a2001975197ea2266049fe3263c2c08a60c8a72834aa62a1a4a16`；APK 內的複本經精簡為
  4,375,968 位元組，sha256
  `21a008988c592d2ef11b8d7fd975eefa61982902de3f2bd0c17a5bc91179e77e`）與根目錄的
  `KernelSU-Next-samsung-g9910-33355.apk`（7,480,344 位元組，sha256
  `9904e8fd0092bf0ed12be0b717777688f46d1cbfe1cf48eeb38af12dd13bcb3d`；Gradle 輸出檔名為
  `KernelSU_Next_v3.4.2-samsung-g9910_33355-release.apk`）。APK 的套件為 `com.rifsxd.ksunext`、
  versionCode `33355`、versionName `v3.4.2-samsung-g9910`、啟動 Activity 為
  `com.rifsxd.ksunext.ui.MainActivity`，以模組固定的 Android debug 憑證
  `31f7649d33b53bd7df2c33e1f2c35ea38069caf579f4f9ddd150c4b029e9baad` 簽章（V2）。
- **模組安裝腳本修正（2026-12-24）**：`KernelSU-Next-main/userspace/ksud/src/installer.sh` 以
  `include_str!` 內嵌在 `ksud` 中。先前 2026-12-24 的建置是從含 CRLF 換行的檔案編譯，因此在 Next
  Manager 安裝模組會失敗，訊息為 `sh: umask: line 7: illegal mode: 022` 與
  `sh: syntax error: unexpected word (expecting "do")`。該檔現在是 LF（`.gitattributes` 早已對
  `*.sh` 強制 LF），並已重建 `ksud`、`libksud.so` 與 APK。APK 內嵌的腳本已無 CRLF（`umask 022`
  後接 LF），V2 簽章與 badging 檢查皆通過。用重建後的 APK 在手機上實際安裝模組仍待驗證。
- **狀態**：2026-12-23 與 2026-12-24 在 SM-G9910 上實測，兩個管理器都安裝、DirtyFrag 選 KernelSU-Next。
  `ksud late-load --kmi samsung-g9910 --package-name com.rifsxd.ksunext` 成功載入模組並重新啟動
  Next Manager；首頁（上方截圖 3）顯示「工作中」/ `LKM (GKI1)` /「越獄模式」、版本 `v3.4.2-samsung-g9910
  (33355-5)`、Hook 模式 `Tracepoint`、超級使用者 9、模組 6、Zygisk 注入「已啟用」，且沒有
  「SU 相容已停用」警告（`ksud` 部署到 `/data/local/tmp/dfroot-ksud` 的是含鎖的建置，sha256
  `ea442f0d...98e1ef`）。開啟 Auto reboot 後，軟重啟重啟 zygote，並帶起 Zygisk Next（zn-daemon、
  zn-nsdaemon-zygote/zygote_secondary、`zygisk_lsposed` 與 `zygisk-sui` companion）與 LSPosed
  （`lspd`，記錄 `Zygisk Next monitor ready` 與 `dex2oat mode: exec hook`）；ksud 記錄
  `CHECK lspd_running=true pids=[29001]`。Zygisk Next 模組卡片顯示 `zygote`、`zygote_secondary` 與
  `Root: KernelSU (33355)` 已勾選。
  2026-12-23 首次執行時，軟重啟在 3 秒內被要求了兩次（兩個 `ksud soft_reboot` 程序，01:18:34
  與 01:18:37）。兩次執行互相競爭，Zygisk Next 寫下中止訊息（`Last injection failed!`）並把模組
  標記為停用。因此 Next 的 `ksud` 會在 `soft_reboot()` 開頭對 `/data/adb/ksu/soft-reboot.lock`
  取非阻斷的 `flock`（`KernelSU-main` 的 `ksud` 也加入同樣的鎖）。2026-12-24 驗證：第一個請求
  （01:49:42.815）持有鎖並於 01:50:14.983 完成，1 秒後（01:49:43.510）的第二個請求被拒絕，
  記錄 `another soft reboot is already in progress; refusing this one`。完成的那次記錄
  `CHECK zygisk_injection=true zygote_states=2 inject_state=Some(1)`、
  `CHECK zygisk_lsposed_loaded=true`、`modules64/32: zygisk-sui, zygisk_lsposed`、
  `CHECK lspd_running=true pids=[26637]` 與四項 LSPosed 檢查皆為 true；Next Manager 模組頁的
  Zygisk Next 開關保持開啟（卡片：`zygote`、`zygote_secondary`、`Root: KernelSU (33355)`、
  `1 service(s) injected`），被拒絕後也沒有再出現 `zygisksu is disabled`。

### 建置非 GKI 元件

1. **LKM**：以 `lkm/Makefile.s21` 對 SM-G9910 核心樹建置 `lkm/dfroot_s21.c`（Makefile 開頭有完整
   指令），用 `llvm-objcopy --strip-debug` 移除符號，安裝為
   `app/src/main/jni/ko/dfroot-samsung-g9910-5.4.ko`，再以 `./gradlew assembleRelease` 重建 App。
2. **KernelSU 模組**：`KernelSU-main/kernel-samsung-g9910/README.md` 列出旗標、固定的憑證值與
   kbuild 指令；產物放到 `userspace/ksud/bin/aarch64/samsung-g9910_kernelsu.ko`。
3. **ksud**：以 `KSU_PACKAGE_NAME=me.weishu.kernelsu` 為 `aarch64-linux-android` 建置
   `userspace/ksud`，再把 `ksud` 執行檔複製為 `manager/app/src/main/jniLibs/arm64-v8a/libksud.so`。
4. **Manager**：建置 `KernelSU-main/manager`（`assembleRelease`）。在沒有 git metadata 的 checkout
   中，設定 `KSU_MANAGER_VERSION_CODE=32601` 與 `KSU_MANAGER_VERSION_NAME=samsung-g9910-v2.2`。
   安裝產生的 `KernelSU_samsung-g9910-v2.2_32601-release.apk`，並在 DirtyFrag 的 **SU Manager**
   卡片選取它。
5. **KernelSU-Next**：`KernelSU-Next-main/` 走同樣流程：以 `KSU_VERSION=33355
   KSU_MANAGER_PACKAGE=com.rifsxd.ksunext KSU_VERSION_TAG=v3.4.2-samsung-g9910` 建置模組，放到
   `KernelSU-Next-main/userspace/ksud/bin/aarch64/samsung-g9910_kernelsu.ko`；為
   `aarch64-linux-android` 建置 `KernelSU-Next-main/userspace/ksud`（不需要 `KSU_PACKAGE_NAME`），
   複製為 `KernelSU-Next-main/manager/app/src/main/jniLibs/arm64-v8a/libksud.so`；再建置
   `KernelSU-Next-main/manager`（`assembleRelease`）。請用 JDK 21 建置 Manager（Android Studio 的
   JBR 25 不行：prefab CLI 會印出 Java 25 的 "A restricted method in java.lang.System has been
   called" 警告，AGP 8.13.1 會把它當成 CMake 設定失敗）；本次使用 Gradle 9.3.1（wrapper 指定的是
   9.2.0）。沒有 git metadata 時版本後備值會產生 `KernelSU_Next_v3.4.2-samsung-g9910_33355-release.apk`。

### 限制

- 只測試過 SM-G9910 韌體 `G9910ZHSGHZB1`（核心 `5.4.274-qgki-30957850-abG9910ZHSGHZB1`）。
  `lkm/dfroot_s21.c` 寫死了該韌體 `init_task` 與 `kallsyms_lookup_name` 的連結位址；其他 5.4 韌體
  需要重新推算這些值。KernelSU 模組的 SELinux 相容層是對著 Samsung S21 5.4 樹寫的（檔案開頭標示
  `G991BXXSJHZC2` / 5.4.242）。
- 其他非 GKI 核心會被拒絕，不會猜測：表中只有 5.4 這一列，沒有對應列的核心會在 `patch_ko()` 以
  "Non-GKI device? (unsupported)" 失敗。
- 這個移植在開機後才 late-load 模組。沒有軟重啟時只有 `su` 可用；Zygisk Next 與 LSPosed 要等軟重啟
  才會啟動。完整關機後 root 會消失，直到再次執行漏洞利用。
- KernelSU-Next v3.4.2 管理器版本已在同一版韌體的 SM-G9910 上驗證（見上方驗證清單與第 6 節）。
  2026-12-23 遇到的兩次同時軟重啟競爭（Zygisk Next 寫下 `Last injection failed!` 並把模組標記為
  停用）已由兩個 `ksud` 建置中的單一實例 `flock` 處理；2026-12-24 第二次請求被拒絕的那次執行，
  Zygisk Next 開關保持開啟且模組注入成功。重建的 `KernelSU-main` APK（`51ac6e24...`）只通過
  建置檢查；KernelSU Manager 在實機驗證過的是 2026-12-22 的較早建置。

## 致謝

- 上游專案與漏洞利用鏈：https://github.com/diabl0w/DFRoot
- 原始 PoC 與部分程式碼：https://github.com/lsposed/lspromise
- SELinux permissive 核心模組與部分程式碼：https://github.com/polygraphene/DFReroot
- 免權限 XFRM socket 方法：https://github.com/combeng6th/DirtyInit
- S21 非 GKI 移植（o1s / G991B `HZC2`）與原始 `mrun.sh`：
  https://github.com/kurtulusakyuz/dfroot-s21 —— `app/src/main/assets/mrun.sh` 改寫自該 repo
  （授權狀態見[非 GKI 元件的授權](#非-gki-元件的授權)）
- Samsung 版 KernelSU fork（Manager、`ksud`、KernelSU 核心模組與 Samsung jailbreak 支援）：
  https://github.com/diabl0w/KernelSU —— tag `samsung-v2.2`（`b38f4096`，2026-10-15），本專案收錄
  的是其後的 commit `76a088c5`（2026-10-22）（userspace 與 Manager 為 GPL-3.0-or-later；
  kernel 目錄為 GPL-2.0-only）
- 上游 KernelSU 核心模組、`ksud` 與 Manager：https://github.com/tiann/KernelSU（kernel 目錄
  與 `kernel-samsung-g9910` 移植：GPL-2.0-only；userspace 與 Manager：GPL-3.0-or-later）
- KernelSU-Next v3.4.2（`KernelSU-Next-main/` 中的 Manager、`ksud`、kernel 與 `uapi`）：
  https://github.com/KernelSU-Next/KernelSU-Next/tree/v3.4.2 —— tag `v3.4.2`（commit `4c706b59`）
  （`kernel/` 目錄以外皆為 GPL-3.0-or-later；`kernel/` 目錄為 GPL-2.0-only）
- Samsung SM-G9910 核心原始碼：`KernelSU-main/kernel-samsung-g9910/compat/` 下的 SELinux
  輔助程式碼源自於它（GPL-2.0）

## 授權

GPL-2.0-only —— 完整條文在 [LICENSE](LICENSE)，這是上游在 `4ec133c` 加入的檔案，因為上游維護者
要求提供。上游保留其程式碼的著作權；本 fork 疊加在上面的所有內容，自 1.17 合併起，都以同樣的
GPL-2.0-only 授權。

這個單一授權有一個後果，在任何人移植程式碼之前都值得先說清楚：**GPL-2.0-only 不能吸收
GPL-3.0-only 的程式碼**。GPL-3 的參考資料——例如 Samsung 下載模式（Odin）的相關工作——可以閱讀其
行為、記錄格式與 API 命名，但其程式碼不得複製、改寫或連結進本樹。同樣的規則也寫在
[docs/d2-download-mode-writer.md](docs/d2-download-mode-writer.md)。

### 非 GKI 元件的授權

本 repo 也包含 KernelSU 的程式樹，而它不屬於單一授權。請像這裡一樣把各部分分開：

| 元件 | 授權 | 備註 |
| --- | --- | --- |
| DirtyFrag（`app/`、`lkm/`、`tests/`、`tools/`、`docs/`、`d2/`） | GPL-2.0-only | 本 fork 新增的內容，包括 `lkm/dfroot_s21.c`、`lkm/Makefile.s21`、`bootstrap.c` 與本 fork 對 `mrun.sh` 的修改，維持 GPL-2.0-only。`lkm/dfroot_s21.c` 標示 `SPDX-License-Identifier: GPL-2.0`（GPL-2.0-only 的舊版 SPDX 寫法）。`mrun.sh` 改寫自 kurtulusakyuz/dfroot-s21，該 repo 未聲明授權（見下文）。 |
| `KernelSU-main/kernel/` | GPL-2.0-only | diabl0w/KernelSU commit `76a088c5` 中的 KernelSU 核心模組（tiann/KernelSU 的 Samsung fork，包含 `kernel/compat/{jailbreak,kdp,rkp,defex}.c`）。`KernelSU-main/docs/README.md` 說明這種依目錄拆分的方式。 |
| `KernelSU-main/kernel-samsung-g9910/` | GPL-2.0-only | 非 GKI 5.4 版核心模組複本，自帶 `LICENSE`（GPL-2.0）；KDP / DEFEX 處理改寫自 diabl0w/KernelSU 的 `kernel/compat/`。上游著作權標示保留（`hook/*/patch_memory.c` 中的 `Copyright (C) 2023 bmax121`）。 |
| `KernelSU-main/userspace/`、`KernelSU-main/manager/` | GPL-3.0-or-later | 基礎來自 diabl0w/KernelSU `samsung-v2.2`（tiann/KernelSU 的 fork）。依 `KernelSU-main/docs/README.md`，`kernel/` 以外的所有內容皆為 GPL-3.0-or-later。範圍涵蓋本 fork 改過的檔案（`userspace/ksud/src/boot_patch.rs`、`late_load.rs`、`soft_reboot.rs`、`utils.rs`、`userspace/ksud/build.rs`、`manager/.../KsuCli.kt`、`manager/build.gradle.kts`、`values/strings.xml`、`values-zh-rTW/strings.xml`）、預編譯的 `libksud.so` 與 `KernelSU-samsung-g9910-32601.apk`。 |
| `KernelSU-Next-main/kernel/` | GPL-2.0-only | KernelSU-Next tag `v3.4.2` 的核心模組（未修改；`kernel/LICENSE` 為 GPL-2.0，`KernelSU-Next-main/docs/README.md` 說明依目錄拆分）。S21 模組本身是上表的 `KernelSU-main/kernel-samsung-g9910/` 樹，KernelSU-Next 變體也使用它。 |
| `KernelSU-Next-main/uapi/`、`KernelSU-Next-main/userspace/`、`KernelSU-Next-main/manager/` | GPL-3.0-or-later | KernelSU-Next tag `v3.4.2`（`4c706b59`）；依其 `docs/README.md`，`kernel/` 以外皆為 GPL-3.0-or-later（根目錄 `LICENSE` 為 GPL-3.0）。範圍涵蓋本 fork 改過的檔案（`userspace/ksud/src/boot_patch.rs`、`late_load.rs`、`soft_reboot.rs`、`utils.rs`、`userspace/ksud/build.rs`、`manager/build.gradle.kts`）、複製的 `manager/app/src/main/cpp/uapi/` 標頭檔、預編譯的 `userspace/ksud/bin/aarch64/samsung-g9910_kernelsu.ko`、`manager/app/src/main/jniLibs/arm64-v8a/libksud.so` 與 `KernelSU-Next-samsung-g9910-33355.apk`。 |

由此得出以下幾點：

- **不要混合兩種授權。** `GPL-2.0-only` 與 `GPL-3.0-or-later` 無論哪個方向，都不適合結合成衍生作品。
  它們在這裡只是一起放在同一 repo 的獨立作品：DirtyFrag 把 Manager 的 `libksud.so` 當成獨立程式執行，
  透過檔案交換資料，並沒有連結或複製 KernelSU userspace 程式碼。不要把
  `KernelSU-main/userspace/`、`KernelSU-main/manager/`、`KernelSU-Next-main/userspace/` 或
  `KernelSU-Next-main/manager/` 的程式碼複製進 DirtyFrag、`lkm/` 或 `kernel-samsung-g9910/`，也
  不要把 GPL-2.0-only 的核心程式碼複製進 GPL-3.0-or-later 的 userspace。
- **兩棵 KernelSU 樹都維持自己的授權。** diabl0w/KernelSU 與 KernelSU-Next 都沿用 KernelSU 的
  拆分：根目錄 `LICENSE` 是 GPL-3.0，`kernel/LICENSE` 是 GPL-2.0。複製或散布 `KernelSU-main/` 或
  `KernelSU-Next-main/` 時，請保留這兩個檔案與著作權標示。
- **預編譯二進位檔要附上原始碼。** `dirtyfrag.apk`、`dirtyfrag` 內嵌的 LKM（原始碼在 `lkm/`）、
  `samsung-g9910_kernelsu.ko`（原始碼在 `kernel-samsung-g9910/`）、`libksud.so`（原始碼在
  `userspace/ksud/`）與 `KernelSU-samsung-g9910-32601.apk` 都包含 GPL 程式碼；
  `KernelSU-Next-main/userspace/ksud/bin/aarch64/samsung-g9910_kernelsu.ko`、
  `KernelSU-Next-main/manager/app/src/main/jniLibs/arm64-v8a/libksud.so`（原始碼在
  `KernelSU-Next-main/userspace/ksud/`）與 `KernelSU-Next-samsung-g9910-33355.apk` 也一樣。散布這些
  檔案時，請附上對應的原始碼與兩份授權條文。每個 `.ko` 都是內嵌於 GPL-3.0-or-later `ksud`
  執行檔中的 GPL-2.0-only 作品，做法與上游 KernelSU 打包 GKI 模組相同；若這個打包方式對你的散布
  方式有疑慮，可把 `.ko` 當成獨立檔案放在 APK 旁，並同時附上兩份授權條文。
- **複製的檔案保留其標示。** `kernel-samsung-g9910/compat/ss/*.c` 與 `compat/selinux_*_54.c` 改寫自
  Samsung 公開的 GPL-2.0 核心原始碼（`security/selinux`）。原有的著作權行（Stephen Smalley、Tresys、
  Hewlett-Packard、Red Hat、Trusted Computer Solutions、Mellanox 等）與
  `SPDX-License-Identifier: GPL-2.0` 標記都保留。檔案開頭提到的產生腳本
  （`scripts/prepare-private-ss.py`）不在本樹中。
- **修改通告。** GPL-3.0 第 5(a) 條與 GPL-2.0 第 2(a) 條要求修改過的檔案註明曾做修改。本 fork 改過的
  KernelSU 檔案就是上表列出的那些；每個改過的檔案開頭都有簡短的修改通告：`KernelSU-main` 的檔案
  日期為 2026-12-22（本 README 與 `CHANGELOG.md` 記錄為版本 1.19），其
  `userspace/ksud/src/soft_reboot.rs` 另有 2026-12-24 的單一實例鎖修改通告；`KernelSU-Next-main`
  的檔案日期為 2026-12-23（`soft_reboot.rs` 亦為 2026-12-24）；`kernel-samsung-g9910` 是本 fork 自己的
  GPL-2.0-only 樹，其 `include/uapi/supercall.h`、`supercall/dispatch.c`、`Kbuild` 與
  `hook/syscall_hook_manager.c` 於 2026-12-23/24 加入 KernelSU-Next 的 ioctl 與修正。編輯任何檔案時，
  請保留上游的著作權與授權標示。
- **`mrun.sh` 沒有原始作者的明確授權。** `app/src/main/assets/mrun.sh` 改寫自
  [kurtulusakyuz/dfroot-s21](https://github.com/kurtulusakyuz/dfroot-s21) 的
  `app/src/main/assets/mrun.sh`（在該 repo 2026-10-05 第一個 S21 移植 commit 加入；上游
  `diabl0w/DFRoot` 沒有 `mrun.sh`）。該 repo 是 GPL-2.0 `diabl0w/DFRoot` 的 fork，但根目錄沒有
  `LICENSE` 檔（只有 KernelSU 衍生核心程式碼的 `kernel-ksu/LICENSE`）、README 未聲明授權，腳本
  本身也沒有著作權或授權標頭。由於 `mrun.sh` 是新的 S21 程式碼，上游 DFRoot 的 GPL-2.0 不一定
  涵蓋它。使用這個檔案時請保留對 kurtulusakyuz 的署名。本 fork 對 `mrun.sh` 自身的修改（列在
  檔案開頭）為 GPL-2.0-only。散布 forked 建置前，請向作者確認原始腳本的授權，或替換該檔案；
  在作者確認前，不要將原始腳本標示為 GPL-2.0-only。
- **不要加入其他沒有授權的第三方程式碼。** 除了上述 `mrun.sh` 之外，不要把授權不相容或未公開
  來源的程式碼貼進本樹。LSPosed、Zygisk Next 與其他模組是安裝在手機上的獨立專案，並未隨本專案
  一起散布。
