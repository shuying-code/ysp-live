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

  <p><b>Android TV · Android Phone · iPhone / iPad · Windows · macOS · Linux Live TV Client</b><br />
  Hidden WebView handles official authentication; native players render verified streams with seamless fallback to the official web player.</p>

  <p>🌐 <b>Language</b>: <a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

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
    <a href="#highlights"><b>Highlights</b></a> ·
    <a href="#architecture"><b>Architecture</b></a> ·
    <a href="#platforms"><b>Platforms & Downloads</b></a> ·
    <a href="#quick-start"><b>Quick Start</b></a> ·
    <a href="#features"><b>Features</b></a> ·
    <a href="#verification"><b>Verification & Limits</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#compliance"><b>Security & Compliance</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/ysp-live/releases/latest">📥 Download Latest</a> ·
    <a href="https://github.com/shuying-code/ysp-live/issues/new?template=bug_report.yml">🐛 Report Issue</a> ·
    <a href="docs/LANGUAGE_AND_MODULES.md">📖 Module Selection</a> ·
    <a href="CHANGELOG.md">📜 Changelog</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Table of Contents</kbd></summary>
  <ul>
  <li><a href="#highlights">Highlights</a></li>
  <li><a href="#architecture">Architecture</a></li>
  <li><a href="#platforms">Platforms & Downloads</a></li>
  <li><a href="#quick-start">Quick Start</a></li>
  <li><a href="#features">Features</a></li>
  <li><a href="#verification">Verification & Limits</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#compliance">Security & Compliance</a></li>
  <li><a href="#contributors-trends">Contributors & Trends</a></li>
  </ul>
</details>

---

> [!NOTE]
> **Verified Project Status (2026-11-22 / 2026-11-28)**  
> - **Android**: On-device playback, channel switching, EPG, CCTV backup pages, and native libmpv have been verified on Redmi K30S Ultra (Android 12 / arm64). Android TV, Kiosk, 4K/8K/HDR/AVS3, and all remaining channels still need broader testing.  
> - **iOS**: GitHub Actions builds an unsigned IPA; partial channel verification has been completed on iPhone Air.  
> - **Windows**: **50/51** free channels verified (4 via native mpv + 46 via official WebView2; CCTV10 returns `code=12` due to upstream copyright restrictions).

> [!IMPORTANT]
> **Compliance Notice**  
> This project only provides a technical adapter between the player and official web pages. **It does not host content sources or bypass DRM, paywalls, memberships, or geo-restrictions**, and holds no redistribution license from CCTV, Yangshipin, or provincial TV networks. Obtain proper authorization and review third-party licenses before public distribution or commercial use.

---

<a id="highlights"></a>

## ✨ Highlights

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🔑 No Forged Official Auth</h3>
      <p>A hidden WebView loads official Yangshipin pages so the official JavaScript handles volatile authentication logic such as <code>cKey</code>, <code>signature</code>, <code>token</code>, and <code>ysign</code>—avoiding reverse engineering and hardcoded parameters.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🎬 Native Playback + Official Fallback</h3>
      <p>Verified channels hand HLS streams to <b>libmpv</b> (Android) / <b>AVPlayer</b> (iOS) / <b>mpv</b> (desktop), while others smoothly fall back to the official in-page player for both performance and compatibility.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>📺 85 Seed / 72 Free Channels</h3>
      <p>Built-in seed list covers 40 CCTV, 24 satellite TV, 18 Guangdong Litchi TV, and 3 Phoenix Show channels. After filtering VIP entries, 72 free channels are shown with same-day EPG (protobuf parsing) and CCTV backup routes.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🌍 Multi-Platform Native + 10-Language UI</h3>
      <p>Dual Android phone/TV form factors (D-pad remote drawer, optional Kiosk), native SwiftUI on iOS, and a frameless desktop client (Windows / macOS / Linux) with UI automatically following 10 system languages.</p>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>

## 🏗️ Architecture

**Deliberate polyglot architecture**: platform APIs live in Kotlin / Swift, shared rules and validation live in Rust (a 5-crate workspace), and in-page interception uses zero-framework JavaScript.

```mermaid
flowchart TB
    JS["Official Page JS (assets/auth_bridge.js)"] -->|"JSON bridge messages (HLS / quality / status)"| CORE["crates/ysp-core (Shared core · validation / EPG / state machine)"]
    CORE --> JNI["crates/ysp-android-jni (libysp_core_android.so)"]
    CORE --> MPV["crates/ysp-desktop-mpv (mpv / JobObject / Named Pipe IPC)"]
    CORE --> UI["crates/ysp-desktop-ui (Overlay controls / EPG drawer)"]
    JNI --> AND["Kotlin: Android Phone / TV (WebView + libmpv)"]
    MPV --> DESK["crates/ysp-desktop (WebView2 / desktop host)"]
    UI --> DESK
    JS -.->|"Same protocol"| IOS["SwiftUI: iOS (WKWebView + AVPlayer)"]
```

**Authentication & Playback Data Flow**

```mermaid
flowchart LR
    Pick["User selects channel"] --> Pause["Host saves pid and pauses old player"]
    Pause --> WV["Hidden WebView loads official page"]
    WV --> XHR["Intercept /v1/player/get_live_info"]
    XHR --> Check["Rust / Kotlin / Swift validate HTTPS / host / .m3u8"]
    Check -->|"Verified native channel"| Native["libmpv / AVPlayer / mpv native playback"]
    Check -->|"Other or known stream quirks"| Fallback["Official WebView player fallback"]
```

**Key Safety Constraints**: never hardcode `cKey`/`token`/`ysign`; never pass `blob:` URLs to native players; keep only a single audio track once native playback stabilizes; restrict navigation allowlist to `yangshipin.cn`, `cctv.com`, `cctv.cn`, `cntv.cn` and their subdomains; never write full stream URLs, tokens, or cookies to logs, notifications, or persistent storage.

<details>
<summary><b>🧩 Expand to view language/module breakdown, 5-crate parallel build graph, and directory layout</b></summary>

| Language / Layer | Primary Module | Responsibility |
|---|---|---|
| **Rust (shared core)** | `crates/ysp-core` | Channel model, PID/date validation, HLS URL checks, bridge message parsing, lease, EPG URL, channel-switch transition state |
| **Rust (desktop mpv)** | `crates/ysp-desktop-mpv` | mpv process lifecycle, Win32 JobObject, named pipe IPC, and redacted logging |
| **Rust (desktop UI)** | `crates/ysp-desktop-ui` | Overlay control templates, EPG drawer, click monitoring, and error dialogs |
| **Rust (desktop host)** | `crates/ysp-desktop` | Hidden WebView2 (`tao 0.37.3` + `wry 0.57.3`), init scripts, IPC, and fullscreen playback |
| **Rust (Android JNI)** | `crates/ysp-android-jni` | Exports `libysp_core_android.so` (`jni 0.21`) for Kotlin calls |
| **Kotlin (Android)** | `android/app/src/main/java` | Phone/TV dual entrypoints, WebView auth, libmpv service, D-pad, EPG, foreground service, autostart, Kiosk |
| **Swift (iOS)** | `ios/YspLive` | SwiftUI, hidden WKWebView, AVPlayer, EPG, foreground/background recovery (no libmpv bundled) |
| **JavaScript (bridge)** | `assets/auth_bridge.js` | XHR/fetch interception, HLS forwarding, pausing official media, switch/backup helpers (zero-framework) |

```mermaid
flowchart BT
    subgraph L0["L0: Cross-platform core (zero UI/WebView/JNI, ~1s .rmeta)"]
        CORE["ysp-core (channels.json / EPG / bridge / transition.rs)"]
    end

    subgraph L1["L1: Orthogonal parallel desktop layers"]
        MPV["ysp-desktop-mpv (zero wry/tao)"]
        UI["ysp-desktop-ui (zero mpv)"]
    end

    subgraph L2["L2: Per-target artifacts (default-members skips Android JNI)"]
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

#### Directory Structure

```text
ysp-live/
├─ crates/
│  ├─ ysp-core/                 Shared core (4-layer DDD): channel model, bridge protocol, URL validation, EPG, transition state, unit tests
│  ├─ ysp-desktop-mpv/          Desktop infrastructure: mpv process management, Win32 JobObject, named pipe IPC, redacted logs
│  ├─ ysp-desktop-ui/           Desktop interface: overlay control templates, EPG drawer, click monitoring, error dialogs
│  ├─ ysp-desktop/              Windows desktop host: hidden WebView2 (tao/wry) auth bridge and playback orchestration
│  └─ ysp-android-jni/          Android JNI facade (libysp_core_android.so)
├─ android/                     Kotlin Android phone/TV host, standard/kiosk dual variants
├─ ios/                         SwiftUI + WKWebView + AVPlayer native entry (with XcodeGen config & sideload guide)
├─ assets/                      channels.json and auth_bridge.js
├─ docs/                        Architecture, language boundaries, autostart, bridge protocol, sizes, tests, compliance, feedback
├─ scripts/                     Build, run, native library fetch, display matrix tests, and static checks
├─ .github/workflows/           Unified release workflow (release.yml)
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
```

> `.so` binaries in `android/app/src/main/jniLibs` are ignored by `.gitignore` by default; after cloning, run `scripts/fetch-android-natives.ps1`.

</details>

---

<a id="platforms"></a>

## 💻 Supported Platforms & Artifacts

Download from the [latest Release](https://github.com/shuying-code/ysp-live/releases/latest) (includes `SHA256SUMS.txt`):

| Platform | Arch / Entry | Prebuilt Artifacts | Status |
|---|---|---|---|
| **Android Phone / TV** | `arm64-v8a` / `armeabi-v7a` / `x86_64` | `ysp-live-android-{arm64,armv7,x86_64}.apk` (debug-signed) | ✅ Phone verified on device; TV matrix pending |
| **Android Kiosk** | `arm64-v8a` (with HOME alias) | `ysp-live-android-kiosk-arm64.apk` | 🧪 Optional variant |
| **iPhone / iPad** | `arm64` (SwiftUI + AVPlayer) | `ysp-live-ios-unsigned.ipa` (unsigned, self-sign & sideload) | ✅ Builds cleanly; partial verification on iPhone Air |
| **Windows** | x64 (`ysp-desktop`) | `ysp-live-windows-x64-setup.exe` / `.zip` / `.exe` | ✅ 50/51 free channels verified |
| **macOS** | Universal (`arm64` + `x86_64`) | `ysp-live-macos-universal.dmg` / `.tar.gz` (ad-hoc) | 🧪 Automated CI build |
| **Linux** | x64 (WebKit2GTK 4.1) | `ysp-live-linux-x64.AppImage` / `.deb` / `.tar.gz` | 🧪 Automated CI build |

> Desktop `mpv` is optional: if `mpv` is not detected (and `YSP_MPV` is unset), the client automatically falls back to the embedded official WebView player. Android debug-signed APKs with different certificates cannot be installed directly over one another; free Apple ID iOS signatures typically expire after 7 days (see [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md)).

---

<a id="quick-start"></a>

## 🚀 Quick Start

- **Android**: Download and sideload the APK for your architecture. On phones, tap to open the channel drawer; on TVs, use D-pad directions to open the list, Up/Down to switch channels, Right for today's EPG, and Left to go back.
- **Desktop**: Launch the installer or executable (supports `--channel CCTV1`, `--pid <pid>`, `--list-channels`). Move the mouse to reveal the left drawer, window controls, and quality menu; press <kbd>Esc</kbd> to collapse or <kbd>Ctrl</kbd>+<kbd>Q</kbd> / <kbd>Cmd</kbd>+<kbd>Q</kbd> to quit.
- **iOS**: Follow [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) or sign and install with Xcode.

<details>
<summary><b>🛠️ Expand for source build commands (Rust / Windows / Android / iOS / macOS / Linux)</b></summary>

Requires **Rust 1.85+** (`edition = "2021"`). Android requires JDK 17 + SDK/NDK `26.1.10909125`; iOS requires macOS + Xcode + XcodeGen.

```powershell
# 1. Rust core tests & static checks
$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA 'ysp-live\cargo-target'
cargo test -p ysp-core
powershell -ExecutionPolicy Bypass -File .\scripts\check.ps1

# 2. Windows desktop (optional YSP_MPV override)
$env:YSP_MPV = 'C:\path\to\mpv.exe'
powershell -ExecutionPolicy Bypass -File .\scripts\run-desktop.ps1 -Channel CCTV1 -Visible -RunSeconds 30
cargo build --release -p ysp-desktop
cargo run -p ysp-desktop -- --channel CCTV1

# 3. Android (standard / kiosk)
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
# 4. iOS (XcodeGen)
cd ios && brew install xcodegen && xcodegen generate && open YspLive.xcodeproj

# 5. macOS / Linux desktop (install GTK3 and WebKit2GTK 4.1 dev packages first on Ubuntu/Debian)
cargo test --workspace --exclude ysp-android-jni
cargo build --release -p ysp-desktop
```

</details>

---

<a id="features"></a>

## 📖 Features

<details>
<summary><b>Expand to view full feature list, environment variables, log paths, and bridge protocol</b></summary>

#### Core Features

- **Multi-source live catalog**: 85 built-in channel seeds (40 CCTV, 24 satellite TV, 18 Guangdong Litchi TV, 3 Phoenix Show); displays 72 free channels after filtering VIP/paid tiers.
- **Dual Android form factors**: Phone `LAUNCHER` + `TextureView`, TV `LEANBACK_LAUNCHER` + `SurfaceView`; D-pad opens channel list, Up/Down switches channels, Right opens EPG, Left goes back, auto-hides after 5 seconds.
- **Same-day EPG & CCTV backup routes**: Native protobuf parsing and caching for daily schedules; major CCTV feeds can switch to CCTV web live pages as backup if the primary stream fails or stalls for 10 seconds.
- **Background & persistent playback**: Android `mediaPlayback` foreground service + media notification; iOS background audio mode; optional `kiosk` variant adds a HOME activity-alias.
- **Multilingual UI**: Android and iOS follow system locale across 10 languages (per-app language supported on Android 13+).
- **Windows UX & policy**: Mouse movement reveals left channel/EPG panel, top-right minimize/fullscreen/exit buttons, and bottom-right quality selector; fullscreen transition overlay while switching channels; controls track window drags in real time; 4 native mpv + 46 official WebView2 channels.

#### Common Environment Variables & Log Paths

| Variable | Scope | Description |
|---|---|---|
| `YSP_MPV` | Windows desktop | Absolute path to `mpv.exe` (disables fallback search when set) |
| `LOCALAPPDATA` / `HOME` | Desktop logs | Windows: `%LOCALAPPDATA%\ysp-live\ysp-live.log`; macOS/Linux: `$HOME/ysp-live/ysp-live.log` |
| `CARGO_TARGET_DIR` | Local builds | Recommended path: `%LOCALAPPDATA%\ysp-live\cargo-target` |
| `ANDROID_HOME` / `ANDROID_NDK_HOME` / `JAVA_HOME` | Android builds | Paths to Android SDK, NDK (`26.1.10909125`), and JDK 17 |

On Android / iOS, playback URLs exist only in process memory and are never written to SharedPreferences, notifications, or crash reports.

#### Bridge Protocol (`assets/auth_bridge.js`)

| Direction | Message / Function | Description |
|---|---|---|
| Page → Host | `bridge_ready` | Injected script is ready |
| Page → Host | `live_info` | Captured `playurl` (HTTPS `.m3u8`), `defn`, `livepid`, `formats`, `backupurls` |
| Page → Host | `playing` / `buffering` / `video_progress` | Video dimensions, buffering state, and 2-second iOS heartbeat |
| Page → Host | `playback_error` / `error` | Playback failure or page error notice (excludes auth headers and full URLs) |
| Host → Page | `window.__yspApplyLiveQuality(fn)` | Requests a stream quality change |
| Host → Page | `window.__yspPlayBackupUrl(url)` / `window.__yspStopBackupPlayer()` | Starts or stops official `backurl_list` backup CDN playback |

See [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md) for the full specification.

</details>

---

<a id="verification"></a>

## 🧪 Verification & Limitations

<details>
<summary><b>Expand to view verified scope, current limitations, and build size reference</b></summary>

- **Android**: Verified on Redmi K30S Ultra (`M2007J3SC`, Android 12, arm64) for official playback on CCTV1/CCTV5, Beijing TV, and Jiangsu TV, CCTV1 backup page, and Tianjin TV native libmpv MediaCodec hardware decoding; display matrix validated across 13 simulated viewports.
- **iOS**: Unsigned IPA built via GitHub Actions and sideloaded with Sideloadly onto iPhone Air for 120-second playback re-tests on selected channels.
- **Windows**: 50 of 51 free channels play cleanly (46 official WebView2 + 4 native mpv); CCTV10 returns `code=12` due to upstream copyright restriction.
- **Current limitations**: Android native allowlist currently covers Tianjin TV only; certain upstream TS/H.264 streams show green/purple macroblocking under desktop software decoding and fall back to the official player; Android TV / D-pad / Kiosk / 4K/8K/HDR/AVS3 / `MediaSession` require wider testing; iOS CCTV web backup pages are disabled by default.

| Artifact (2026-11-19 arm64) | Bytes | Approx. |
|---|---:|---:|
| `standard` arm64 debug / release unsigned | 32,119,583 / 31,587,300 | 32.1 / 31.6 MB |
| `kiosk` arm64 debug | 32,120,410 | 32.1 MB |
| `standard` arm64 AAB | 15,203,349 | 15.2 MB |
| `standard` universal debug (arm64 + x86_64) | 68,120,196 | 68.1 MB |
| Rust JNI `libysp_core_android.so` arm64 | 574,208 | 0.57 MB |

</details>

---

<a id="faq"></a>

## ❓ FAQ

<details>
<summary><b>Why not sniff traffic and hardcode <code>cKey</code> / <code>token</code>?</b></summary>
Official authentication parameters change frequently and carry anti-abuse checks. Letting official JS authenticate inside a hidden WebView is far more resilient and respects the boundary against forging signatures.
</details>

<details>
<summary><b>Why won't CCTV10 play?</b></summary>
The official Yangshipin API returns `code=12` ("Live signal suspended per copyright holder request"). This is an upstream copyright restriction, not a client bug.
</details>

<details>
<summary><b>Why can't an Android debug-signed APK install over an existing build?</b></summary>
Different debug signing certificates are incompatible. Uninstall the previous package before reinstalling; configure your own release keystore for formal distribution.
</details>

<details>
<summary><b>How do I install the unsigned iOS IPA? What if Windows says mpv is missing?</b></summary>
Sign and install the iOS IPA using Sideloadly, AltStore, or Xcode (see [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md)). On Windows, install mpv on `PATH` or set `YSP_MPV`; if omitted, the client automatically falls back to the official WebView player.
</details>

---

<a id="compliance"></a>

## 🔐 Security & Compliance

- Does not implement DRM decryption, paywall bypass, ad stripping, geo-unblocking, or signature forgery; full URLs, tokens, and cookies are never logged or persisted.
- Bundled libmpv/FFmpeg native libraries in Android APKs are GPL-3.0-or-later builds (redistribution must satisfy corresponding license obligations); iOS packages do not include libmpv.
- This project holds no broadcast/redistribution rights. Obtain proper authorization and review mpv/FFmpeg licenses and patents before commercial distribution. See [docs/COMPLIANCE.md](docs/COMPLIANCE.md) and [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md).

<details>
<summary><b>📚 Expand for full documentation index</b></summary>

| File | Contents |
|---|---|
| [docs/LANGUAGE_AND_MODULES.md](docs/LANGUAGE_AND_MODULES.md) | Language and module selection |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Architecture and execution boundaries |
| [docs/EXECUTION_PLAN.md](docs/EXECUTION_PLAN.md) | Execution plan |
| [docs/ANDROID_AUTOSTART_AND_PRIORITY.md](docs/ANDROID_AUTOSTART_AND_PRIORITY.md) | Android autostart and priority handling |
| [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md) | Bridge protocol specification |
| [docs/PACKAGING_AND_SIZES.md](docs/PACKAGING_AND_SIZES.md) | Packaging size comparison |
| [docs/TEST_PLAN.md](docs/TEST_PLAN.md) | Test plan |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Feedback guide |
| [docs/COMPLIANCE.md](docs/COMPLIANCE.md) | Compliance and content authorization |
| [docs/FEASIBILITY_AND_SIZES.md](docs/FEASIBILITY_AND_SIZES.md) | Feasibility, platform selection, and sizing |
| [docs/LIBMPV_ANDROID.md](docs/LIBMPV_ANDROID.md) | Android libmpv implementation and size |
| [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | Third-party licenses and distribution boundaries |
| [ios/README.md](ios/README.md) · [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | iOS build and Windows sideload guide |

</details>

---

<a id="community"></a>

## 🤝 Contributing & Feedback

Before submitting an issue, please read the [Feedback Guide](docs/FEEDBACK.md) and redact full HLS URLs, tokens, cookies, Apple IDs, and device identifiers.

- 🐞 [Bug / Playback Issue](https://github.com/shuying-code/ysp-live/issues/new?template=bug_report.yml) · 💡 [Feature Request](https://github.com/shuying-code/ysp-live/issues/new?template=feature_request.yml) · ❓ [Usage Question](https://github.com/shuying-code/ysp-live/issues/new?template=question.yml) · 🔐 [Report Security Vulnerability](https://github.com/shuying-code/ysp-live/security/advisories/new)
- 📜 [Changelog](CHANGELOG.md) · 🤝 [Contributing](CONTRIBUTING.md) · 🔐 [Security Policy](SECURITY.md) · ⚖️ [Code of Conduct](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 Contributors & Trends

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
  <p>⭐ If <b>YSP Live</b> is helpful to you, consider giving it a Star to support open-source development!</p>
  <p>
    <a href="https://github.com/shuying-code/ysp-live/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/ysp-live/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">More Projects (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Back to top</a>)</p>
