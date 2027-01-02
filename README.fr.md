# YSP Live

<p align="center">🌐 <b>语言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

<p align="center">
  <img src="ios/YspLive/Assets.xcassets/AppIcon.appiconset/AppIcon-1024.png" width="112" alt="YSP Live">
</p>

<p align="center">
  <b>Client TV en direct pour Android TV · Android · iPhone / iPad · Windows</b><br>
  Une WebView masquée exécute l'authentification officielle, les lecteurs natifs lisent les flux vérifiés et le lecteur officiel sert de repli.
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

> **Avis de conformité** : ce projet fournit uniquement une adaptation technique entre lecteurs et pages officielles, sans contournement DRM ni droits de redistribution de contenu.

---

## Pourquoi choisir ysp-live

- **Aucune falsification d'authentification** : le JS officiel dans la WebView masquée gère `cKey`, `signature`, `token` et `ysign`.
- **Lecture native + repli officiel** : libmpv / AVPlayer / mpv pour les flux vérifiés, lecteur web officiel sinon.
- **Séparation claire des langages** : Kotlin/Swift (plateforme), Rust 5-crate workspace (cœur partagé), JS sans framework (pont).
- **Données sensibles minimales** : les URLs complètes, jetons et cookies ne sont ni journalisés ni persistés.

---

## Fonctionnalités

- 64 chaînes (51 gratuites après filtrage VIP), EPG du jour, navigation D-pad, lecture en arrière-plan, variante `kiosk` et interface en 10 langues.
- Android (`TextureView`/`SurfaceView`), iOS (SwiftUI + WKWebView + AVPlayer sans libmpv), Windows (WebView2 + mpv).

---

## Stack technique et architecture

| Couche / Langage | Module | Rôle |
|---|---|---|
| Rust | `crates/ysp-core` | Modèles, validation URL, protocole pont, EPG, transitions |
| Rust | `crates/ysp-desktop-mpv` | Processus mpv, JobObject, IPC pipe nommé et logs |
| Rust | `crates/ysp-desktop-ui` | Modèles d'interface flottante, EPG, clics et dialogues |
| Rust | `crates/ysp-desktop` | Hôte Windows WebView2 (`tao`/`wry`) |
| Rust | `crates/ysp-android-jni` | Façade JNI (`libysp_core_android.so`) |
| Kotlin / Swift / JS | `android/`, `ios/`, `assets/auth_bridge.js` | Hôtes natifs et pont officiel |

### Pourquoi découper en Crates — parallélisme multi-Crate avec Cargo Workspace

L'unité de concurrence et de cache incrémental de Cargo est le **Crate** (et non chaque fichier `.rs`). Dans un Crate unique, les vérifications front-end restent mono-thread et une seule modification recompile tout le Crate. Avec un **Cargo Workspace** en DAG large et plat, les Crates en aval compilent en parallèle dès que les métadonnées `.rmeta` en amont sont émises (sans attendre la génération de code LLVM). Associé à `default-members`, `[target.'cfg(...)'.dependencies]` et des profils étagés (`[profile.dev]` avec `debug = "line-tables-only"` et `opt-level = 1` pour les dépendances, `[profile.release-fast]`, `[profile.release]` avec `lto = "thin"` / thin LTO), c'est l'optimisation au meilleur ROI.

Dans l'ancien découpage en 3 Crates, ~81 % du code Rust résidait dans `ysp-desktop` (un `webview_bridge.rs` de 62 Ko couplant IPC `mpv`, UI flottante Win32 et WebView2 `wry`/`tao`), et l'absence de `default-members` forçait les builds bureau à compiler inutilement le `cdylib` Android `ysp-android-jni`. Le nouveau découpage en 5 Crates (`default-members = ["crates/ysp-core", "crates/ysp-desktop"]`) :

```mermaid
flowchart BT
    subgraph L0["L0: Cœur multiplateforme (zéro UI/WebView/JNI, ~1s .rmeta)"]
        CORE["ysp-core<br/>channels.json / EPG / bridge / transition.rs"]
    end

    subgraph L1["L1: Couche parallèle orthogonale double piste (bureau)"]
        MPV["ysp-desktop-mpv<br/>mpv / JobObject / pipe IPC (zéro wry/tao)"]
        UI["ysp-desktop-ui<br/>tiroir / guide / contrôles / click-through (zéro mpv)"]
    end

    subgraph L2["L2: Artefacts par cible (default-members ignore Android JNI)"]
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

| Couche / Crate | Dépendances lourdes isolées ou frontière de découplage | Gain direct |
|---|---|---|
| `crates/ysp-core` | Liste de chaînes, parsing EPG, protocole pont, validation d'URL et machine à états `transition.rs` ; zéro UI / WebView / JNI | Émet `.rmeta` en ~1 s et alimente bureau et Android |
| `crates/ysp-desktop-mpv` | Isole le cycle de vie `mpv`, Win32 JobObject, IPC JSON sur pipe nommé et logs expurgés ; zéro `wry` / `tao` / `ureq` | Compile en parallèle avec `ysp-desktop-ui` |
| `crates/ysp-desktop-ui` | Isole les contrôles flottants, tiroir de chaînes, guide EPG, click-through et dialogues d'erreur ; zéro dépendance `mpv` | Compile en parallèle avec `ysp-desktop-mpv` |
| `crates/ysp-desktop` (bin: `ysp-desktop`) | Hôte fin WebView2 caché (`tao` / `wry`) coordonnant `ysp-desktop-mpv` et `ysp-desktop-ui` | Allège l'hôte WebView2 et accélère l'édition de liens |
| `crates/ysp-android-jni` (cdylib: `ysp_core_android` → `libysp_core_android.so`) | Façade JNI Android `NativeCore` autonome (`cdylib`) | Ignorée en build bureau via `default-members`, tout en gardant `build-android-rust.ps1`, `build-desktop.ps1`, `check.ps1` et Gradle compatibles sans changement |

**Gains incrémentaux et multiplateformes** :
- Modifier l'UI flottante (`ysp-desktop-ui`) ne recompile PAS l'IPC `mpv` ni les bindings WebView2.
- `cargo test -p ysp-core` / `cargo test -p ysp-desktop-mpv` s'exécutent en mode headless en ~1 s.
- `default-members` côté bureau évite de compiler le `cdylib` Android JNI (`ysp-android-jni`).

---

## Plateformes prises en charge

| Plateforme | Entrée | Backend | État |
|---|---|---|---|
| Android mobile | `PhoneMainActivity` | WebView + libmpv / Officiel | ✅ Redmi K30S Ultra |
| Android TV | `TvMainActivity` | WebView + libmpv / Officiel | 🧪 Matrice TV à compléter |
| Android Kiosk | `kiosk` | Idem Android | 🧪 Optionnel |
| iPhone / iPad | SwiftUI + WKWebView | AVPlayer / Officiel | ✅ Build CI / iPhone Air partiel |
| Windows x64 | `ysp-desktop` | WebView2 + mpv | 🧪 50/51 chaînes gratuites |

---

## Compilation et artefacts

Requiert **Rust 1.85+** (`edition = "2021"`).

```powershell
cargo test -p ysp-core
cargo build --release -p ysp-desktop
```

- **Releases** : <https://github.com/shuying-code/ysp-live/releases/latest> (`ysp-live-android-arm64.apk`, `ysp-live-android-armv7.apk`, `ysp-live-ios-unsigned.ipa`, `SHA256SUMS.txt`).
- **Workflow unifié** : `.github/workflows/release.yml` (`Release Build`).

---

## Utilisation, configuration et données

- Variables : `YSP_MPV`, `LOCALAPPDATA`/`HOME`, `CARGO_TARGET_DIR`, `ANDROID_HOME`/`ANDROID_NDK_HOME`/`JAVA_HOME`.
- Logs Windows : `%LOCALAPPDATA%\ysp-live\ysp-live.log` (hôte et statut uniquement). Android/iOS : mémoire uniquement.

---

## Protocole pont

`assets/auth_bridge.js` intercepte `/v1/player/get_live_info` et envoie `bridge_ready`, `live_info`, `playing`, `buffering`, `video_progress`, `playback_error`, `error`. Voir [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md).

---

## Structure du projet

```text
ysp-live/
├─ crates/ (ysp-core / ysp-desktop-mpv / ysp-desktop-ui / ysp-desktop / ysp-android-jni)
├─ android/   ios/   assets/   docs/   scripts/
├─ .github/workflows/release.yml
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
```

---

## Vérification, FAQ et retours

- Windows : 50/51 chaînes gratuites validées (CCTV10 renvoie `code=12` pour raisons de droits).
- Installation iOS : [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md).
- Issues : [docs/FEEDBACK.md](docs/FEEDBACK.md) · Sécurité : [SECURITY.md](SECURITY.md).

---

## Résumé des mises à jour

- **Architecture parallèle 5 Crates (v0.2.0)**, workflow unifié `.github/workflows/release.yml`, commentaires chinois dans tout le code Rust et README en 10 langues. Voir [CHANGELOG.md](CHANGELOG.md).

---

## Documentation

| Fichier | Description |
|---|---|
| [docs/LANGUAGE_AND_MODULES.md](docs/LANGUAGE_AND_MODULES.md) | Langages et modules |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Architecture |
| [docs/EXECUTION_PLAN.md](docs/EXECUTION_PLAN.md) | Plan d'exécution |
| [docs/ANDROID_AUTOSTART_AND_PRIORITY.md](docs/ANDROID_AUTOSTART_AND_PRIORITY.md) | Démarrage auto Android |
| [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md) | Protocole pont |
| [docs/PACKAGING_AND_SIZES.md](docs/PACKAGING_AND_SIZES.md) | Tailles de paquets |
| [docs/TEST_PLAN.md](docs/TEST_PLAN.md) | Plan de test |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Guide de retour |
| [docs/COMPLIANCE.md](docs/COMPLIANCE.md) | Conformité |
| [docs/FEASIBILITY_AND_SIZES.md](docs/FEASIBILITY_AND_SIZES.md) | Faisabilité |
| [docs/LIBMPV_ANDROID.md](docs/LIBMPV_ANDROID.md) | Android libmpv |
| [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | Licences tierces |
| [ios/README.md](ios/README.md) | Build iOS |
| [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Sideloadly Windows |
| [CHANGELOG.md](CHANGELOG.md) | Journal des modifications |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Contribution |
| [SECURITY.md](SECURITY.md) | Sécurité |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Code de conduite |

---

## Licence

Code : [MIT License](LICENSE). Voir [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) et [docs/COMPLIANCE.md](docs/COMPLIANCE.md).

© 2026 shuying-code
