<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="YSP Live" src="assets/banner-dark.svg" width="100%" />
  </picture>

  <br />
  <img src="ios/YspLive/Assets.xcassets/AppIcon.appiconset/AppIcon-1024.png" width="96" alt="YSP Live Icon" />

  <h1>YSP Live</h1>

  <p><b>Android TV · Android 手機 · iPhone / iPad · Windows · macOS · Linux 直播用戶端</b><br />
  隱藏 WebView 完成官方鑑權，原生播放器負責已驗證碼流，官方頁內播放平滑備援。</p>

  <p>🌐 <b>Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

  <p>
    <a href="https://github.com/shuying-code/ysp-live/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/shuying-code/ysp-live/actions/workflows/ci.yml/badge.svg"></a>
    <a href="https://github.com/shuying-code/ysp-live/actions/workflows/release.yml"><img alt="Release Build" src="https://github.com/shuying-code/ysp-live/actions/workflows/release.yml/badge.svg"></a>
    <a href="https://github.com/shuying-code/ysp-live/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/ysp-live?style=flat-square&color=2f6fed"></a>
    <img alt="Rust" src="https://img.shields.io/badge/Rust-1.85%2B-orange?style=flat-square&logo=rust&logoColor=white">
    <img alt="Android" src="https://img.shields.io/badge/Android-6.0%2B-3DDC84?style=flat-square&logo=android&logoColor=white">
    <img alt="iOS" src="https://img.shields.io/badge/iOS-17.0%2B-000000?style=flat-square&logo=apple&logoColor=white">
    <a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/License-MIT-10b981?style=flat-square"></a>
  </p>

  <p>
    <a href="#highlights"><b>核心亮點</b></a> ·
    <a href="#architecture"><b>架構設計</b></a> ·
    <a href="#platforms"><b>平台與下載</b></a> ·
    <a href="#quick-start"><b>快速開始</b></a> ·
    <a href="#features"><b>功能詳解</b></a> ·
    <a href="#verification"><b>驗收與限制</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#compliance"><b>安全與合規</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/ysp-live/releases/latest">📥 下載最新版</a> ·
    <a href="https://github.com/shuying-code/ysp-live/issues/new?template=bug_report.yml">🐛 回報問題</a> ·
    <a href="docs/LANGUAGE_AND_MODULES.md">📖 模組選型</a> ·
    <a href="CHANGELOG.md">📜 更新日誌</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 目錄導覽</kbd></summary>
  <ul>
  <li><a href="#highlights">核心亮點</a></li>
  <li><a href="#architecture">架構設計</a></li>
  <li><a href="#platforms">平台與下載</a></li>
  <li><a href="#quick-start">快速開始</a></li>
  <li><a href="#features">功能詳解</a></li>
  <li><a href="#verification">驗收與限制</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#compliance">安全與合規</a></li>
  <li><a href="#contributors-trends">貢獻者與趨勢</a></li>
  </ul>
</details>

---

> [!NOTE]
> **專案實測狀態（2026-11-22 / 2026-11-28）**  
> - **Android**：Redmi K30S Ultra（Android 12 / arm64）完成實機播放、切台、EPG、CCTV 備選頁與原生 libmpv 驗證。Android TV、Kiosk、4K/8K/HDR/AVS3 與全部頻道仍需擴大驗證。  
> - **iOS**：GitHub Actions 已建置未簽章 IPA，並在 iPhone Air 上驗證部分頻道。  
> - **Windows**：51 路免費頻道中 **50/51** 實測通過（4 路原生 mpv + 46 路官方 WebView2；CCTV10 因上游版權限制回傳 `code=12`）。

> [!IMPORTANT]
> **合規聲明**  
> 本專案僅做播放器與官方頁面之間的技術適配，**不提供內容來源、不繞過 DRM / 付費 / 會員 / 地區限制**，亦無央視、央視頻或衛視的內容再分發授權。公開發布或商業使用前請自行取得授權並完成第三方授權條款審查。

---

<a id="highlights"></a>

## ✨ 核心亮點

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🔑 不偽造官方鑑權</h3>
      <p>隱藏 WebView 載入央視頻官方頁面，讓官方 JavaScript 自行完成 <code>cKey</code>、<code>signature</code>、<code>token</code>、<code>ysign</code> 等易變鑑權邏輯，避免逆向工程與寫死參數。</p>
    </td>
    <td width="50%" valign="top">
      <h3>🎬 原生播放 + 官方回退雙軌</h3>
      <p>已驗證頻道將 HLS 串流交給 <b>libmpv</b>（Android）/ <b>AVPlayer</b>（iOS）/ <b>mpv</b>（桌面），其餘平滑回退至官方頁內播放器，兼顧流暢度與相容性。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>📺 85 路種子 / 72 路免費頻道</h3>
      <p>內建 40 路央視、24 路衛視、18 路廣東荔枝網、3 路鳳凰秀；過濾 VIP 後顯示 72 路免費頻道，支援當日 EPG 節目表（protobuf 解析）與 CCTV 備選線路。</p>
    </td>
    <td width="50%" valign="top">
      <h3>🌍 多端原生 + 10 國語言 UI</h3>
      <p>Android 手機/TV 雙形態（D-pad 遙控器抽屜、可選 Kiosk）、SwiftUI 原生 iOS、無黑框桌面用戶端（Windows / macOS / Linux），介面自動跟隨 10 種系統語言。</p>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>

## 🏗️ 架構設計

**刻意採用的多語言架構**：平台 API 交給 Kotlin / Swift，共用規則與驗證交給 Rust（5-Crate 工作區），頁面內攔截交給零框架 JavaScript。

```mermaid
flowchart TB
    JS["官方網頁 JS (assets/auth_bridge.js)"] -->|"JSON 橋訊息 (HLS / 畫質 / 狀態)"| CORE["crates/ysp-core (共用核心 · 驗證 / EPG / 狀態機)"]
    CORE --> JNI["crates/ysp-android-jni (libysp_core_android.so)"]
    CORE --> MPV["crates/ysp-desktop-mpv (mpv / JobObject / 管道 IPC)"]
    CORE --> UI["crates/ysp-desktop-ui (浮層控制項 / EPG 抽屜)"]
    JNI --> AND["Kotlin: Android 手機 / TV (WebView + libmpv)"]
    MPV --> DESK["crates/ysp-desktop (WebView2 / 桌面宿主)"]
    UI --> DESK
    JS -.->|"同協定"| IOS["SwiftUI: iOS (WKWebView + AVPlayer)"]
```

**鑑權與播放資料流**

```mermaid
flowchart LR
    Pick["使用者選台"] --> Pause["宿主保存 pid 並暫停舊播放器"]
    Pause --> WV["隱藏 WebView 載入官方頁面"]
    WV --> XHR["攔截 /v1/player/get_live_info"]
    XHR --> Check["Rust / Kotlin / Swift 驗證 HTTPS / host / .m3u8"]
    Check -->|"已驗證原生頻道"| Native["libmpv / AVPlayer / mpv 原生播放"]
    Check -->|"其他或已知碼流異常"| Fallback["官方 WebView 播放器相容回退"]
```

**關鍵安全約束**：不寫死 `cKey`/`token`/`ysign`；不將 `blob:` 交給原生播放器；原生穩定後只保留一條音軌；導覽白名單限定為 `yangshipin.cn`、`cctv.com`、`cctv.cn`、`cntv.cn` 及其子網域；完整播放 URL / token / Cookie 不寫入日誌、通知或本機儲存。

<details>
<summary><b>🧩 展開查看語言模組分工、5-Crate 平行建置圖與目錄結構</b></summary>

| 語言 / 層級 | 主要模組 | 負責內容 |
|---|---|---|
| **Rust（共用核心）** | `crates/ysp-core` | 頻道模型、PID/日期驗證、HLS URL 驗證、橋訊息解析、租約、EPG URL、切台過渡狀態 |
| **Rust（桌面 mpv 層）** | `crates/ysp-desktop-mpv` | mpv 進程生命週期、Win32 JobObject、具名管道 IPC 與脫敏日誌 |
| **Rust（桌面 UI 層）** | `crates/ysp-desktop-ui` | 浮層控制項範本、EPG 抽屜、點擊監控、錯誤對話框 |
| **Rust（桌面宿主）** | `crates/ysp-desktop` | 隱藏 WebView2（`tao 0.37.3` + `wry 0.57.3`）、初始化腳本、IPC 與全螢幕播放 |
| **Rust（Android JNI）** | `crates/ysp-android-jni` | 匯出 `libysp_core_android.so`（`jni 0.21`），供 Kotlin 呼叫 |
| **Kotlin（Android）** | `android/app/src/main/java` | 手機/TV 雙入口、WebView 鑑權、libmpv 播放服務、D-pad、EPG、前景服務、開機自啟、Kiosk |
| **Swift（iOS）** | `ios/YspLive` | SwiftUI、隱藏 WKWebView、AVPlayer、EPG、前後景恢復（不打包 libmpv） |
| **JavaScript（注入橋）** | `assets/auth_bridge.js` | 攔截 XHR/fetch、轉發 HLS、暫停官方媒體、切台/備線輔助函式（零框架） |

```mermaid
flowchart BT
    subgraph L0["L0: 跨平台核心（零 UI/WebView/JNI，約 1s 產生 .rmeta）"]
        CORE["ysp-core (channels.json / EPG / bridge / transition.rs)"]
    end

    subgraph L1["L1: 桌面端雙軌正交平行層"]
        MPV["ysp-desktop-mpv (零 wry/tao)"]
        UI["ysp-desktop-ui (零 mpv)"]
    end

    subgraph L2["L2: 分目標產物（default-members 跳過 Android JNI）"]
        DESKTOP["ysp-desktop (bin: ysp-desktop · wry/tao WebView2)"]
        JNI["ysp-android-jni (cdylib: libysp_core_android.so)"]
    end

    CORE --> MPV
    CORE --> UI
    CORE --> DESKTOP
    CORE --> JNI
    MPV --> DESKTOP
    UI --> DESKTOP
```

#### 目錄結構

```text
ysp-live/
├─ crates/
│  ├─ ysp-core/                 共用核心（DDD 四層）：頻道模型、橋協定、URL 驗證、EPG、過渡狀態與單元測試
│  ├─ ysp-desktop-mpv/          桌面基礎設施層：mpv 進程管理、Win32 JobObject、具名管道 IPC 與脫敏日誌
│  ├─ ysp-desktop-ui/           桌面介面層：浮層控制項範本、EPG 抽屜、點擊監控與錯誤對話框
│  ├─ ysp-desktop/              Windows 桌面宿主：隱藏 WebView2（tao/wry）鑑權橋與播放流程編排
│  └─ ysp-android-jni/          Android JNI 門面（libysp_core_android.so）
├─ android/                     Kotlin Android 手機/TV 宿主，standard/kiosk 雙變體
├─ ios/                         SwiftUI + WKWebView + AVPlayer 原生入口（含 XcodeGen 設定與側載文件）
├─ assets/                      channels.json 與 auth_bridge.js
├─ docs/                        架構、語言邊界、自啟、橋協定、體積、測試、合規與回饋文件
├─ scripts/                     建置、執行、原生函式庫下載、顯示矩陣測試與靜態檢查腳本
├─ .github/workflows/           統一發布工作流程（release.yml）
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
```

> `android/app/src/main/jniLibs` 中的 `.so` 預設被 `.gitignore` 忽略，重新 clone 後需執行 `scripts/fetch-android-natives.ps1`。

</details>

---

<a id="platforms"></a>

## 💻 支援的平台與產物

前往 [最新 Release](https://github.com/shuying-code/ysp-live/releases/latest) 下載（含 `SHA256SUMS.txt`）：

| 平台 | 架構 / 入口 | 預編譯產物 | 目前狀態 |
|---|---|---|---|
| **Android 手機 / TV** | `arm64-v8a` / `armeabi-v7a` / `x86_64` | `ysp-live-android-{arm64,armv7,x86_64}.apk`（除錯簽章） | ✅ 手機實機已驗證；TV 仍需矩陣驗收 |
| **Android Kiosk** | `arm64-v8a`（含 HOME alias） | `ysp-live-android-kiosk-arm64.apk` | 🧪 可選變體 |
| **iPhone / iPad** | `arm64`（SwiftUI + AVPlayer） | `ysp-live-ios-unsigned.ipa`（未簽章，需自簽側載） | ✅ 可建置；部分頻道於 iPhone Air 驗證 |
| **Windows** | x64（`ysp-desktop`） | `ysp-live-windows-x64-setup.exe` / `.zip` / `.exe` | ✅ 50/51 免費頻道實測通過 |
| **macOS** | Universal（`arm64` + `x86_64`） | `ysp-live-macos-universal.dmg` / `.tar.gz`（ad-hoc） | 🧪 CI 自動打包 |
| **Linux** | x64（WebKit2GTK 4.1） | `ysp-live-linux-x64.AppImage` / `.deb` / `.tar.gz` | 🧪 CI 自動打包 |

> 桌面端 `mpv` 為可選項：未偵測到 `mpv`（且未設定 `YSP_MPV`）時自動回退內建官方 WebView 播放器。Android 除錯簽章憑證之間無法直接覆蓋安裝；iOS 免費 Apple ID 簽章通常 7 天過期（詳見 [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md)）。

---

<a id="quick-start"></a>

## 🚀 快速開始

- **Android**：下載對應架構 APK 側載安裝；手機點擊開啟頻道抽屜，電視用遙控器方向鍵喚起清單、上下切台、右鍵看當日節目表、左鍵返回。
- **桌面端**：啟動安裝程式或可執行檔（支援 `--channel CCTV1`、`--pid <pid>`、`--list-channels`）；移動滑鼠呼出左側抽屜、視窗控制與畫質選單，<kbd>Esc</kbd> 收合，<kbd>Ctrl</kbd>+<kbd>Q</kbd> / <kbd>Cmd</kbd>+<kbd>Q</kbd> 退出。
- **iOS**：依 [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) 或 Xcode 簽章安裝。

<details>
<summary><b>🛠️ 展開查看原始碼建置指令（Rust / Windows / Android / iOS / macOS / Linux）</b></summary>

需要 **Rust 1.85+**（`edition = "2021"`），Android 需 JDK 17 + SDK/NDK `26.1.10909125`，iOS 需 macOS + Xcode + XcodeGen。

```powershell
# 1. Rust 核心測試與靜態檢查
$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA 'ysp-live\cargo-target'
cargo test -p ysp-core
powershell -ExecutionPolicy Bypass -File .\scripts\check.ps1

# 2. Windows 桌面端（可選指定 YSP_MPV）
$env:YSP_MPV = 'C:\path\to\mpv.exe'
powershell -ExecutionPolicy Bypass -File .\scripts\run-desktop.ps1 -Channel CCTV1 -Visible -RunSeconds 30
cargo build --release -p ysp-desktop
cargo run -p ysp-desktop -- --channel CCTV1

# 3. Android（standard / kiosk）
$env:ANDROID_HOME = 'C:\Android\Sdk'
$env:ANDROID_NDK_HOME = 'C:\Android\Sdk\ndk\26.1.10909125'
$env:JAVA_HOME = 'C:\Program Files\Java\jdk-17'
powershell -ExecutionPolicy Bypass -File .\scripts\fetch-android-natives.ps1 -Abi arm64-v8a
powershell -ExecutionPolicy Bypass -File .\scripts\build-android-rust.ps1 -Abi arm64-v8a
Push-Location android
.\gradlew.bat :app:assembleStandardDebug -PyspAbi=arm64-v8a
.\gradlew.bat :app:assembleKioskRelease -PyspAbi=arm64-v8a
Pop-Location
```

```bash
# 4. iOS（XcodeGen）
cd ios && brew install xcodegen && xcodegen generate && open YspLive.xcodeproj

# 5. macOS / Linux 桌面端（Ubuntu/Debian 需先安裝 GTK3 與 WebKit2GTK 4.1 開發套件）
cargo test --workspace --exclude ysp-android-jni
cargo build --release -p ysp-desktop
```

</details>

---

<a id="features"></a>

## 📖 功能詳解

<details>
<summary><b>展開查看全部功能特性、環境變數、資料目錄與橋協定規範</b></summary>

#### 核心功能列表

- **多來源直播入口**：內建 85 路頻道種子（40 路央視、24 路衛視、18 路廣東荔枝網、3 路鳳凰秀），過濾 VIP/付費檔後顯示 72 路免費頻道。
- **Android 雙形態**：手機 `LAUNCHER` + `TextureView`，電視 `LEANBACK_LAUNCHER` + `SurfaceView`；D-pad 喚起頻道清單、上下切台、右鍵節目表、左鍵返回、5 秒自動收合。
- **當日 EPG & CCTV 備選線路**：protobuf 原生解析並快取當日節目表；主流 CCTV 主來源 10 秒未起播或失敗可切換央視網直播頁作為備選。
- **背景與常駐播放**：Android `mediaPlayback` 前景服務 + 媒體通知；iOS 背景音訊模式；可選 `kiosk` 變體增加 HOME activity-alias。
- **多語言介面**：Android 與 iOS 跟隨系統語言，支援 10 種語言（Android 13+ 支援分應用程式語言）。
- **Windows 互動與策略**：滑鼠移動呼出左側頻道/節目表、右上角「縮小 / 全螢幕 / 退出」、右下角畫質；切台全螢幕過渡頁；拖曳視窗時控制項即時跟隨；4 路原生 mpv + 46 路官方 WebView2。

#### 常用環境變數與日誌路徑

| 變數 | 適用範圍 | 說明 |
|---|---|---|
| `YSP_MPV` | Windows 桌面端 | 指定 `mpv.exe` 絕對路徑（一旦設定不再回退搜尋） |
| `LOCALAPPDATA` / `HOME` | 桌面端日誌 | Windows：`%LOCALAPPDATA%\ysp-live\ysp-live.log`；macOS/Linux：`$HOME/ysp-live/ysp-live.log` |
| `CARGO_TARGET_DIR` | 本機建置 | 建議放至 `%LOCALAPPDATA%\ysp-live\cargo-target` |
| `ANDROID_HOME` / `ANDROID_NDK_HOME` / `JAVA_HOME` | Android 建置 | Android SDK、NDK（`26.1.10909125`）與 JDK 17 路徑 |

Android / iOS 播放 URL 僅保存在進程記憶體中，不寫入 SharedPreferences、不寫入通知、不做當機回報。

#### 橋協定（`assets/auth_bridge.js`）

| 方向 | 訊息 / 函式 | 說明 |
|---|---|---|
| 頁面 → 宿主 | `bridge_ready` | 注入腳本已就緒 |
| 頁面 → 宿主 | `live_info` | 擷取的 `playurl`（HTTPS `.m3u8`）、`defn`、`livepid`、`formats`、`backupurls` |
| 頁面 → 宿主 | `playing` / `buffering` / `video_progress` | 出畫尺寸、緩衝與 iOS 2 秒心跳 |
| 頁面 → 宿主 | `playback_error` / `error` | 播放失敗或頁面錯誤提示（不含鑑權 header 或完整 URL） |
| 宿主 → 頁面 | `window.__yspApplyLiveQuality(fn)` | 請求切換畫質 |
| 宿主 → 頁面 | `window.__yspPlayBackupUrl(url)` / `window.__yspStopBackupPlayer()` | 啟用/停止官方 `backurl_list` 備用 CDN |

完整規範見 [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md)。

</details>

---

<a id="verification"></a>

## 🧪 驗收與限制

<details>
<summary><b>展開查看已驗收範圍、目前限制與體積參考</b></summary>

- **Android**：Redmi K30S Ultra（`M2007J3SC`，Android 12，arm64）實測 CCTV1/CCTV5、北京衛視、江蘇衛視官方播放、CCTV1 備選頁與天津衛視 libmpv MediaCodec 硬解；13 組模擬視口完成顯示矩陣驗收。
- **iOS**：Actions 建置未簽章 IPA 並經 Sideloadly 於 iPhone Air 完成部分頻道 120 秒出畫複測。
- **Windows**：51 路免費頻道中 50 路可播放（46 官方 WebView2 + 4 原生 mpv）；CCTV10 上游版權限制回傳 `code=12`。
- **目前限制**：Android 原生白名單目前僅天津衛視；部分上游 TS/H.264 碼流在桌面軟體解碼會出現綠紫塊，回退官方播放器正常；Android TV / D-pad / Kiosk / 4K/8K/HDR/AVS3 / `MediaSession` 仍需擴大驗收；iOS 央視網網頁備選頁預設關閉。

| 產物（2026-11-19 arm64） | 位元組數 | 約 |
|---|---:|---:|
| `standard` arm64 debug / release unsigned | 32,119,583 / 31,587,300 | 32.1 / 31.6 MB |
| `kiosk` arm64 debug | 32,120,410 | 32.1 MB |
| `standard` arm64 AAB | 15,203,349 | 15.2 MB |
| `standard` universal debug（arm64 + x86_64） | 68,120,196 | 68.1 MB |
| Rust JNI `libysp_core_android.so` arm64 | 574,208 | 0.57 MB |

</details>

---

<a id="faq"></a>

## ❓ 常見問題

<details>
<summary><b>為什麼不直接抓包寫死 <code>cKey</code> / <code>token</code>？</b></summary>
官方鑑權參數易變且存在風控；透過隱藏 WebView 讓官方 JS 自行鑑權更穩定，也遵守不偽造簽章的邊界。
</details>

<details>
<summary><b>為什麼 CCTV10 無法播放？</b></summary>
央視頻官方介面回傳 `code=12`「應版權方要求，暫停提供直播訊號」，屬於上游版權限制，並非用戶端故障。
</details>

<details>
<summary><b>為什麼 Android 除錯簽章 APK 無法直接覆蓋安裝？</b></summary>
不同的除錯憑證簽章不相容；重新安裝前需移除舊套件，正式分發請自行設定發布簽章。
</details>

<details>
<summary><b>iOS 未簽章 IPA 怎麼安裝？Windows 提示找不到 mpv 怎麼辦？</b></summary>
iOS 可使用 Sideloadly、AltStore 或 Xcode 自行簽章安裝（詳見 [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md)）。Windows 可安裝 mpv 加入 `PATH` 或設定 `YSP_MPV`；未安裝時也會自動回退官方 WebView 播放器。
</details>

---

<a id="compliance"></a>

## 🔐 安全與合規

- 不實作 DRM 解密、付費繞過、去廣告、地區繞過或介面簽章偽造；完整 URL、token、Cookie 不落盤不寫日誌。
- Android APK 內建的 libmpv/FFmpeg 原生函式庫為 GPL-3.0-or-later 建置（分發前須滿足對應授權條款義務）；iOS 套件不包含 libmpv。
- 本專案沒有節目內容分發授權；商業發布前須取得授權並審查 mpv/FFmpeg 授權與專利。詳情見 [docs/COMPLIANCE.md](docs/COMPLIANCE.md) 與 [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md)。

<details>
<summary><b>📚 展開查看完整文件索引</b></summary>

| 檔案 | 內容 |
|---|---|
| [docs/LANGUAGE_AND_MODULES.md](docs/LANGUAGE_AND_MODULES.md) | 語言與功能模組選型 |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | 架構與執行邊界 |
| [docs/EXECUTION_PLAN.md](docs/EXECUTION_PLAN.md) | 執行計畫 |
| [docs/ANDROID_AUTOSTART_AND_PRIORITY.md](docs/ANDROID_AUTOSTART_AND_PRIORITY.md) | Android 開機自啟與「最高優先級」 |
| [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md) | 橋協定規範 |
| [docs/PACKAGING_AND_SIZES.md](docs/PACKAGING_AND_SIZES.md) | 打包體積對比 |
| [docs/TEST_PLAN.md](docs/TEST_PLAN.md) | 測試計畫 |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | 使用回饋指南 |
| [docs/COMPLIANCE.md](docs/COMPLIANCE.md) | 合規與內容授權 |
| [docs/FEASIBILITY_AND_SIZES.md](docs/FEASIBILITY_AND_SIZES.md) | 可行性 / 平台選型 / 體積方案 |
| [docs/LIBMPV_ANDROID.md](docs/LIBMPV_ANDROID.md) | Android libmpv 實作與體積 |
| [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | 第三方授權與分發邊界 |
| [ios/README.md](ios/README.md) · [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | iOS 建置與 Windows 側載指南 |

</details>

---

<a id="community"></a>

## 🤝 參與貢獻與回饋

提交前請先閱讀 [使用回饋指南](docs/FEEDBACK.md)，並移除完整 HLS 位址、token、Cookie、Apple ID 與裝置識別碼。

- 🐞 [Bug / 播放問題](https://github.com/shuying-code/ysp-live/issues/new?template=bug_report.yml) · 💡 [功能建議](https://github.com/shuying-code/ysp-live/issues/new?template=feature_request.yml) · ❓ [使用諮詢](https://github.com/shuying-code/ysp-live/issues/new?template=question.yml) · 🔐 [私下回報安全漏洞](https://github.com/shuying-code/ysp-live/security/advisories/new)
- 📜 [更新日誌](CHANGELOG.md) · 🤝 [貢獻指南](CONTRIBUTING.md) · 🔐 [安全政策](SECURITY.md) · ⚖️ [行為準則](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 貢獻者與趨勢

<a href="https://github.com/shuying-code/ysp-live/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=shuying-code/ysp-live" alt="Contributors" />
</a>

<br /><br />

<details>
  <summary><kbd>📈 Star History</kbd></summary>
  <br />
  <a href="https://star-history.com/#shuying-code/ysp-live&Date">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=shuying-code/ysp-live&type=Date&theme=dark" />
      <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=shuying-code/ysp-live&type=Date" />
      <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=shuying-code/ysp-live&type=Date" width="100%" />
    </picture>
  </a>
</details>

<div align="center">
  <br />
  <p>⭐ 如果 <b>YSP Live</b> 對你有幫助，歡迎點一顆 Star 支持開源開發！</p>
  <p>
    <a href="https://github.com/shuying-code/ysp-live/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/ysp-live/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">更多開源專案 (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ 返回頂部</a>)</p>
