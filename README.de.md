# YSP Live

<p align="center">🌐 <b>语言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

<p align="center">
  <img src="ios/YspLive/Assets.xcassets/AppIcon.appiconset/AppIcon-1024.png" width="112" alt="YSP Live">
</p>

<p align="center">
  <b>Live-TV-Client für Android TV · Android · iPhone / iPad · Windows</b><br>
  Eine versteckte WebView übernimmt die offizielle Authentifizierung, native Player spielen verifizierte Streams ab und der offizielle Web-Player dient als Fallback.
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

> **Compliance-Hinweis**: Dieses Projekt dient ausschließlich der technischen Anpassung zwischen Playern und offiziellen Seiten. Keine DRM-Umgehung, keine Inhalte und keine Weiterverbreitungsrechte.

---

## Warum ysp-live

- **Keine gefälschte Authentifizierung**: Offizielles JS in einer versteckten WebView erstellt `cKey`, `signature`, `token` und `ysign`.
- **Native Wiedergabe + offizielles Fallback**: libmpv / AVPlayer / mpv für geprüfte Sender, offizieller Player für alle anderen.
- **Klare Sprachgrenzen**: Kotlin/Swift (Plattform), Rust 5-Crate Workspace (gemeinsame Logik), rahmenloses JS (Bridge).
- **Minimale Daten**: Vollständige URLs, Tokens und Cookies werden weder geloggt noch gespeichert.

---

## Funktionen

- 64 Kanal-Seeds (51 kostenlose Kanäle nach VIP-Filter), Tages-EPG, D-Pad-Steuerung, Hintergrundwiedergabe, optionale `kiosk`-Variante und 10 UI-Sprachen.
- Android (`TextureView`/`SurfaceView`), iOS (SwiftUI + WKWebView + AVPlayer ohne libmpv), Windows (WebView2 + mpv).

---

## Tech-Stack & Architektur

| Schicht / Sprache | Modul | Aufgabe |
|---|---|---|
| Rust | `crates/ysp-core` | Modelle, URL-Prüfung, Bridge-Protokoll, EPG, Übergänge |
| Rust | `crates/ysp-desktop-mpv` | mpv-Prozess, JobObject, Named-Pipe-IPC & Logs |
| Rust | `crates/ysp-desktop-ui` | Overlay-Vorlagen, EPG-Drawer, Klick-Monitor & Dialoge |
| Rust | `crates/ysp-desktop` | Windows-Host WebView2 (`tao`/`wry`) |
| Rust | `crates/ysp-android-jni` | JNI-Fassade (`libysp_core_android.so`) |
| Kotlin / Swift / JS | `android/`, `ios/`, `assets/auth_bridge.js` | Plattform-Hosts & Bridge |

### Warum in Crates aufteilen — Multi-Crate-Parallelität im Cargo Workspace

Die Parallelitäts- und Inkremental-Cache-Einheit von Cargo ist das **Crate** (nicht einzelne `.rs`-Dateien). In einem einzelnen Crate laufen Frontend-Prüfungen Single-Threaded, und jede Änderung baut das gesamte Crate neu. In einem breiten, flachen DAG-**Cargo Workspace** kompilieren nachgelagerte Crates parallel, sobald vorgelagerte `.rmeta`-Metadaten vorliegen (ohne auf LLVM-Codegen zu warten). Zusammen mit `default-members`, `[target.'cfg(...)'.dependencies]` und gestuften Profilen (`[profile.dev]` mit `debug = "line-tables-only"` und `opt-level = 1` für Abhängigkeiten, `[profile.release-fast]` sowie `[profile.release]` mit `lto = "thin"` / thin LTO) erzielt dies den höchsten Build-ROI.

Im früheren 3-Crate-Layout lagen ~81 % des Rust-Codes in `ysp-desktop` (ein 62 KB großes `webview_bridge.rs` koppelte `mpv`-IPC, Win32-Overlay-UI und `wry`/`tao`-WebView2), und fehlendes `default-members` ließ Desktop-Builds unnötig die Android-`cdylib` `ysp-android-jni` kompilieren. Die aktuelle 5-Crate-Aufteilung (`default-members = ["crates/ysp-core", "crates/ysp-desktop"]`):

```mermaid
flowchart BT
    subgraph L0["L0: Plattformübergreifender Kern (null UI/WebView/JNI, ~1s .rmeta)"]
        CORE["ysp-core<br/>channels.json / EPG / bridge / transition.rs"]
    end

    subgraph L1["L1: Orthogonale parallele Desktop-Doppelspur"]
        MPV["ysp-desktop-mpv<br/>mpv / JobObject / pipe IPC (null wry/tao)"]
        UI["ysp-desktop-ui<br/>Drawer / Guide / Steuerung / Click-Through (null mpv)"]
    end

    subgraph L2["L2: Zielartefakte (default-members überspringt Android JNI)"]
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

| Schicht / Crate | Isolierte schwere Abhängigkeiten / Entkopplungsgrenze | Direkter Vorteil |
|---|---|---|
| `crates/ysp-core` | Kanal-Seed, EPG-Parsing, Bridge-Protokoll, URL-Prüfung und Zustandsmaschine `transition.rs`; null UI / WebView / JNI | Erzeugt `.rmeta` in ~1 s und versorgt Desktop & Android |
| `crates/ysp-desktop-mpv` | Isoliert `mpv`-Lebenszyklus, Win32 JobObject, Named-Pipe-JSON-IPC und bereinigte Logs; null `wry` / `tao` / `ureq` | Kompiliert parallel zu `ysp-desktop-ui` |
| `crates/ysp-desktop-ui` | Isoliert Overlay-Steuerung, Kanal-Drawer, EPG-Guide, Click-Through und Fehlerdialoge; null `mpv`-Abhängigkeiten | Kompiliert parallel zu `ysp-desktop-mpv` |
| `crates/ysp-desktop` (bin: `ysp-desktop`) | Schlanker versteckter WebView2-Host (`tao` / `wry`), der `ysp-desktop-mpv` & `ysp-desktop-ui` koordiniert | Kleinerer WebView2-Host und schnelleres Relinking |
| `crates/ysp-android-jni` (cdylib: `ysp_core_android` → `libysp_core_android.so`) | Eigenständige Android-`NativeCore`-JNI-Fassade (`cdylib`) | Wird bei Desktop-Builds via `default-members` übersprungen; `build-android-rust.ps1`, `build-desktop.ps1`, `check.ps1` und Gradle bleiben unverändert kompatibel |

**Inkrementelle & plattformübergreifende Vorteile**:
- Änderungen an der Overlay-UI (`ysp-desktop-ui`) rekompilieren weder `mpv`-IPC noch WebView2-Bindings.
- `cargo test -p ysp-core` / `cargo test -p ysp-desktop-mpv` laufen headless in ~1 s.
- Desktop-`default-members` überspringt die Android-JNI-`cdylib` (`ysp-android-jni`).

---

## Unterstützte Plattformen

| Plattform | Einstieg | Backend | Status |
|---|---|---|---|
| Android Mobil | `PhoneMainActivity` | WebView + libmpv / Offiziell | ✅ Redmi K30S Ultra |
| Android TV | `TvMainActivity` | WebView + libmpv / Offiziell | 🧪 TV-Matrix offen |
| Android Kiosk | `kiosk` | Wie Android | 🧪 Optional |
| iPhone / iPad | SwiftUI + WKWebView | AVPlayer / Offiziell | ✅ CI-Build / iPhone Air teilweise |
| Windows x64 | `ysp-desktop` | WebView2 + mpv | 🧪 50/51 kostenlose Kanäle |

---

## Build & Artefakte

Erfordert **Rust 1.85+** (`edition = "2021"`).

```powershell
cargo test -p ysp-core
cargo build --release -p ysp-desktop
```

- **Releases**: <https://github.com/shuying-code/ysp-live/releases/latest> (`ysp-live-android-arm64.apk`, `ysp-live-android-armv7.apk`, `ysp-live-ios-unsigned.ipa`, `SHA256SUMS.txt`).
- **Einheitlicher Workflow**: `.github/workflows/release.yml` (`Release Build`).

---

## Nutzung, Konfiguration & Daten

- Umgebungsvariablen: `YSP_MPV`, `LOCALAPPDATA`/`HOME`, `CARGO_TARGET_DIR`, `ANDROID_HOME`/`ANDROID_NDK_HOME`/`JAVA_HOME`.
- Windows-Log: `%LOCALAPPDATA%\ysp-live\ysp-live.log` (nur Host & Status). Android/iOS: nur im RAM.

---

## Bridge-Protokoll

`assets/auth_bridge.js` fängt `/v1/player/get_live_info` ab und sendet `bridge_ready`, `live_info`, `playing`, `buffering`, `video_progress`, `playback_error`, `error`. Siehe [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md).

---

## Projektstruktur

```text
ysp-live/
├─ crates/ (ysp-core / ysp-desktop-mpv / ysp-desktop-ui / ysp-desktop / ysp-android-jni)
├─ android/   ios/   assets/   docs/   scripts/
├─ .github/workflows/release.yml
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
```

---

## Verifizierung, FAQ & Feedback

- Windows: 50/51 kostenlose Kanäle erfolgreich (CCTV10 liefert `code=12` wegen Urheberrechtsbeschränkung).
- iOS-Sideload: [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md).
- Issues: [docs/FEEDBACK.md](docs/FEEDBACK.md) · Sicherheit: [SECURITY.md](SECURITY.md).

---

## Update-Zusammenfassung

- **Parallele 5-Crate-Architektur (v0.2.0)**, einheitlicher `.github/workflows/release.yml`, chinesische Zeilenkommentare im Rust-Code und READMEs in 10 Sprachen. Siehe [CHANGELOG.md](CHANGELOG.md).

---

## Dokumentation

| Datei | Beschreibung |
|---|---|
| [docs/LANGUAGE_AND_MODULES.md](docs/LANGUAGE_AND_MODULES.md) | Sprachen & Module |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Architektur |
| [docs/EXECUTION_PLAN.md](docs/EXECUTION_PLAN.md) | Ausführungsplan |
| [docs/ANDROID_AUTOSTART_AND_PRIORITY.md](docs/ANDROID_AUTOSTART_AND_PRIORITY.md) | Android-Autostart |
| [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md) | Bridge-Protokoll |
| [docs/PACKAGING_AND_SIZES.md](docs/PACKAGING_AND_SIZES.md) | Paketgrößen |
| [docs/TEST_PLAN.md](docs/TEST_PLAN.md) | Testplan |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Feedback-Leitfaden |
| [docs/COMPLIANCE.md](docs/COMPLIANCE.md) | Compliance |
| [docs/FEASIBILITY_AND_SIZES.md](docs/FEASIBILITY_AND_SIZES.md) | Machbarkeit |
| [docs/LIBMPV_ANDROID.md](docs/LIBMPV_ANDROID.md) | Android libmpv |
| [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | Drittanbieter-Lizenzen |
| [ios/README.md](ios/README.md) | iOS-Build |
| [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Sideloadly unter Windows |
| [CHANGELOG.md](CHANGELOG.md) | Änderungsprotokoll |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Mitwirken |
| [SECURITY.md](SECURITY.md) | Sicherheit |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Verhaltenskodex |

---

## Lizenz

Code: [MIT License](LICENSE). Siehe [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) und [docs/COMPLIANCE.md](docs/COMPLIANCE.md).

© 2026 shuying-code
