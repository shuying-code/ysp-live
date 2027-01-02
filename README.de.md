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

  <p><b>Live-TV-Client für Android TV · Android · iPhone / iPad · Windows · macOS · Linux</b><br />
  Eine versteckte WebView übernimmt die offizielle Authentifizierung; native Player geben verifizierte Streams wieder, mit nahtlosem Fallback auf den offiziellen Web-Player.</p>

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
    <a href="#architecture"><b>Architektur</b></a> ·
    <a href="#platforms"><b>Plattformen & Downloads</b></a> ·
    <a href="#quick-start"><b>Schnellstart</b></a> ·
    <a href="#features"><b>Funktionen</b></a> ·
    <a href="#verification"><b>Tests & Grenzen</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#compliance"><b>Sicherheit & Compliance</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/ysp-live/releases/latest">📥 Neueste Version</a> ·
    <a href="https://github.com/shuying-code/ysp-live/issues/new?template=bug_report.yml">🐛 Problem melden</a> ·
    <a href="docs/LANGUAGE_AND_MODULES.md">📖 Modulauswahl</a> ·
    <a href="CHANGELOG.md">📜 Changelog</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Inhaltsverzeichnis</kbd></summary>
  <ul>
  <li><a href="#highlights">Highlights</a></li>
  <li><a href="#architecture">Architektur</a></li>
  <li><a href="#platforms">Plattformen & Downloads</a></li>
  <li><a href="#quick-start">Schnellstart</a></li>
  <li><a href="#features">Funktionen</a></li>
  <li><a href="#verification">Tests & Grenzen</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#compliance">Sicherheit & Compliance</a></li>
  <li><a href="#contributors-trends">Mitwirkende & Trends</a></li>
  </ul>
</details>

---

> [!NOTE]
> **Aktueller Teststatus (2026-11-22 / 2026-11-28)**  
> - **Android**: Wiedergabe, Senderwechsel, EPG, CCTV-Ausweichseiten und natives libmpv auf Redmi K30S Ultra (Android 12 / arm64) verifiziert. Android TV, Kiosk, 4K/8K/HDR/AVS3 und alle übrigen Sender benötigen noch weitere Tests.  
> - **iOS**: GitHub Actions baut eine unsignierte IPA; einzelne Sender wurden auf einem iPhone Air verifiziert.  
> - **Windows**: **50/51** kostenlose Sender getestet (4 via natives mpv + 46 via offizielles WebView2; CCTV10 liefert `code=12` wegen Urheberrechtsbeschränkungen beim Anbieter).

> [!IMPORTANT]
> **Compliance-Hinweis**  
> Dieses Projekt stellt lediglich einen technischen Adapter zwischen Player und offiziellen Webseiten bereit. **Es bietet keine Inhaltsquellen und umgeht weder DRM noch Bezahlschranken, Mitgliedschaften oder Ländersperren** und besitzt keine Weiterverbreitungsrechte von CCTV, Yangshipin oder Provinzsendern. Vor öffentlicher oder kommerzieller Nutzung sind entsprechende Genehmigungen und Drittanbieter-Lizenzen zu prüfen.

---

<a id="highlights"></a>

## ✨ Highlights

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🔑 Keine gefälschte Authentifizierung</h3>
      <p>Eine versteckte WebView lädt offizielle Yangshipin-Seiten, sodass das offizielle JavaScript wechselnde Logik wie <code>cKey</code>, <code>signature</code>, <code>token</code> und <code>ysign</code> selbst ausführt – ohne Reverse Engineering oder fest einprogrammierte Parameter.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🎬 Nativer Player + offizieller Fallback</h3>
      <p>Verifizierte Sender übergeben HLS-Streams an <b>libmpv</b> (Android) / <b>AVPlayer</b> (iOS) / <b>mpv</b> (Desktop); alle anderen fallen sanft auf den offiziellen In-Page-Player zurück – für Flüssigkeit und maximale Kompatibilität.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>📺 85 Seed- / 72 kostenlose Sender</h3>
      <p>Integriert 40 CCTV-, 24 Satelliten-, 18 Guangdong-Litchi-TV- und 3 Phoenix-Show-Sender. Nach dem VIP-Filter bleiben 72 kostenlose Sender mit Tages-EPG (Protobuf-Parsing) und CCTV-Ausweichrouten.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🌍 Multiplattform-Nativ + 10-Sprachen-UI</h3>
      <p>Zwei Android-Modi für Smartphone/TV (D-Pad-Schublade, optionales Kiosk), natives SwiftUI für iOS sowie ein rahmenloser Desktop-Client (Windows / macOS / Linux) mit automatischer Unterstützung für 10 Systemsprachen.</p>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>

## 🏗️ Architektur

**Bewusst mehrsprachige Architektur**: Plattform-APIs in Kotlin / Swift, gemeinsame Regeln und Validierung in Rust (5-Crate-Workspace) sowie Page-Interception in frameworkfreiem JavaScript.

```mermaid
flowchart TB
    JS["Offizielles Seiten-JS (assets/auth_bridge.js)"] -->|"JSON-Bridge-Nachrichten (HLS / Qualität / Status)"| CORE["crates/ysp-core (Kern · Validierung / EPG / Zustände)"]
    CORE --> JNI["crates/ysp-android-jni (libysp_core_android.so)"]
    CORE --> MPV["crates/ysp-desktop-mpv (mpv / JobObject / Pipe IPC)"]
    CORE --> UI["crates/ysp-desktop-ui (Overlay-Steuerung / EPG)"]
    JNI --> AND["Kotlin: Android Telefon / TV (WebView + libmpv)"]
    MPV --> DESK["crates/ysp-desktop (WebView2 / Desktop-Host)"]
    UI --> DESK
    JS -.->|"Gleiches Protokoll"| IOS["SwiftUI: iOS (WKWebView + AVPlayer)"]
```

**Authentifizierungs- und Wiedergabefluss**

```mermaid
flowchart LR
    Pick["Senderwahl"] --> Pause["pid speichern & alten Player pausieren"]
    Pause --> WV["Versteckte WebView lädt offizielle Seite"]
    WV --> XHR["/v1/player/get_live_info abfangen"]
    XHR --> Check["Rust / Kotlin / Swift prüfen HTTPS / host / .m3u8"]
    Check -->|"Verifizierter nativer Sender"| Native["Natives libmpv / AVPlayer / mpv"]
    Check -->|"Andere oder Stream-Probleme"| Fallback["Fallback: offizieller WebView-Player"]
```

**Zentrale Sicherheitsgrenzen**: niemals `cKey`/`token`/`ysign` fest eintragen; keine `blob:`-URLs an native Player übergeben; nach Stabilisierung der nativen Wiedergabe nur eine Audiospur behalten; Navigations-Allowlist auf `yangshipin.cn`, `cctv.com`, `cctv.cn`, `cntv.cn` und Subdomains beschränken; vollständige Stream-URLs, Tokens und Cookies niemals in Logs, Benachrichtigungen oder persistenten Speicher schreiben.

<details>
<summary><b>🧩 Modulaufteilung, parallelen 5-Crate-Buildgraphen und Verzeichnisstruktur anzeigen</b></summary>

| Sprache / Schicht | Hauptmodul | Zuständigkeit |
|---|---|---|
| **Rust (gemeinsamer Kern)** | `crates/ysp-core` | Sendermodell, PID-/Datums- & HLS-URL-Prüfung, Bridge-Parsing, Lease, EPG-URL, Umschaltübergänge |
| **Rust (Desktop-mpv)** | `crates/ysp-desktop-mpv` | mpv-Prozesssteuerung, Win32 JobObject, Named-Pipe-IPC und geschwärzte Logs |
| **Rust (Desktop-UI)** | `crates/ysp-desktop-ui` | Overlay-Vorlagen, EPG-Schublade, Klick-Überwachung und Fehlerdialoge |
| **Rust (Desktop-Host)** | `crates/ysp-desktop` | Versteckte WebView2 (`tao 0.37.3` + `wry 0.57.3`), Init-Skripte, IPC und Vollbild |
| **Rust (Android JNI)** | `crates/ysp-android-jni` | Exportiert `libysp_core_android.so` (`jni 0.21`) für Kotlin |
| **Kotlin (Android)** | `android/app/src/main/java` | Telefon/TV-Einstieg, WebView-Auth, libmpv-Dienst, D-Pad, EPG, Foreground Service, Autostart, Kiosk |
| **Swift (iOS)** | `ios/YspLive` | SwiftUI, versteckte WKWebView, AVPlayer, EPG, Hintergrund-Wiederherstellung (ohne libmpv) |
| **JavaScript (Bridge)** | `assets/auth_bridge.js` | XHR/fetch-Interception, HLS-Weiterleitung, Pause offizieller Medien, Umschalt-/Backup-Helfer |

```mermaid
flowchart BT
    subgraph L0["L0: Plattformübergreifender Kern (ohne UI/WebView/JNI, ~1s .rmeta)"]
        CORE["ysp-core (channels.json / EPG / bridge / transition.rs)"]
    end

    subgraph L1["L1: Parallele Desktop-Schichten"]
        MPV["ysp-desktop-mpv (ohne wry/tao)"]
        UI["ysp-desktop-ui (ohne mpv)"]
    end

    subgraph L2["L2: Zielartefakte (default-members überspringt Android JNI)"]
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

#### Verzeichnisstruktur

```text
ysp-live/
├─ crates/
│  ├─ ysp-core/                 Gemeinsamer Kern (4-Schichten-DDD): Sender, Bridge, URL-Prüfung, EPG, Übergänge, Tests
│  ├─ ysp-desktop-mpv/          Desktop-Infrastruktur: mpv-Verwaltung, Win32 JobObject, Pipe-IPC, bereinigte Logs
│  ├─ ysp-desktop-ui/           Desktop-UI: Overlay-Vorlagen, EPG-Schublade, Klick-Überwachung, Fehlerdialoge
│  ├─ ysp-desktop/              Windows-Host: versteckte WebView2 (tao/wry), Auth-Bridge und Orchestrierung
│  └─ ysp-android-jni/          Android-JNI-Fassade (libysp_core_android.so)
├─ android/                     Kotlin-Android-Host (Telefon/TV), standard/kiosk-Varianten
├─ ios/                         Nativer SwiftUI + WKWebView + AVPlayer-Einstieg (XcodeGen & Sideload-Guide)
├─ assets/                      channels.json und auth_bridge.js
├─ docs/                        Architektur, Sprachgrenzen, Autostart, Bridge, Größen, Tests und Compliance
├─ scripts/                     Build, Start, native Libs, Display-Matrix-Tests und statische Prüfungen
├─ .github/workflows/           Einheitlicher Release-Workflow (release.yml)
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
```

> `.so`-Dateien in `android/app/src/main/jniLibs` werden standardmäßig per `.gitignore` ignoriert; nach dem Klonen `scripts/fetch-android-natives.ps1` ausführen.

</details>

---

<a id="platforms"></a>

## 💻 Unterstützte Plattformen & Artefakte

Download über das [neueste Release](https://github.com/shuying-code/ysp-live/releases/latest) (inkl. `SHA256SUMS.txt`):

| Plattform | Architektur / Einstieg | Vorgebaute Artefakte | Aktueller Status |
|---|---|---|---|
| **Android Telefon / TV** | `arm64-v8a` / `armeabi-v7a` / `x86_64` | `ysp-live-android-{arm64,armv7,x86_64}.apk` (Debug-Signatur) | ✅ Auf Smartphone geprüft; TV-Matrix offen |
| **Android Kiosk** | `arm64-v8a` (mit HOME-Alias) | `ysp-live-android-kiosk-arm64.apk` | 🧪 Optionale Variante |
| **iPhone / iPad** | `arm64` (SwiftUI + AVPlayer) | `ysp-live-ios-unsigned.ipa` (unsigniert, Sideload nötig) | ✅ Baut sauber; Teilprüfung auf iPhone Air |
| **Windows** | x64 (`ysp-desktop`) | `ysp-live-windows-x64-setup.exe` / `.zip` / `.exe` | ✅ 50/51 kostenlose Sender verifiziert |
| **macOS** | Universal (`arm64` + `x86_64`) | `ysp-live-macos-universal.dmg` / `.tar.gz` (ad-hoc) | 🧪 Automatisches CI-Packaging |
| **Linux** | x64 (WebKit2GTK 4.1) | `ysp-live-linux-x64.AppImage` / `.deb` / `.tar.gz` | 🧪 Automatisches CI-Packaging |

> Auf dem Desktop ist `mpv` optional: Wird es nicht gefunden (und ist `YSP_MPV` nicht gesetzt), erfolgt automatisch ein Fallback auf den integrierten offiziellen WebView-Player. Android-Debug-APKs mit unterschiedlichen Zertifikaten lassen sich nicht direkt drüberinstallieren; kostenlose Apple-ID-Signaturen unter iOS laufen in der Regel nach 7 Tagen ab (siehe [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md)).

---

<a id="quick-start"></a>

## 🚀 Schnellstart

- **Android**: Passendes APK herunterladen und sideloaden. Auf dem Smartphone per Tipp die Senderliste öffnen; am TV mit dem Steuerkreuz die Liste aufrufen, Hoch/Runter zum Umschalten, Rechts für Tages-EPG und Links zum Zurückkehren.
- **Desktop**: Installer oder ausführbare Datei starten (unterstützt `--channel CCTV1`, `--pid <pid>`, `--list-channels`). Mausbewegung blendet linke Schublade, Fenstersteuerung und Qualitätsmenü ein; <kbd>Esc</kbd> schließt, <kbd>Ctrl</kbd>+<kbd>Q</kbd> / <kbd>Cmd</kbd>+<kbd>Q</kbd> beendet.
- **iOS**: Nach [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) oder per Xcode signieren und installieren.

<details>
<summary><b>🛠️ Build-Befehle aus dem Quellcode anzeigen (Rust / Windows / Android / iOS / macOS / Linux)</b></summary>

Erfordert **Rust 1.85+** (`edition = "2021"`). Android benötigt JDK 17 + SDK/NDK `26.1.10909125`; iOS benötigt macOS + Xcode + XcodeGen.

```powershell
# 1. Rust-Kerntests & statische Prüfungen
$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA 'ysp-live\cargo-target'
cargo test -p ysp-core
powershell -ExecutionPolicy Bypass -File .\scripts\check.ps1

# 2. Windows-Desktop (optional YSP_MPV setzen)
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

# 5. macOS / Linux Desktop (unter Ubuntu/Debian vorab GTK3- und WebKit2GTK-4.1-Dev-Pakete installieren)
cargo test --workspace --exclude ysp-android-jni
cargo build --release -p ysp-desktop
```

</details>

---

<a id="features"></a>

## 📖 Funktionen

<details>
<summary><b>Alle Funktionen, Umgebungsvariablen, Log-Pfade und Bridge-Protokoll anzeigen</b></summary>

#### Kernfunktionen

- **Multi-Source-Senderliste**: 85 integrierte Seeds (40 CCTV, 24 Satellit, 18 Guangdong Litchi TV, 3 Phoenix Show); nach VIP-Filterung stehen 72 kostenlose Sender bereit.
- **Zwei Android-Formfaktoren**: Smartphone `LAUNCHER` + `TextureView`, TV `LEANBACK_LAUNCHER` + `SurfaceView`; D-Pad-Steuerung mit automatischem Ausblenden nach 5 Sekunden.
- **Tages-EPG & CCTV-Ausweichrouten**: Natives Protobuf-Parsing und Caching; bei großen CCTV-Sendern kann nach 10 s ohne Wiedergabe auf die CCTV-Webseite umgeschaltet werden.
- **Hintergrundwiedergabe**: Android `mediaPlayback` Foreground Service + Medienbenachrichtigung; iOS-Hintergrundaudio; optionales `kiosk`-Build mit HOME-`activity-alias`.
- **Mehrsprachige UI**: Android und iOS folgen automatisch 10 Systemsprachen (App-spezifische Sprache ab Android 13).
- **Windows-Bedienung**: Mausbewegung blendet Sender/EPG links, Fensterbuttons oben rechts und Qualität unten rechts ein; Vollbild-Übergang beim Umschalten; Steuerelemente folgen Fensterbewegungen in Echtzeit; 4 native mpv- + 46 offizielle WebView2-Sender.

#### Umgebungsvariablen & Log-Pfade

| Variable | Geltungsbereich | Beschreibung |
|---|---|---|
| `YSP_MPV` | Windows Desktop | Absoluter Pfad zu `mpv.exe` (deaktiviert automatische Suche) |
| `LOCALAPPDATA` / `HOME` | Desktop-Logs | Windows: `%LOCALAPPDATA%\ysp-live\ysp-live.log`; macOS/Linux: `$HOME/ysp-live/ysp-live.log` |
| `CARGO_TARGET_DIR` | Lokale Builds | Empfohlen: `%LOCALAPPDATA%\ysp-live\cargo-target` |
| `ANDROID_HOME` / `ANDROID_NDK_HOME` / `JAVA_HOME` | Android-Builds | Pfade zu Android SDK, NDK (`26.1.10909125`) und JDK 17 |

Unter Android / iOS liegen Wiedergabe-URLs ausschließlich im Prozessspeicher und werden nie in SharedPreferences, Benachrichtigungen oder Absturzberichte geschrieben.

#### Bridge-Protokoll (`assets/auth_bridge.js`)

| Richtung | Nachricht / Funktion | Beschreibung |
|---|---|---|
| Seite → Host | `bridge_ready` | Injiziertes Skript ist bereit |
| Seite → Host | `live_info` | Erfasste `playurl` (HTTPS `.m3u8`), `defn`, `livepid`, `formats`, `backupurls` |
| Seite → Host | `playing` / `buffering` / `video_progress` | Bildgröße, Pufferstatus und 2-Sekunden-Heartbeat unter iOS |
| Seite → Host | `playback_error` / `error` | Wiedergabe- oder Seitenfehler (ohne Auth-Header und vollständige URL) |
| Host → Seite | `window.__yspApplyLiveQuality(fn)` | Qualitätswechsel anfordern |
| Host → Seite | `window.__yspPlayBackupUrl(url)` / `window.__yspStopBackupPlayer()` | Offizielles Backup-CDN `backurl_list` starten/stoppen |

Vollständige Spezifikation: [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md).

</details>

---

<a id="verification"></a>

## 🧪 Tests & Grenzen

<details>
<summary><b>Verifizierten Umfang, aktuelle Einschränkungen und Paketgrößen anzeigen</b></summary>

- **Android**: Auf Redmi K30S Ultra (`M2007J3SC`, Android 12, arm64) für CCTV1/CCTV5, Beijing TV, Jiangsu TV, CCTV1-Ausweichseite und libmpv-MediaCodec-Hardware-Decoding bei Tianjin TV geprüft; Display-Matrix über 13 simulierte Viewports validiert.
- **iOS**: Unsignierte IPA über Actions erstellt und via Sideloadly auf iPhone Air 120 s pro ausgewähltem Sender nachgetestet.
- **Windows**: 50 von 51 kostenlosen Sendern spielbar (46 WebView2 + 4 natives mpv); CCTV10 liefert `code=12`.
- **Aktuelle Grenzen**: Die native Android-Allowlist umfasst derzeit nur Tianjin TV; einige TS/H.264-Streams zeigen beim Software-Decoding am Desktop Artefakte und fallen auf den offiziellen Player zurück; Android TV / D-Pad / Kiosk / 4K/8K/HDR/AVS3 / `MediaSession` benötigen weitere Tests; die CCTV-Web-Ausweichseite unter iOS ist standardmäßig deaktiviert.

| Artefakt (2026-11-19 arm64) | Bytes | Ca. |
|---|---:|---:|
| `standard` arm64 debug / release unsigned | 32,119,583 / 31,587,300 | 32,1 / 31,6 MB |
| `kiosk` arm64 debug | 32,120,410 | 32,1 MB |
| `standard` arm64 AAB | 15,203,349 | 15,2 MB |
| `standard` universal debug (arm64 + x86_64) | 68,120,196 | 68,1 MB |
| Rust JNI `libysp_core_android.so` arm64 | 574,208 | 0,57 MB |

</details>

---

<a id="faq"></a>

## ❓ Häufige Fragen

<details>
<summary><b>Warum nicht Pakete mitschneiden und <code>cKey</code> / <code>token</code> fest eintragen?</b></summary>
Offizielle Authentifizierungsparameter ändern sich häufig und unterliegen Schutzprüfungen. Das offizielle JS in einer versteckten WebView arbeiten zu lassen, ist robuster und respektiert die Grenze gegen gefälschte Signaturen.
</details>

<details>
<summary><b>Warum spielt CCTV10 nicht ab?</b></summary>
Die offizielle API liefert `code=12` („Livestream auf Wunsch des Rechteinhabers pausiert“). Das ist eine Einschränkung auf Anbieterseite und kein Client-Fehler.
</details>

<details>
<summary><b>Warum lässt sich ein Android-Debug-APK nicht über eine bestehende Installation legen?</b></summary>
Unterschiedliche Debug-Zertifikate sind nicht kompatibel. Vorherige Installation entfernen; für offizielle Verteilung eine eigene Release-Signatur konfigurieren.
</details>

<details>
<summary><b>Wie installiere ich die unsignierte iOS-IPA? Was tun, wenn Windows mpv nicht findet?</b></summary>
iOS-IPA mit Sideloadly, AltStore oder Xcode signieren und installieren (siehe [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md)). Unter Windows mpv zum `PATH` hinzufügen oder `YSP_MPV` setzen; ohne mpv greift automatisch der offizielle WebView-Player.
</details>

---

<a id="compliance"></a>

## 🔐 Sicherheit & Compliance

- Keine DRM-Entschlüsselung, Bezahlumgehung, Werbeblockierung, Geo-Umgehung oder Signaturfälschung; vollständige URLs, Tokens und Cookies werden weder geloggt noch gespeichert.
- Die in Android-APKs gebündelten libmpv/FFmpeg-Bibliotheken stehen unter GPL-3.0-or-later (bei Weiterverbreitung müssen die entsprechenden Lizenzpflichten erfüllt werden); iOS-Pakete enthalten kein libmpv.
- Dieses Projekt besitzt keine Senderechte. Vor kommerzieller Veröffentlichung Genehmigungen einholen und mpv/FFmpeg-Lizenzen sowie Patente prüfen. Siehe [docs/COMPLIANCE.md](docs/COMPLIANCE.md) und [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md).

<details>
<summary><b>📚 Vollständigen Dokumentationsindex anzeigen</b></summary>

| Datei | Inhalt |
|---|---|
| [docs/LANGUAGE_AND_MODULES.md](docs/LANGUAGE_AND_MODULES.md) | Sprach- und Modulauswahl |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Architektur und Ausführungsgrenzen |
| [docs/EXECUTION_PLAN.md](docs/EXECUTION_PLAN.md) | Ausführungsplan |
| [docs/ANDROID_AUTOSTART_AND_PRIORITY.md](docs/ANDROID_AUTOSTART_AND_PRIORITY.md) | Android-Autostart & Priorität |
| [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md) | Bridge-Protokollspezifikation |
| [docs/PACKAGING_AND_SIZES.md](docs/PACKAGING_AND_SIZES.md) | Vergleich der Paketgrößen |
| [docs/TEST_PLAN.md](docs/TEST_PLAN.md) | Testplan |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Feedback-Leitfaden |
| [docs/COMPLIANCE.md](docs/COMPLIANCE.md) | Compliance & Inhaltsrechte |
| [docs/FEASIBILITY_AND_SIZES.md](docs/FEASIBILITY_AND_SIZES.md) | Machbarkeit, Plattformwahl & Größen |
| [docs/LIBMPV_ANDROID.md](docs/LIBMPV_ANDROID.md) | Android-libmpv-Umsetzung & Größe |
| [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | Drittanbieter-Lizenzen & Verbreitungsgrenzen |
| [ios/README.md](ios/README.md) · [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | iOS-Build & Windows-Sideload-Anleitung |

</details>

---

<a id="community"></a>

## 🤝 Mitwirken & Feedback

Bitte lies vor dem Einsenden den [Feedback-Leitfaden](docs/FEEDBACK.md) und entferne vollständige HLS-URLs, Tokens, Cookies, Apple-IDs und Gerätekennungen.

- 🐞 [Bug / Wiedergabeproblem](https://github.com/shuying-code/ysp-live/issues/new?template=bug_report.yml) · 💡 [Funktionswunsch](https://github.com/shuying-code/ysp-live/issues/new?template=feature_request.yml) · ❓ [Frage](https://github.com/shuying-code/ysp-live/issues/new?template=question.yml) · 🔐 [Sicherheitslücke melden](https://github.com/shuying-code/ysp-live/security/advisories/new)
- 📜 [Changelog](CHANGELOG.md) · 🤝 [Beitragen](CONTRIBUTING.md) · 🔐 [Sicherheitsrichtlinie](SECURITY.md) · ⚖️ [Verhaltenskodex](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 Mitwirkende & Trends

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
  <p>⭐ Wenn dir <b>YSP Live</b> weiterhilft, gib dem Projekt gerne einen Stern zur Unterstützung!</p>
  <p>
    <a href="https://github.com/shuying-code/ysp-live/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/ysp-live/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">Weitere Projekte (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Nach oben</a>)</p>
