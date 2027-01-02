# YSP Live

<p align="center">🌐 <b>語言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

<p align="center">
  <img src="ios/YspLive/Assets.xcassets/AppIcon.appiconset/AppIcon-1024.png" width="112" alt="YSP Live">
</p>

<p align="center">
  <b>Android TV · Android 手機 · iPhone / iPad · Windows 直播用戶端</b><br>
  隱藏 WebView 完成官方鑑權，原生播放器負責已驗證碼流，官方頁內播放兜底。
</p>

<p align="center">
  <img alt="Release Build" src="https://github.com/shuying-code/ysp-live/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-1.85%2B-orange?logo=rust">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Android%20%7C%20iOS%20%7C%20Windows-2f6fed">
  <img alt="Android" src="https://img.shields.io/badge/Android-6.0%2B-3DDC84?logo=android&logoColor=white">
  <img alt="iOS" src="https://img.shields.io/badge/iOS-17.0%2B-000000?logo=apple&logoColor=white">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <a href="https://github.com/shuying-code/ysp-live/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/ysp-live?color=blue"></a>
</p>

> **合規聲明**：專案僅做播放器與官方頁面之間的技術適配，不提供內容源、不繞過 DRM/付費/會員/地區限制，也沒有內容再分發授權。

---

## 為什麼選擇 ysp-live

- **不偽造官方鑑權**：隱藏 WebView 載入央視頻官方頁面，讓官方 JS 自行完成動態鑑權。
- **原生播放 + 官方回退雙軌**：已驗證頻道交由 libmpv / AVPlayer / mpv，其餘回退官方播放器。
- **多語言職責清晰**：Kotlin / Swift 處理平台 API，Rust（5-crate 工作區）負責共享規則，零框架 JS 負責頁面橋接。
- **最小化敏感資料**：完整播放 URL、token、Cookie 不寫日誌、不持久化。

---

## 功能

- 內建 64 路頻道種子（過濾 VIP 後顯示 51 路免費頻道）。
- Android 手機（`TextureView`）/ TV（`SurfaceView` + D-pad 遙控器）、當天 EPG、背景播放、可選 `kiosk` 變體。
- iOS SwiftUI + 隱藏 WKWebView + AVPlayer + 當天 EPG（不打包 libmpv）。
- Windows WebView2 + mpv，滑鼠移入呼出抽屜與控制項，50/51 免費頻道實測通過（CCTV10 返回 `code=12` 版權限制）。
- 跟隨系統支援 10 種介面語言。

---

## 技術棧與架構

| 語言 / 層 | 主要模組 | 說明 |
|---|---|---|
| **Rust** | `crates/ysp-core` | 頻道模型、URL 校驗、橋訊息、EPG、過渡狀態 |
| **Rust** | `crates/ysp-desktop-mpv` | mpv 行程、JobObject、命名管道 IPC、脫敏日誌 |
| **Rust** | `crates/ysp-desktop-ui` | 浮層控制項範本、EPG 抽屜、點擊監控、錯誤對話框 |
| **Rust** | `crates/ysp-desktop` | 隱藏 WebView2（`tao` / `wry`）與播放編排 |
| **Rust** | `crates/ysp-android-jni` | 匯出 `libysp_core_android.so` |
| **Kotlin / Swift / JS** | `android/`、`ios/`、`assets/auth_bridge.js` | 平台宿主與官方頁面攔截橋 |

**5-Crate 並行 Cargo Workspace & DDD 四層架構**：

```text
auth_bridge.js ──► ysp-core (interfaces -> application -> domain <- infrastructure)
                      ├── ysp-android-jni ──► Android (WebView / libmpv)
                      ├── ysp-desktop-mpv + ysp-desktop-ui ──► ysp-desktop (WebView2 / mpv)
                      └── iOS SwiftUI (WKWebView / AVPlayer)
```

### 為什麼按 Crate（套件）劃分 —— Cargo Workspace 多 Crate 並行

Cargo 的並行排程與增量快取單位是 **Crate**（而非單一 `.rs` 檔案）。單 Crate 架構下，前端檢查只能單執行緒執行，任一改動都會重編整個 Crate。改採扁平寬 DAG 的 **Cargo Workspace** 後，上游 Crate 一旦輸出 `.rmeta` 中繼資料，下游 Crate 即可立即並行編譯（不必等待上游完成 LLVM 程式碼產生）。搭配 `default-members`、`[target.'cfg(...)'.dependencies]` 與分層組態（`[profile.dev]` 的 `debug = "line-tables-only"` 與相依 `opt-level = 1`、`[profile.release-fast]`、`[profile.release]` 的 `lto = "thin"` 即 thin LTO），可獲得最高的建置效率回報。

舊版 3-Crate 佈局中約 81% 的 Rust 程式碼集中在 `ysp-desktop`（62 KB 的 `webview_bridge.rs` 同時耦合了 `mpv` IPC、Win32 浮層 UI 與 `wry`/`tao` WebView2），且缺少 `default-members` 導致桌面建置會白白編譯 Android 的 `ysp-android-jni` `cdylib`。現行 5-Crate 劃分（`default-members = ["crates/ysp-core", "crates/ysp-desktop"]`）：

```mermaid
flowchart BT
    subgraph L0["L0: 跨平台核心（零 UI/WebView/JNI，約 1s 輸出 .rmeta）"]
        CORE["ysp-core<br/>channels.json / EPG / bridge / transition.rs"]
    end

    subgraph L1["L1: 桌面端雙軌正交並行層"]
        MPV["ysp-desktop-mpv<br/>mpv / JobObject / pipe IPC（零 wry/tao）"]
        UI["ysp-desktop-ui<br/>抽屜 / 節目單 / 控制項 / 點擊穿透（零 mpv）"]
    end

    subgraph L2["L2: 分目標產物（default-members 跳過 Android JNI）"]
        DESKTOP["ysp-desktop<br/>bin: ysp-desktop · wry/tao WebView2"]
        JNI["ysp-android-jni<br/>cdylib: libysp_core_android.so"]
    end

    CORE --> MPV
    CORE --> UI
    CORE --> DESKTOP
    CORE --> JNI
    MPV --> DESKTOP
    UI --> DESKTOP
```

| 層級 / Crate | 隔離的重相依或解耦邊界 | 直接效益 |
|---|---|---|
| `crates/ysp-core` | 共用頻道種子、EPG 解析、橋協議與 URL 校驗，並下沉切台狀態機 `transition.rs`；零 UI / WebView / JNI 相依 | 約 1 秒輸出 `.rmeta`，同時驅動桌面與 Android |
| `crates/ysp-desktop-mpv` | 隔離 `mpv` 行程生命週期、Win32 JobObject、命名管道 JSON IPC 與脫敏日誌；零 `wry` / `tao` / `ureq` | 與 `ysp-desktop-ui` 完全解耦並並行編譯 |
| `crates/ysp-desktop-ui` | 隔離浮層控制項、頻道抽屜、EPG 節目單、點擊穿透與錯誤對話框；零 `mpv` 相依 | 與 `ysp-desktop-mpv` 並行編譯 |
| `crates/ysp-desktop`（bin: `ysp-desktop`） | 精簡的隱藏 WebView2（`tao` / `wry`）鑑權橋宿主，協調 `ysp-desktop-mpv` 與 `ysp-desktop-ui` | 縮減重型 WebView2 宿主，降低連結與重編成本 |
| `crates/ysp-android-jni`（cdylib: `ysp_core_android` → `libysp_core_android.so`） | 獨立的 Android `NativeCore` JNI 門面 `cdylib` | 日常桌面建置透過 `default-members` 跳過，且 `build-android-rust.ps1`、`build-desktop.ps1`、`check.ps1` 與 Gradle 維持零改動相容 |

**增量與跨平台建置效益**：
- 修改浮層 UI（`ysp-desktop-ui`）不會重新編譯 `mpv` IPC 或 WebView2 繫結。
- `cargo test -p ysp-core` / `cargo test -p ysp-desktop-mpv` 可在無頭環境約 1 秒完成。
- 桌面 `default-members` 會自動跳過 Android JNI `cdylib`（`ysp-android-jni`）編譯。

---

## 前端與用戶端概覽

- **Android**：`PhoneMainActivity` / `TvMainActivity`（`standard` / `kiosk` 雙變體）。
- **iOS**：原生 SwiftUI + WKWebView + AVPlayer。
- **Windows**：無主控台視窗 Release 桌面端，含頻道/節目單抽屜與切台過渡頁。

---

## 支援的平台

| 平台 | 入口 | 播放後端 | 狀態 |
|---|---|---|---|
| **Android 手機** | `PhoneMainActivity` | WebView + libmpv / 官方 | ✅ Redmi K30S Ultra 實測 |
| **Android TV** | `TvMainActivity` | WebView + libmpv / 官方 | 🧪 待矩陣驗收 |
| **Android Kiosk** | `kiosk` 變體 | 同 Android | 🧪 可選變體 |
| **iPhone / iPad** | SwiftUI + WKWebView | AVPlayer / 官方 | ✅ CI 建置，部分頻道已實測 |
| **Windows x64** | `ysp-desktop` | WebView2 + mpv | 🧪 50/51 免費頻道實測通過 |

---

## 建置

需要 **Rust 1.85+**（`edition = "2021"`）：

```powershell
# Rust 核心測試與靜態檢查
cargo test -p ysp-core
powershell -ExecutionPolicy Bypass -File .\scripts\check.ps1

# Windows 桌面端
cargo build --release -p ysp-desktop
cargo run -p ysp-desktop -- --channel CCTV1

# Android APK
powershell -ExecutionPolicy Bypass -File .\scripts\fetch-android-natives.ps1 -Abi arm64-v8a
powershell -ExecutionPolicy Bypass -File .\scripts\build-android-rust.ps1 -Abi arm64-v8a
Push-Location android; .\gradlew.bat :app:assembleStandardDebug -PyspAbi=arm64-v8a; Pop-Location
```

iOS：`cd ios && brew install xcodegen && xcodegen generate && open YspLive.xcodeproj`。

---

## 預編譯 / 跨平台產物

前往 [最新 Release](https://github.com/shuying-code/ysp-live/releases/latest) 下載 `ysp-live-android-arm64.apk`、`ysp-live-android-armv7.apk`、`ysp-live-ios-unsigned.ipa` 與 `SHA256SUMS.txt`。

- **統一發布工作流**：`.github/workflows/release.yml`（`Release Build`）支援手動觸發（自動遞增 `vXX.XX.XX` 標籤）與標籤觸發。

---

## 使用 / 設定 / 資料目錄

- 環境變數：`YSP_MPV`、`LOCALAPPDATA` / `HOME`、`CARGO_TARGET_DIR`、`ANDROID_HOME` / `ANDROID_NDK_HOME` / `JAVA_HOME`。
- Windows 日誌：`%LOCALAPPDATA%\ysp-live\ysp-live.log`（不含完整 URL/token）；Android/iOS 僅存記憶體。

---

## 橋協議與介面概覽

`assets/auth_bridge.js` 攔截 `/v1/player/get_live_info`，向宿主發送 `bridge_ready`、`live_info`、`playing`、`buffering`、`video_progress`、`playback_error`、`error`。詳見 [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md)。

---

## 專案結構

**5-Crate 並行 Cargo Workspace**：`ysp-core`、`ysp-desktop-mpv`、`ysp-desktop-ui`、`ysp-desktop`、`ysp-android-jni`，另含 `android/`、`ios/`、`assets/`、`docs/`、`scripts/`、`.github/workflows/release.yml`。

---

## 驗收與常見問題（FAQ）

- Android 已於 Redmi K30S Ultra 驗證 13 組模擬視口與天津衛視硬解；Windows 50/51 免費頻道通過（CCTV10 為上游 `code=12` 版權限制）。
- iOS 未簽名 IPA 請參閱 [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md)。

---

## 安全與合規 / 問題回饋（Issues）

- 不破解 DRM、不偽造簽名；Android 內建 libmpv/FFmpeg（GPL-3.0-or-later），iOS 不含 libmpv。
- 回報前請閱讀 **[docs/FEEDBACK.md](docs/FEEDBACK.md)**，安全漏洞請私下透過 [SECURITY.md](SECURITY.md) 回報。

---

## 更新摘要

- **5-Crate 並行架構（v0.2.0）**、統一 `.github/workflows/release.yml`、全量 Rust 原始碼中文逐行註解與 10 種語言 README。詳見 [CHANGELOG.md](CHANGELOG.md)。

---

## 文件

| 檔案 | 內容 |
|---|---|
| [docs/LANGUAGE_AND_MODULES.md](docs/LANGUAGE_AND_MODULES.md) | 語言與模組邊界 |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | 架構與執行邊界 |
| [docs/EXECUTION_PLAN.md](docs/EXECUTION_PLAN.md) | 執行計畫 |
| [docs/ANDROID_AUTOSTART_AND_PRIORITY.md](docs/ANDROID_AUTOSTART_AND_PRIORITY.md) | Android 開機自啟 |
| [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md) | 橋協議規範 |
| [docs/PACKAGING_AND_SIZES.md](docs/PACKAGING_AND_SIZES.md) | 打包體積對比 |
| [docs/TEST_PLAN.md](docs/TEST_PLAN.md) | 測試計畫 |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | 使用回饋指南 |
| [docs/COMPLIANCE.md](docs/COMPLIANCE.md) | 合規與授權 |
| [docs/FEASIBILITY_AND_SIZES.md](docs/FEASIBILITY_AND_SIZES.md) | 可行性與選型 |
| [docs/LIBMPV_ANDROID.md](docs/LIBMPV_ANDROID.md) | Android libmpv 實作 |
| [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | 第三方授權聲明 |
| [ios/README.md](ios/README.md) | iOS 建置說明 |
| [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Windows 側載指南 |
| [CHANGELOG.md](CHANGELOG.md) | 版本紀錄 |
| [CONTRIBUTING.md](CONTRIBUTING.md) | 貢獻指南 |
| [SECURITY.md](SECURITY.md) | 安全策略 |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | 行為準則 |

---

## 授權

程式碼：[MIT License](LICENSE)。詳見 [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) 與 [docs/COMPLIANCE.md](docs/COMPLIANCE.md)。

© 2026 shuying-code
