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

  <p><b>Cliente de TV en vivo para Android TV · Android · iPhone / iPad · Windows · macOS · Linux</b><br />
  Un WebView oculto completa la autenticación oficial; el reproductor nativo gestiona los flujos verificados y el reproductor web oficial actúa como respaldo fluido.</p>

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
    <a href="#highlights"><b>Puntos clave</b></a> ·
    <a href="#architecture"><b>Arquitectura</b></a> ·
    <a href="#platforms"><b>Plataformas y descargas</b></a> ·
    <a href="#quick-start"><b>Inicio rápido</b></a> ·
    <a href="#features"><b>Funciones</b></a> ·
    <a href="#verification"><b>Pruebas y límites</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#compliance"><b>Seguridad y cumplimiento</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/ysp-live/releases/latest">📥 Descargar última versión</a> ·
    <a href="https://github.com/shuying-code/ysp-live/issues/new?template=bug_report.yml">🐛 Reportar problema</a> ·
    <a href="docs/LANGUAGE_AND_MODULES.md">📖 Selección de módulos</a> ·
    <a href="CHANGELOG.md">📜 Registro de cambios</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Tabla de contenidos</kbd></summary>
  <ul>
  <li><a href="#highlights">Puntos clave</a></li>
  <li><a href="#architecture">Arquitectura</a></li>
  <li><a href="#platforms">Plataformas y descargas</a></li>
  <li><a href="#quick-start">Inicio rápido</a></li>
  <li><a href="#features">Funciones</a></li>
  <li><a href="#verification">Pruebas y límites</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#compliance">Seguridad y cumplimiento</a></li>
  <li><a href="#contributors-trends">Colaboradores y tendencias</a></li>
  </ul>
</details>

---

> [!NOTE]
> **Estado real de pruebas (2026-11-22 / 2026-11-28)**  
> - **Android**: verificado en Redmi K30S Ultra (Android 12 / arm64) con reproducción, cambio de canal, EPG, páginas alternativas de CCTV y libmpv nativo. Android TV, Kiosk, 4K/8K/HDR/AVS3 y el resto de canales aún requieren pruebas más amplias.  
> - **iOS**: GitHub Actions genera un IPA sin firmar; se verificaron algunos canales en un iPhone Air.  
> - **Windows**: **50/51** canales gratuitos verificados (4 con mpv nativo + 46 con WebView2 oficial; CCTV10 devuelve `code=12` por restricciones de derechos de autor en origen).

> [!IMPORTANT]
> **Aviso de cumplimiento**  
> Este proyecto solo ofrece un adaptador técnico entre el reproductor y las páginas oficiales: **no proporciona fuentes de contenido ni elude DRM, pagos, membresías o restricciones regionales**, y no posee licencias de redistribución de CCTV, Yangshipin ni cadenas provinciales. Obtén las autorizaciones necesarias y revisa las licencias de terceros antes de distribuir públicamente o usar con fines comerciales.

---

<a id="highlights"></a>

## ✨ Puntos clave

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🔑 Sin falsificar la autenticación oficial</h3>
      <p>Un WebView oculto carga las páginas oficiales de Yangshipin para que el JavaScript oficial gestione la lógica cambiante de <code>cKey</code>, <code>signature</code>, <code>token</code> y <code>ysign</code>, evitando ingeniería inversa y parámetros fijos.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🎬 Reproducción nativa + respaldo oficial</h3>
      <p>Los canales verificados envían el flujo HLS a <b>libmpv</b> (Android) / <b>AVPlayer</b> (iOS) / <b>mpv</b> (escritorio), mientras que el resto vuelve con fluidez al reproductor oficial integrado para equilibrar rendimiento y compatibilidad.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>📺 85 canales semilla / 72 gratuitos</h3>
      <p>Incluye 40 canales CCTV, 24 satelitales, 18 de Guangdong Litchi TV y 3 de Phoenix Show. Tras filtrar los VIP muestra 72 canales gratuitos con EPG del día (análisis protobuf) y rutas de respaldo de CCTV.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🌍 Nativo multiplataforma + UI en 10 idiomas</h3>
      <p>Doble formato Android teléfono/TV (menú D-pad para control remoto y Kiosk opcional), SwiftUI nativo en iOS y cliente de escritorio sin bordes (Windows / macOS / Linux) que sigue automáticamente 10 idiomas del sistema.</p>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>

## 🏗️ Arquitectura

**Arquitectura políglota deliberada**: las API de plataforma van en Kotlin / Swift, las reglas compartidas y validaciones en Rust (espacio de trabajo de 5 crates) y la interceptación dentro de la página en JavaScript sin frameworks.

```mermaid
flowchart TB
    JS["JS oficial de página (assets/auth_bridge.js)"] -->|"Mensajes JSON del puente (HLS / calidad / estado)"| CORE["crates/ysp-core (Núcleo · validación / EPG / estados)"]
    CORE --> JNI["crates/ysp-android-jni (libysp_core_android.so)"]
    CORE --> MPV["crates/ysp-desktop-mpv (mpv / JobObject / Pipe IPC)"]
    CORE --> UI["crates/ysp-desktop-ui (Controles superpuestos / EPG)"]
    JNI --> AND["Kotlin: Android teléfono / TV (WebView + libmpv)"]
    MPV --> DESK["crates/ysp-desktop (WebView2 / host escritorio)"]
    UI --> DESK
    JS -.->|"Mismo protocolo"| IOS["SwiftUI: iOS (WKWebView + AVPlayer)"]
```

**Flujo de autenticación y reproducción**

```mermaid
flowchart LR
    Pick["Selección de canal"] --> Pause["Guardar pid y pausar reproductor anterior"]
    Pause --> WV["WebView oculto carga página oficial"]
    WV --> XHR["Interceptar /v1/player/get_live_info"]
    XHR --> Check["Rust / Kotlin / Swift validan HTTPS / host / .m3u8"]
    Check -->|"Canal nativo verificado"| Native["Reproducción nativa libmpv / AVPlayer / mpv"]
    Check -->|"Otros o flujos con anomalías"| Fallback["Respaldo con reproductor WebView oficial"]
```

**Restricciones clave de seguridad**: no codificar `cKey`/`token`/`ysign`; no pasar URLs `blob:` a reproductores nativos; mantener solo una pista de audio tras estabilizar la reproducción nativa; limitar la lista blanca de navegación a `yangshipin.cn`, `cctv.com`, `cctv.cn`, `cntv.cn` y subdominios; nunca escribir URLs completas, tokens ni cookies en registros, notificaciones o almacenamiento persistente.

<details>
<summary><b>🧩 Desplegar reparto de módulos, grafo paralelo de 5 crates y estructura de directorios</b></summary>

| Lenguaje / capa | Módulo principal | Responsabilidad |
|---|---|---|
| **Rust (núcleo compartido)** | `crates/ysp-core` | Modelo de canales, validación PID/fecha y URL HLS, puente, concesión, URL EPG y transiciones de cambio |
| **Rust (mpv escritorio)** | `crates/ysp-desktop-mpv` | Ciclo de vida de mpv, Win32 JobObject, IPC por tuberías con nombre y registros censurados |
| **Rust (UI escritorio)** | `crates/ysp-desktop-ui` | Plantillas de superposición, panel EPG, monitoreo de clics y diálogos de error |
| **Rust (host escritorio)** | `crates/ysp-desktop` | WebView2 oculto (`tao 0.37.3` + `wry 0.57.3`), scripts iniciales, IPC y pantalla completa |
| **Rust (Android JNI)** | `crates/ysp-android-jni` | Exporta `libysp_core_android.so` (`jni 0.21`) para Kotlin |
| **Kotlin (Android)** | `android/app/src/main/java` | Entradas teléfono/TV, autenticación WebView, servicio libmpv, D-pad, EPG, servicio en primer plano, autoarranque y Kiosk |
| **Swift (iOS)** | `ios/YspLive` | SwiftUI, WKWebView oculto, AVPlayer, EPG, recuperación en segundo plano (sin libmpv) |
| **JavaScript (puente)** | `assets/auth_bridge.js` | Interceptación XHR/fetch, reenvío HLS, pausa del medio oficial y utilidades de cambio/respaldo |

```mermaid
flowchart BT
    subgraph L0["L0: Núcleo multiplataforma (sin UI/WebView/JNI, ~1s .rmeta)"]
        CORE["ysp-core (channels.json / EPG / bridge / transition.rs)"]
    end

    subgraph L1["L1: Capas paralelas de escritorio"]
        MPV["ysp-desktop-mpv (sin wry/tao)"]
        UI["ysp-desktop-ui (sin mpv)"]
    end

    subgraph L2["L2: Artefactos por destino (default-members omite Android JNI)"]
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

#### Estructura de directorios

```text
ysp-live/
├─ crates/
│  ├─ ysp-core/                 Núcleo compartido (DDD 4 capas): canales, puente, validación URL, EPG, transiciones y tests
│  ├─ ysp-desktop-mpv/          Infraestructura escritorio: gestión mpv, Win32 JobObject, Pipe IPC y logs redactados
│  ├─ ysp-desktop-ui/           Interfaz escritorio: plantillas superpuestas, panel EPG, clics y diálogos de error
│  ├─ ysp-desktop/              Host Windows: WebView2 oculto (tao/wry), puente de autenticación y orquestación
│  └─ ysp-android-jni/          Fachada JNI para Android (libysp_core_android.so)
├─ android/                     Host Kotlin para Android teléfono/TV, variantes standard/kiosk
├─ ios/                         Cliente nativo SwiftUI + WKWebView + AVPlayer (con XcodeGen y guía de sideload)
├─ assets/                      channels.json y auth_bridge.js
├─ docs/                        Arquitectura, límites de lenguaje, autoarranque, puente, tamaños, tests y cumplimiento
├─ scripts/                     Compilación, ejecución, descarga de nativos, pruebas de pantalla y chequeos estáticos
├─ .github/workflows/           Flujo unificado de lanzamientos (release.yml)
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
```

> Los `.so` en `android/app/src/main/jniLibs` están ignorados por `.gitignore`; tras clonar, ejecuta `scripts/fetch-android-natives.ps1`.

</details>

---

<a id="platforms"></a>

## 💻 Plataformas compatibles y artefactos

Descarga desde la [última versión](https://github.com/shuying-code/ysp-live/releases/latest) (incluye `SHA256SUMS.txt`):

| Plataforma | Arquitectura / entrada | Artefactos precompilados | Estado actual |
|---|---|---|---|
| **Android teléfono / TV** | `arm64-v8a` / `armeabi-v7a` / `x86_64` | `ysp-live-android-{arm64,armv7,x86_64}.apk` (firma debug) | ✅ Verificado en teléfono; matriz TV pendiente |
| **Android Kiosk** | `arm64-v8a` (con HOME alias) | `ysp-live-android-kiosk-arm64.apk` | 🧪 Variante opcional |
| **iPhone / iPad** | `arm64` (SwiftUI + AVPlayer) | `ysp-live-ios-unsigned.ipa` (sin firmar, sideload propio) | ✅ Compila bien; prueba parcial en iPhone Air |
| **Windows** | x64 (`ysp-desktop`) | `ysp-live-windows-x64-setup.exe` / `.zip` / `.exe` | ✅ 50/51 canales gratuitos verificados |
| **macOS** | Universal (`arm64` + `x86_64`) | `ysp-live-macos-universal.dmg` / `.tar.gz` (ad-hoc) | 🧪 Empaquetado automático en CI |
| **Linux** | x64 (WebKit2GTK 4.1) | `ysp-live-linux-x64.AppImage` / `.deb` / `.tar.gz` | 🧪 Empaquetado automático en CI |

> En escritorio `mpv` es opcional: si no se detecta (ni se define `YSP_MPV`), se recurre automáticamente al reproductor WebView oficial integrado. Los APK con distintas firmas de depuración no se pueden instalar uno encima del otro; las firmas iOS con Apple ID gratuito suelen caducar en 7 días (ver [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md)).

---

<a id="quick-start"></a>

## 🚀 Inicio rápido

- **Android**: descarga e instala el APK de tu arquitectura. En teléfono toca para abrir el panel de canales; en TV usa las flechas del mando para abrir la lista, arriba/abajo para cambiar, derecha para la EPG del día e izquierda para volver.
- **Escritorio**: abre el instalador o ejecutable (soporta `--channel CCTV1`, `--pid <pid>`, `--list-channels`). Mueve el ratón para mostrar el panel izquierdo, controles de ventana y menú de calidad; <kbd>Esc</kbd> oculta y <kbd>Ctrl</kbd>+<kbd>Q</kbd> / <kbd>Cmd</kbd>+<kbd>Q</kbd> cierra.
- **iOS**: sigue [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) o firma e instala desde Xcode.

<details>
<summary><b>🛠️ Desplegar comandos de compilación desde código fuente (Rust / Windows / Android / iOS / macOS / Linux)</b></summary>

Requiere **Rust 1.85+** (`edition = "2021"`). Android requiere JDK 17 + SDK/NDK `26.1.10909125`; iOS requiere macOS + Xcode + XcodeGen.

```powershell
# 1. Pruebas del núcleo Rust y chequeos estáticos
$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA 'ysp-live\cargo-target'
cargo test -p ysp-core
powershell -ExecutionPolicy Bypass -File .\scripts\check.ps1

# 2. Escritorio Windows (YSP_MPV opcional)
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

# 5. Escritorio macOS / Linux (en Ubuntu/Debian instala antes paquetes dev de GTK3 y WebKit2GTK 4.1)
cargo test --workspace --exclude ysp-android-jni
cargo build --release -p ysp-desktop
```

</details>

---

<a id="features"></a>

## 📖 Funciones

<details>
<summary><b>Desplegar lista completa de funciones, variables de entorno, rutas de logs y protocolo puente</b></summary>

#### Funciones principales

- **Catálogo multifuente**: 85 semillas integradas (40 CCTV, 24 satelitales, 18 Guangdong Litchi TV, 3 Phoenix Show); muestra 72 canales gratuitos tras filtrar VIP.
- **Doble formato Android**: teléfono `LAUNCHER` + `TextureView`, TV `LEANBACK_LAUNCHER` + `SurfaceView`; navegación D-pad con auto-ocultamiento en 5 segundos.
- **EPG del día y respaldo CCTV**: decodificación protobuf nativa con caché; si los CCTV principales fallan o tardan más de 10 segundos, se puede cambiar a la página en vivo de CCTV.
- **Reproducción en segundo plano**: servicio en primer plano `mediaPlayback` con notificación en Android, audio en segundo plano en iOS y `activity-alias` HOME en la variante `kiosk`.
- **UI multilingüe**: Android e iOS siguen el idioma del sistema en 10 idiomas (idioma por app en Android 13+).
- **UX de Windows**: el movimiento del ratón muestra el panel de canales/EPG a la izquierda, botones de ventana arriba a la derecha y selector de calidad abajo a la derecha; transición a pantalla completa; controles acoplados al mover la ventana; 4 canales mpv nativos + 46 WebView2 oficiales.

#### Variables de entorno y rutas de logs

| Variable | Ámbito | Descripción |
|---|---|---|
| `YSP_MPV` | Windows escritorio | Ruta absoluta a `mpv.exe` (desactiva búsqueda automática si se define) |
| `LOCALAPPDATA` / `HOME` | Logs escritorio | Windows: `%LOCALAPPDATA%\ysp-live\ysp-live.log`; macOS/Linux: `$HOME/ysp-live/ysp-live.log` |
| `CARGO_TARGET_DIR` | Compilación local | Ruta recomendada: `%LOCALAPPDATA%\ysp-live\cargo-target` |
| `ANDROID_HOME` / `ANDROID_NDK_HOME` / `JAVA_HOME` | Compilación Android | Rutas de Android SDK, NDK (`26.1.10909125`) y JDK 17 |

En Android / iOS las URLs de reproducción solo viven en memoria del proceso y nunca se guardan en SharedPreferences, notificaciones ni reportes de fallo.

#### Protocolo puente (`assets/auth_bridge.js`)

| Dirección | Mensaje / función | Descripción |
|---|---|---|
| Página → host | `bridge_ready` | Script inyectado listo |
| Página → host | `live_info` | `playurl` (HTTPS `.m3u8`), `defn`, `livepid`, `formats` y `backupurls` capturados |
| Página → host | `playing` / `buffering` / `video_progress` | Dimensiones de vídeo, búfer y latido de 2 segundos en iOS |
| Página → host | `playback_error` / `error` | Error de reproducción o página (sin cabeceras de autenticación ni URL completa) |
| Host → página | `window.__yspApplyLiveQuality(fn)` | Solicita cambio de calidad |
| Host → página | `window.__yspPlayBackupUrl(url)` / `window.__yspStopBackupPlayer()` | Inicia o detiene el CDN de respaldo oficial `backurl_list` |

Especificación completa en [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md).

</details>

---

<a id="verification"></a>

## 🧪 Pruebas y límites

<details>
<summary><b>Desplegar alcance verificado, límites actuales y referencia de tamaños</b></summary>

- **Android**: probado en Redmi K30S Ultra (`M2007J3SC`, Android 12, arm64) con CCTV1/CCTV5, Beijing TV y Jiangsu TV, página alternativa CCTV1 y decodificación hardware libmpv MediaCodec en Tianjin TV; matriz validada en 13 viewports simulados.
- **iOS**: IPA sin firmar compilado en Actions e instalado con Sideloadly en iPhone Air para pruebas de 120 s en algunos canales.
- **Windows**: 50 de 51 canales gratuitos funcionan (46 WebView2 + 4 mpv nativo); CCTV10 devuelve `code=12`.
- **Límites actuales**: la lista blanca nativa de Android solo incluye Tianjin TV; algunos flujos TS/H.264 muestran artefactos en decodificación por software de escritorio y vuelven al reproductor oficial; Android TV / D-pad / Kiosk / 4K/8K/HDR/AVS3 / `MediaSession` requieren más pruebas; la página web alternativa de CCTV en iOS está desactivada por defecto.

| Artefacto (2026-11-19 arm64) | Bytes | Aprox. |
|---|---:|---:|
| `standard` arm64 debug / release unsigned | 32,119,583 / 31,587,300 | 32.1 / 31.6 MB |
| `kiosk` arm64 debug | 32,120,410 | 32.1 MB |
| `standard` arm64 AAB | 15,203,349 | 15.2 MB |
| `standard` universal debug (arm64 + x86_64) | 68,120,196 | 68.1 MB |
| Rust JNI `libysp_core_android.so` arm64 | 574,208 | 0.57 MB |

</details>

---

<a id="faq"></a>

## ❓ Preguntas frecuentes

<details>
<summary><b>¿Por qué no capturar paquetes y fijar <code>cKey</code> / <code>token</code>?</b></summary>
Los parámetros oficiales cambian con frecuencia y tienen controles anti-abuso. Dejar que el JS oficial se autentique en un WebView oculto es más estable y respeta la norma de no falsificar firmas.
</details>

<details>
<summary><b>¿Por qué no se reproduce CCTV10?</b></summary>
La API oficial devuelve `code=12` ("Señal en vivo suspendida a petición del titular de derechos"). Es una restricción de origen, no un error del cliente.
</details>

<details>
<summary><b>¿Por qué el APK de depuración no se puede instalar sobre una versión anterior?</b></summary>
Los distintos certificados de depuración son incompatibles. Desinstala el paquete anterior antes de reinstalar; para distribución formal configura tu propia firma de lanzamiento.
</details>

<details>
<summary><b>¿Cómo instalar el IPA sin firmar y qué hacer si Windows no encuentra mpv?</b></summary>
Firma e instala el IPA con Sideloadly, AltStore o Xcode (ver [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md)). En Windows, añade mpv al `PATH` o define `YSP_MPV`; si falta, el cliente usa automáticamente el reproductor WebView oficial.
</details>

---

<a id="compliance"></a>

## 🔐 Seguridad y cumplimiento

- No implementa descifrado DRM, omisión de pagos, bloqueo de anuncios, evasión geográfica ni falsificación de firmas; las URLs completas, tokens y cookies nunca se registran ni persisten.
- Las librerías nativas libmpv/FFmpeg incluidas en el APK de Android se compilan bajo GPL-3.0-or-later (su redistribución exige cumplir dichas obligaciones); los paquetes de iOS no incluyen libmpv.
- Este proyecto no tiene derechos de distribución de contenido. Obtén autorización y revisa las licencias y patentes de mpv/FFmpeg antes de cualquier uso comercial. Consulta [docs/COMPLIANCE.md](docs/COMPLIANCE.md) y [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md).

<details>
<summary><b>📚 Desplegar índice completo de documentación</b></summary>

| Archivo | Contenido |
|---|---|
| [docs/LANGUAGE_AND_MODULES.md](docs/LANGUAGE_AND_MODULES.md) | Selección de lenguajes y módulos |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Arquitectura y límites de ejecución |
| [docs/EXECUTION_PLAN.md](docs/EXECUTION_PLAN.md) | Plan de ejecución |
| [docs/ANDROID_AUTOSTART_AND_PRIORITY.md](docs/ANDROID_AUTOSTART_AND_PRIORITY.md) | Autoarranque y prioridad en Android |
| [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md) | Especificación del protocolo puente |
| [docs/PACKAGING_AND_SIZES.md](docs/PACKAGING_AND_SIZES.md) | Comparativa de tamaños de empaquetado |
| [docs/TEST_PLAN.md](docs/TEST_PLAN.md) | Plan de pruebas |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Guía de comentarios |
| [docs/COMPLIANCE.md](docs/COMPLIANCE.md) | Cumplimiento y autorización de contenidos |
| [docs/FEASIBILITY_AND_SIZES.md](docs/FEASIBILITY_AND_SIZES.md) | Viabilidad, plataformas y tamaños |
| [docs/LIBMPV_ANDROID.md](docs/LIBMPV_ANDROID.md) | Implementación y tamaño de libmpv en Android |
| [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | Licencias de terceros y límites de distribución |
| [ios/README.md](ios/README.md) · [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Compilación iOS y sideload desde Windows |

</details>

---

<a id="community"></a>

## 🤝 Contribuciones y comentarios

Antes de abrir un issue, lee la [Guía de comentarios](docs/FEEDBACK.md) y elimina URLs HLS completas, tokens, cookies, Apple ID e identificadores de dispositivo.

- 🐞 [Bug / problema de reproducción](https://github.com/shuying-code/ysp-live/issues/new?template=bug_report.yml) · 💡 [Sugerencia](https://github.com/shuying-code/ysp-live/issues/new?template=feature_request.yml) · ❓ [Pregunta](https://github.com/shuying-code/ysp-live/issues/new?template=question.yml) · 🔐 [Reportar vulnerabilidad](https://github.com/shuying-code/ysp-live/security/advisories/new)
- 📜 [Changelog](CHANGELOG.md) · 🤝 [Contribuir](CONTRIBUTING.md) · 🔐 [Política de seguridad](SECURITY.md) · ⚖️ [Código de conducta](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 Colaboradores y tendencias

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
  <p>⭐ Si <b>YSP Live</b> te resulta útil, ¡dale una estrella para apoyar el desarrollo de código abierto!</p>
  <p>
    <a href="https://github.com/shuying-code/ysp-live/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/ysp-live/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">Más proyectos (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Volver arriba</a>)</p>
