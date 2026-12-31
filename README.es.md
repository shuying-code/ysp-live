# YSP Live

<p align="center">🌐 <b>语言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

<p align="center">
  <img src="ios/YspLive/Assets.xcassets/AppIcon.appiconset/AppIcon-1024.png" width="112" alt="YSP Live">
</p>

<p align="center">
  <b>Cliente en vivo para Android TV · Android · iPhone / iPad · Windows</b><br>
  WebView oculto realiza la autenticación oficial, los reproductores nativos manejan flujos verificados y el reproductor oficial actúa como respaldo.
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

> **Aviso de cumplimiento**: este proyecto solo realiza adaptación técnica entre reproductores y páginas oficiales. No provee fuentes de contenido, no elude DRM/pagos ni otorga derechos de redistribución.

---

## Por qué elegir ysp-live

- **Sin falsificar autenticación oficial**: el JS oficial dentro del WebView oculto gestiona `cKey`, `signature`, `token` y `ysign`.
- **Reproducción nativa + respaldo oficial**: usa libmpv / AVPlayer / mpv para canales verificados y el reproductor oficial para el resto.
- **Límites claros entre lenguajes**: Kotlin/Swift (APIs de plataforma), Rust 5-crate workspace (reglas compartidas) y JS sin frameworks (puente).
- **Datos sensibles mínimos**: las URLs completas, tokens y cookies no se registran ni persisten.

---

## Funcionalidades

- 64 canales semilla (51 gratuitos tras filtrar VIP), EPG del día, navegación D-pad, reproducción en segundo plano, variante `kiosk` opcional y UI en 10 idiomas.
- Android (`TextureView` / `SurfaceView`), iOS (SwiftUI + WKWebView + AVPlayer sin libmpv) y Windows (WebView2 + mpv con controles flotantes).

---

## Stack técnico y arquitectura

| Capa / Lenguaje | Módulo | Responsabilidad |
|---|---|---|
| Rust | `crates/ysp-core` | Modelos, validación de URLs, protocolo puente, EPG, transiciones |
| Rust | `crates/ysp-desktop-mpv` | Ciclo de vida de mpv, JobObject, IPC por tubería con nombre y logs |
| Rust | `crates/ysp-desktop-ui` | Plantillas de controles flotantes, EPG, monitor de clics y diálogos |
| Rust | `crates/ysp-desktop` | Host Windows WebView2 (`tao`/`wry`) |
| Rust | `crates/ysp-android-jni` | Fachada JNI (`libysp_core_android.so`) |
| Kotlin / Swift / JS | `android/`, `ios/`, `assets/auth_bridge.js` | Hosts de plataforma y puente oficial |

**5-Crate Cargo Workspace & DDD (4 capas)**: `auth_bridge.js → ysp-core → ysp-android-jni (Kotlin) / ysp-desktop-* (Windows) / Swift (iOS)`.

---

## Clientes y plataformas soportadas

| Plataforma | Entrada | Backend | Estado |
|---|---|---|---|
| Android móvil | `PhoneMainActivity` | WebView + libmpv / Oficial | ✅ Redmi K30S Ultra |
| Android TV | `TvMainActivity` | WebView + libmpv / Oficial | 🧪 Matriz TV pendiente |
| Android Kiosk | `kiosk` | Igual que Android | 🧪 Opcional |
| iPhone / iPad | SwiftUI + WKWebView | AVPlayer / Oficial | ✅ Build CI / iPhone Air parcial |
| Windows x64 | `ysp-desktop` | WebView2 + mpv | 🧪 50/51 canales gratuitos |

---

## Compilación y artefactos precompilados

Requiere **Rust 1.85+** (`edition = "2021"`).

```powershell
cargo test -p ysp-core
cargo build --release -p ysp-desktop
```

- **Releases**: <https://github.com/shuying-code/ysp-live/releases/latest> (`ysp-live-android-arm64.apk`, `ysp-live-android-armv7.apk`, `ysp-live-ios-unsigned.ipa`, `SHA256SUMS.txt`).
- **Workflow unificado**: `.github/workflows/release.yml` (`Release Build`) con auto-incremento `vXX.XX.XX`.

---

## Uso, configuración y datos

- Variables: `YSP_MPV`, `LOCALAPPDATA`/`HOME`, `CARGO_TARGET_DIR`, `ANDROID_HOME`/`ANDROID_NDK_HOME`/`JAVA_HOME`.
- Logs Windows: `%LOCALAPPDATA%\ysp-live\ysp-live.log` (solo host y estado). Android/iOS: solo memoria.

---

## Protocolo puente

`assets/auth_bridge.js` intercepta `/v1/player/get_live_info` y envía `bridge_ready`, `live_info`, `playing`, `buffering`, `video_progress`, `playback_error`, `error`. Ver [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md).

---

## Estructura del proyecto

```text
ysp-live/
├─ crates/ (ysp-core / ysp-desktop-mpv / ysp-desktop-ui / ysp-desktop / ysp-android-jni)
├─ android/   ios/   assets/   docs/   scripts/
├─ .github/workflows/release.yml
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
```

---

## Verificación, FAQ y reportes

- Windows: 50/51 canales gratuitos verificados (CCTV10 devuelve `code=12` por derechos).
- Sideload iOS: [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md).
- Issues: [docs/FEEDBACK.md](docs/FEEDBACK.md) · Seguridad: [SECURITY.md](SECURITY.md).

---

## Resumen de cambios

- **Arquitectura paralela de 5 Crates (v0.2.0)**, flujo unificado `.github/workflows/release.yml`, comentarios en chino en todo el código Rust y README en 10 idiomas. Ver [CHANGELOG.md](CHANGELOG.md).

---

## Documentación

| Archivo | Descripción |
|---|---|
| [docs/LANGUAGE_AND_MODULES.md](docs/LANGUAGE_AND_MODULES.md) | Lenguajes y módulos |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Arquitectura |
| [docs/EXECUTION_PLAN.md](docs/EXECUTION_PLAN.md) | Plan de ejecución |
| [docs/ANDROID_AUTOSTART_AND_PRIORITY.md](docs/ANDROID_AUTOSTART_AND_PRIORITY.md) | Inicio automático Android |
| [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md) | Protocolo puente |
| [docs/PACKAGING_AND_SIZES.md](docs/PACKAGING_AND_SIZES.md) | Tamaños de paquetes |
| [docs/TEST_PLAN.md](docs/TEST_PLAN.md) | Plan de pruebas |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Guía de feedback |
| [docs/COMPLIANCE.md](docs/COMPLIANCE.md) | Cumplimiento |
| [docs/FEASIBILITY_AND_SIZES.md](docs/FEASIBILITY_AND_SIZES.md) | Viabilidad |
| [docs/LIBMPV_ANDROID.md](docs/LIBMPV_ANDROID.md) | Android libmpv |
| [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | Licencias de terceros |
| [ios/README.md](ios/README.md) | Build iOS |
| [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Sideloadly en Windows |
| [CHANGELOG.md](CHANGELOG.md) | Cambios |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Contribución |
| [SECURITY.md](SECURITY.md) | Seguridad |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Código de conducta |

---

## Licencia

Código: [MIT License](LICENSE). Ver [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) y [docs/COMPLIANCE.md](docs/COMPLIANCE.md).

© 2026 shuying-code
