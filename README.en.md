<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="YSP Live" src="assets/banner-dark.svg" width="100%" />
  </picture>
</div>
# YSP Live

<p align="center">🌐 <b>语言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

<p align="center">
  <img src="ios/YspLive/Assets.xcassets/AppIcon.appiconset/AppIcon-1024.png" width="112" alt="YSP Live">
</p>

<p align="center">
  <b>Android TV · Android Phone · iPhone / iPad · Windows Live Client</b><br>
  Hidden WebView handles official authentication, native players handle verified streams, and the official in-page player acts as fallback.
</p>

<p align="center">
  <a href="https://github.com/shuying-code/ysp-live/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/shuying-code/ysp-live/actions/workflows/ci.yml/badge.svg"></a>
  <img alt="Release Build" src="https://github.com/shuying-code/ysp-live/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-1.85%2B-orange?logo=rust">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Android%20%7C%20iOS%20%7C%20Windows-2f6fed">
  <img alt="Android" src="https://img.shields.io/badge/Android-6.0%2B-3DDC84?logo=android&logoColor=white">
  <img alt="iOS" src="https://img.shields.io/badge/iOS-17.0%2B-000000?logo=apple&logoColor=white">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <a href="https://github.com/shuying-code/ysp-live/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/ysp-live?color=blue"></a>
</p>

> **Project Status (2026-11-22)**: Android phone verified on Redmi K30S Ultra (Android 12 / arm64) for playback, channel switching, EPG, CCTV fallback page, and native libmpv. iOS unsigned IPA built via GitHub Actions and verified on selected channels on iPhone Air. Android TV, autostart, Kiosk, 4K/8K/HDR/AVS3, and full channel matrix still need broader verification.

> **Windows Status (2026-11-28)**: Tested 50 free channels (excluding Tianjin Satellite TV): 49 passed; Tianjin Satellite TV passed on retest (50/51 total). CCTV10 returns `code=12` from the official API due to upstream copyright restrictions. Window/fullscreen/quality switching, hover controls, transition screen, and window-drag tracking are verified.

> **Compliance Notice**: This project only provides technical adaptation between players and official web pages. It does not supply content sources, bypass DRM/paywalls/memberships/geo-restrictions, or hold redistribution rights. Obtain proper authorization and review third-party licenses before public or commercial distribution.

---

## Why Choose ysp-live

- **No forged authentication**: loads the official Yangshipin page in a hidden WebView so official JavaScript handles dynamic `cKey`, `signature`, `token`, and `ysign` parameters.
- **Native playback + official fallback**: verified channels hand HLS streams to libmpv / AVPlayer / mpv; all others fall back smoothly to the official in-page player.
- **Clear multi-language boundaries**: Kotlin / Swift own platform APIs, Rust (5-crate workspace) owns shared validation and rules, and zero-framework JavaScript handles in-page interception.
- **Minimal sensitive data**: full playback URLs, tokens, and cookies are never logged, shown in notifications, or persisted; no crash reporting.

---

## Features

- **CCTV / Satellite TV channels**: 64 channel seeds (40 CCTV, 24 provincial), displaying 51 free channels after filtering VIP/paid tiers.
- **Official JS authentication**: hidden WebView runs the official page auth flow without reverse-engineering or hardcoding secrets.
- **Dual-track playback**: native libmpv / AVPlayer / mpv for verified channels, official WebView player fallback for others.
- **Dual Android form factors**: phone (`LAUNCHER` + `TextureView`) and TV (`LEANBACK_LAUNCHER` + `SurfaceView`) share one core.
- **TV remote UX**: landscape fullscreen, D-pad channel drawer, up/down switching, right for EPG, left to go back, 5-second auto-hide.
- **Same-day EPG**: protobuf guide parsed natively and cached, highlighting the current program.
- **Seamless switching & recovery**: in-page `changeTV()`, old-callback isolation, and automatic re-auth on stream errors/expiry.
- **CCTV fallback page**: falls back to CCTV's web page if the primary source fails within 10 seconds.
- **Background playback**: Android `mediaPlayback` foreground service and iOS background audio via AVPlayer.
- **10-language UI**: follows system language on Android & iOS (en, zh-CN, zh-TW, ja, ko, es, fr, de, pt-BR, ru).
- **Optional Kiosk variant**: `kiosk` flavor adds a HOME activity-alias without silently changing system defaults.
- **Windows desktop UI**: hover reveals channel/EPG drawer, top-right minimize/fullscreen/exit buttons, and bottom-right quality selector with fullscreen transition overlay.

---

## Tech Stack & Architecture

| Language / Layer | Module | Responsibility |
|---|---|---|
| **Rust (Shared Core)** | `crates/ysp-core` | Channel model, PID/date/HLS URL validation, bridge parsing, lease, EPG URL, transition state (`serde`, `url`, `thiserror`) |
| **Rust (Desktop mpv)** | `crates/ysp-desktop-mpv` | mpv process lifecycle, Win32 JobObject, named-pipe IPC, redacted logging |
| **Rust (Desktop UI)** | `crates/ysp-desktop-ui` | Overlay UI templates, EPG drawer, click watcher, error dialogs (`ureq`, `windows-sys`) |
| **Rust (Desktop Host)** | `crates/ysp-desktop` | Hidden WebView2 (`tao 0.37.3` + `wry 0.57.3`), init script, IPC & fullscreen playback |
| **Rust (Android JNI)** | `crates/ysp-android-jni` | Exports `libysp_core_android.so` (`jni 0.21`) for Kotlin |
| **Kotlin (Android)** | `android/app/src/main/java` | Phone/TV activities, WebView auth, libmpv service, D-pad, EPG, foreground service, autostart, Kiosk |
| **Swift (iOS)** | `ios/YspLive` | SwiftUI, hidden WKWebView, AVPlayer, EPG, background recovery (no libmpv) |
| **JavaScript (Bridge)** | `assets/auth_bridge.js` | XHR/fetch interception, HLS forwarding, pausing official media, backup helpers |
| **Build & CI** | `android/*.kts`, `scripts/`, `.github/workflows/release.yml` | Native lib fetching, JNI build, unified Release Build workflow |

**5-Crate Parallel Cargo Workspace & DDD Four-Layer Architecture**

```text
Official page JavaScript (assets/auth_bridge.js): official auth & in-page playback
        │  JSON bridge messages (HLS URL, quality, state)
        ▼
crates/ysp-core (interfaces -> application -> domain <- infrastructure)
        │  validates channels, URLs, bridge messages, dates, leases & transitions
        ├── crates/ysp-android-jni ──► Kotlin: Android WebView / libmpv / D-pad / foreground service
        ├── crates/ysp-desktop-mpv ┐
        ├── crates/ysp-desktop-ui  ├──► crates/ysp-desktop: Windows WebView2 / mpv desktop client
        └── (Swift host follows the same protocol: iOS WKWebView / AVPlayer / SwiftUI)
```

See [docs/LANGUAGE_AND_MODULES.md](docs/LANGUAGE_AND_MODULES.md) and [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

### Why Split by Crate — Cargo Workspace Multi-Crate Parallelism

Cargo's concurrency and incremental-cache unit is the **Crate** (not individual `.rs` files). In a single crate, front-end checks run single-threaded and any edit rebuilds the entire crate. With a wide, flat DAG **Cargo Workspace**, downstream crates start compiling in parallel as soon as upstream `.rmeta` metadata is emitted (without waiting for LLVM codegen). Combined with `default-members`, `[target.'cfg(...)'.dependencies]`, and tiered profiles (`[profile.dev]` with `debug = "line-tables-only"` and `opt-level = 1` deps, `[profile.release-fast]`, and `[profile.release]` with `lto = "thin"` / thin LTO), this delivers the highest build-speed ROI.

In the legacy 3-crate layout, ~81% of the Rust code sat inside `ysp-desktop` (including a 62 KB `webview_bridge.rs` coupling `mpv` IPC, Win32 overlay UI, and `wry`/`tao` WebView2), and the missing `default-members` caused desktop builds to wastefully compile Android's `ysp-android-jni` `cdylib`. The current 5-crate split (`default-members = ["crates/ysp-core", "crates/ysp-desktop"]`) resolves this cleanly:

```mermaid
flowchart BT
    subgraph L0["L0: Cross-platform core (zero UI/WebView/JNI, ~1s .rmeta)"]
        CORE["ysp-core<br/>channels.json / EPG / bridge / transition.rs"]
    end

    subgraph L1["L1: Desktop dual-track orthogonal parallel layer"]
        MPV["ysp-desktop-mpv<br/>mpv / JobObject / pipe IPC (zero wry/tao)"]
        UI["ysp-desktop-ui<br/>drawer / guide / controls / click-through (zero mpv)"]
    end

    subgraph L2["L2: Per-target artifacts (default-members skips Android JNI)"]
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

| Layer / Crate | Isolated heavy deps or decoupling boundary | Direct benefit |
|---|---|---|
| `crates/ysp-core` | Shared channel seed, EPG parsing, bridge protocol & URL validation, plus sunken channel-switch state machine `transition.rs`; zero UI / WebView / JNI deps | Emits `.rmeta` in ~1s and powers both desktop and Android |
| `crates/ysp-desktop-mpv` | Isolates `mpv` process lifecycle, Win32 JobObject, named-pipe JSON IPC, and sanitized logging; zero `wry` / `tao` / `ureq` | Decoupled from UI and compiles in parallel with `ysp-desktop-ui` |
| `crates/ysp-desktop-ui` | Isolates overlay controls, channel drawer, EPG guide, click-through & error dialogs; zero `mpv` deps | Compiles in parallel with `ysp-desktop-mpv`; UI edits skip `mpv` |
| `crates/ysp-desktop` (bin: `ysp-desktop`) | Thin hidden WebView2 (`tao` / `wry`) auth bridge host coordinating `ysp-desktop-mpv` & `ysp-desktop-ui` | Keeps the heavy WebView2 host small and fast to relink |
| `crates/ysp-android-jni` (cdylib: `ysp_core_android` → `libysp_core_android.so`) | Standalone Android `NativeCore` JNI facade `cdylib` | Skipped during routine desktop builds via `default-members`, keeping `build-android-rust.ps1`, `build-desktop.ps1`, `check.ps1`, and Gradle zero-change compatible |

**Incremental & cross-platform build wins**:
- Editing overlay UI (`ysp-desktop-ui`) does NOT recompile `mpv` IPC (`ysp-desktop-mpv`) or WebView2 bindings.
- `cargo test -p ysp-core` and `cargo test -p ysp-desktop-mpv` run headless in ~1s.
- Desktop `default-members` skips building the Android JNI `cdylib` (`ysp-android-jni`).

---

## Frontend & Client Overview

- **Android Phone / TV** (`android/`): `PhoneMainActivity` (`LAUNCHER` + `TextureView`) and `TvMainActivity` (`LEANBACK_LAUNCHER` + `SurfaceView`), with `standard` and `kiosk` flavors.
- **iPhone / iPad** (`ios/`): SwiftUI + hidden WKWebView + AVPlayer + same-day EPG, supporting 10 system languages.
- **Windows Desktop** (`crates/ysp-desktop` + `crates/ysp-desktop-ui`): console-free Release build with hover drawer, window controls, quality switcher, and fullscreen transition page.

---

## Supported Platforms

| Platform | Entry | Backend | Status |
|---|---|---|---|
| **Android Phone** | `PhoneMainActivity` / LAUNCHER | Hidden WebView + libmpv / Official | ✅ Verified on Redmi K30S Ultra |
| **Android TV** | `TvMainActivity` / LEANBACK_LAUNCHER | Hidden WebView + libmpv / Official | 🧪 Built; full TV/D-pad matrix pending |
| **Android Kiosk** | `kiosk` flavor + HOME alias | Same as Android | 🧪 Optional flavor |
| **iPhone / iPad** | SwiftUI + WKWebView | AVPlayer / Official | ✅ Built via CI; partial verification on iPhone Air |
| **Windows x64** | `ysp-desktop` | WebView2 + external mpv | 🧪 50/51 free channels verified; requires local mpv |

---

## Build

Requires **Rust 1.85+** (`edition = "2021"`). Android needs JDK 17 + SDK/NDK `26.1.10909125`; iOS needs macOS + Xcode + XcodeGen.

### 1. Rust Core Tests & Checks

```powershell
$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA 'ysp-live\cargo-target'
cargo test -p ysp-core
powershell -ExecutionPolicy Bypass -File .\scripts\check.ps1
```

### 2. Windows Desktop

```powershell
$env:YSP_MPV = 'C:\path\to\mpv.exe'
$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA 'ysp-live\cargo-target'
powershell -ExecutionPolicy Bypass -File .\scripts\run-desktop.ps1 -Channel CCTV1 -Visible -RunSeconds 30
# Or run directly:
cargo build --release -p ysp-desktop
cargo run -p ysp-desktop -- --channel CCTV1
```

### 3. Android (APK)

```powershell
$env:ANDROID_HOME = 'C:\Android\Sdk'
$env:ANDROID_NDK_HOME = 'C:\Android\Sdk\ndk\26.1.10909125'
$env:JAVA_HOME = 'C:\Program Files\Java\jdk-17'

powershell -ExecutionPolicy Bypass -File .\scripts\fetch-android-natives.ps1 -Abi arm64-v8a
powershell -ExecutionPolicy Bypass -File .\scripts\build-android-rust.ps1 -Abi arm64-v8a

Push-Location android
.\gradlew.bat :app:assembleStandardDebug -PyspAbi=arm64-v8a
Pop-Location
```

### 4. iOS (Xcode / IPA)

```bash
cd ios
brew install xcodegen
xcodegen generate
open YspLive.xcodeproj
```

Windows sideloading via Sideloadly: [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md).

### 5. macOS / Linux (Rust Core)

```bash
cargo test -p ysp-core
```

---

## Prebuilt / Cross-Platform Artifacts

Visit [Latest Release](https://github.com/shuying-code/ysp-live/releases/latest) (or [All Releases](https://github.com/shuying-code/ysp-live/releases)):

| Platform | Arch | Artifact | Notes |
|---|---|---|---|
| Android TV / Phone | arm64-v8a | [ysp-live-android-arm64.apk](https://github.com/shuying-code/ysp-live/releases/latest/download/ysp-live-android-arm64.apk) | Android 6.0+; **debug-signed preview** |
| Android legacy / 32-bit | armeabi-v7a | [ysp-live-android-armv7.apk](https://github.com/shuying-code/ysp-live/releases/latest/download/ysp-live-android-armv7.apk) | Android 6.0+; **debug-signed preview** |
| iPhone / iPad | arm64 | [ysp-live-ios-unsigned.ipa](https://github.com/shuying-code/ysp-live/releases/latest/download/ysp-live-ios-unsigned.ipa) | iOS 17+; **unsigned IPA** (self-sign required) |
| Checksums | — | [SHA256SUMS.txt](https://github.com/shuying-code/ysp-live/releases/latest/download/SHA256SUMS.txt) | Recommended to verify |

- **Unified release workflow**: `.github/workflows/release.yml` (`Release Build`) supports manual dispatch (auto-incrementing `vXX.XX.XX` tags) and tag pushes, building Android `arm64-v8a` / `armeabi-v7a` APKs and unsigned iOS IPA with `SHA256SUMS.txt`.

---

## Usage

- **Android**: sideload the matching APK; tap on phone or use D-pad on TV to browse channels and same-day EPG.
- **iOS**: sign and install `ysp-live-ios-unsigned.ipa` with Sideloadly, AltStore, or Xcode.
- **Windows**: run `ysp-desktop.exe --channel CCTV1` (or `--pid <pid>`, `--list-channels`).

---

## Configuration

Ships with built-in channel seeds (`assets/channels.json`). Environment variables:

| Variable | Scope | Description |
|---|---|---|
| `YSP_MPV` | Windows Desktop | Explicit path to `mpv.exe`; must exist when set |
| `LOCALAPPDATA` / `HOME` | Desktop Logs | Resolves log directory (falls back to temp dir) |
| `CARGO_TARGET_DIR` | Local Build | Optional custom Cargo target directory |
| `ANDROID_HOME` / `ANDROID_NDK_HOME` / `JAVA_HOME` | Android Build | SDK, NDK (`26.1.10909125`), and JDK 17 paths |

---

## Workspace & Data Directory

| Platform | Log / Cache Path | Notes |
|---|---|---|
| Windows Desktop | `%LOCALAPPDATA%\ysp-live\ysp-live.log` | Logs HLS hostname & status only — no full URLs/tokens |
| macOS / Linux | `$HOME/ysp-live/ysp-live.log` | Falls back to temp dir if `HOME` unset |
| Android / iOS | In-memory only | Playback URLs are never persisted |

---

## Bridge Protocol & Interface Overview

`assets/auth_bridge.js` intercepts XHR/fetch `/v1/player/get_live_info` responses and forwards JSON messages:

- **Page → Host**: `bridge_ready`, `live_info` (`playurl`, `defn`, `livepid`, `formats`, `backupurls` up to 4), `playing`, `buffering`, `video_progress` (iOS 2s heartbeat), `playback_error`, `error`.
- **Host → Page**: `window.__yspApplyLiveQuality(fn)`, `window.__yspPlayBackupUrl(url)`, `window.__yspStopBackupPlayer()`.

See [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md).

---

## Project Structure

**5-Crate Parallel Cargo Workspace**:

```text
ysp-live/
├─ crates/
│  ├─ ysp-core/                 Shared core (DDD 4 layers): models, bridge protocol, URL checks, EPG, transition
│  ├─ ysp-desktop-mpv/          Desktop infra: mpv lifecycle, Win32 JobObject, named-pipe IPC & logging
│  ├─ ysp-desktop-ui/           Desktop UI: overlay templates, EPG drawer, click watcher & error dialog
│  ├─ ysp-desktop/              Windows host: hidden WebView2 (tao/wry) auth bridge & orchestration
│  └─ ysp-android-jni/          Android JNI facade (libysp_core_android.so)
├─ android/                     Kotlin Android phone/TV host (standard/kiosk flavors)
├─ ios/                         SwiftUI + WKWebView + AVPlayer native app
├─ assets/                      channels.json (64 seeds) & auth_bridge.js
├─ docs/                        Architecture, modules, autostart, bridge, sizes, tests, compliance, feedback
├─ scripts/                     Build, run, native fetch, display matrix & check scripts
├─ .github/workflows/           Unified release workflow (release.yml)
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
```

---

## Verification

- **Android**: verified on Redmi K30S Ultra (Android 12 / arm64) including 13 simulated display viewports and Tianjin Satellite TV libmpv hardware decoding.
- **iOS**: unsigned IPA built in CI, sideloaded via Sideloadly on iPhone Air; selected channels verified.
- **Windows**: 50/51 free channels verified (46 official WebView2, 4 native mpv); CCTV10 blocked upstream (`code=12`).
- **Known limits**: Android native whitelist currently contains Tianjin Satellite TV only; TV/D-pad/Kiosk/4K/8K/HDR/AVS3 need broader testing; Windows requires local mpv.

---

## FAQ

- **Why not hardcode `cKey` / `token`?** Official auth parameters change frequently; hidden WebView lets official JS handle them properly.
- **Why does CCTV10 fail?** Official API returns `code=12` (upstream copyright restriction).
- **Debug APK won't overwrite?** Uninstall the previous app signed with a different debug key.
- **How to install unsigned IPA?** Use Sideloadly, AltStore, or Xcode — see [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md).
- **Windows can't find mpv?** Add mpv to `PATH` or set `YSP_MPV`.

---

## Security & Compliance

- No DRM decryption, paywall bypass, ad stripping, geo bypass, or signature forging.
- Android APK bundles GPL-3.0-or-later libmpv/FFmpeg native libraries (iOS does not).
- Report security issues privately via [SECURITY.md](SECURITY.md). See [docs/COMPLIANCE.md](docs/COMPLIANCE.md) and [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md).

---

## Feedback (Issues)

Please read **[docs/FEEDBACK.md](docs/FEEDBACK.md)** before filing:
- 🐞 [Bug Report](https://github.com/shuying-code/ysp-live/issues/new?template=bug_report.yml)
- 💡 [Feature Request](https://github.com/shuying-code/ysp-live/issues/new?template=feature_request.yml)
- ❓ [Question](https://github.com/shuying-code/ysp-live/issues/new?template=question.yml)
- 🔐 [Security Advisory](https://github.com/shuying-code/ysp-live/security/advisories/new)

---

## Release Summary

- **5-Crate Parallel Architecture (v0.2.0)**: split into `ysp-core`, `ysp-desktop-mpv`, `ysp-desktop-ui`, `ysp-desktop`, and `ysp-android-jni`.
- **Unified Release Workflow**: consolidated into `.github/workflows/release.yml` (`Release Build`) with auto-incrementing `vXX.XX.XX` tags, Android APKs, unsigned iOS IPA, and `SHA256SUMS.txt`.
- **Line-by-Line Chinese Comments**: added comprehensive Chinese comments across all Rust source files.
- **10-Language READMEs**: synchronized documentation across 10 languages.
- See [CHANGELOG.md](CHANGELOG.md).

---

## Documentation

| File | Description |
|---|---|
| [docs/LANGUAGE_AND_MODULES.md](docs/LANGUAGE_AND_MODULES.md) | Language and module boundaries |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Architecture and execution boundaries |
| [docs/EXECUTION_PLAN.md](docs/EXECUTION_PLAN.md) | Execution plan |
| [docs/ANDROID_AUTOSTART_AND_PRIORITY.md](docs/ANDROID_AUTOSTART_AND_PRIORITY.md) | Android autostart and priority |
| [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md) | Bridge protocol specification |
| [docs/PACKAGING_AND_SIZES.md](docs/PACKAGING_AND_SIZES.md) | Packaging and size comparison |
| [docs/TEST_PLAN.md](docs/TEST_PLAN.md) | Test plan |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Feedback guide |
| [docs/COMPLIANCE.md](docs/COMPLIANCE.md) | Compliance and licensing |
| [docs/FEASIBILITY_AND_SIZES.md](docs/FEASIBILITY_AND_SIZES.md) | Feasibility and platform selection |
| [docs/LIBMPV_ANDROID.md](docs/LIBMPV_ANDROID.md) | Android libmpv implementation |
| [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | Third-party notices |
| [ios/README.md](ios/README.md) | iOS build notes |
| [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Windows Sideloadly guide |
| [CHANGELOG.md](CHANGELOG.md) | Changelog |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Contributing guide |
| [SECURITY.md](SECURITY.md) | Security policy |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Code of conduct |

---

## License

Code: [MIT License](LICENSE). Third-party components and content boundaries: [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) and [docs/COMPLIANCE.md](docs/COMPLIANCE.md).

© 2026 shuying-code

---

<div align="center">
  <p>
    <a href="#readme-top">⬆️ Back to Top</a> ·
    <a href="https://github.com/shuying-code/ysp-live/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/ysp-live/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">More by @shuying-code</a>
  </p>
</div>
