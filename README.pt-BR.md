# YSP Live

<p align="center">🌐 <b>语言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

<p align="center">
  <img src="ios/YspLive/Assets.xcassets/AppIcon.appiconset/AppIcon-1024.png" width="112" alt="YSP Live">
</p>

<p align="center">
  <b>Cliente ao vivo para Android TV · Android · iPhone / iPad · Windows</b><br>
  A WebView oculta faz a autenticação oficial, players nativos reproduzem streams verificados e o player oficial atua como fallback.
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

> **Aviso de conformidade**: este projeto faz apenas adaptação técnica entre players e páginas oficiais. Não contorna DRM nem fornece direitos de redistribuição de conteúdo.

---

## Por que escolher o ysp-live

- **Sem falsificar autenticação oficial**: o JS oficial na WebView oculta gera `cKey`, `signature`, `token` e `ysign`.
- **Reprodução nativa + fallback oficial**: libmpv / AVPlayer / mpv para canais verificados, player oficial para os demais.
- **Fronteiras claras entre linguagens**: Kotlin/Swift (plataforma), Rust 5-crate workspace (núcleo compartilhado) e JS sem frameworks (ponte).
- **Dados sensíveis mínimos**: URLs completas, tokens e cookies não são gravados em logs nem persistidos.

---

## Funcionalidades

- 64 canais semente (51 gratuitos após filtrar VIP), EPG do dia, navegação D-pad, segundo plano, variante `kiosk` opcional e UI em 10 idiomas.
- Android (`TextureView`/`SurfaceView`), iOS (SwiftUI + WKWebView + AVPlayer sem libmpv) e Windows (WebView2 + mpv).

---

## Stack técnica e arquitetura

| Camada / Linguagem | Módulo | Responsabilidade |
|---|---|---|
| Rust | `crates/ysp-core` | Modelos, validação de URL, protocolo ponte, EPG, transições |
| Rust | `crates/ysp-desktop-mpv` | Processo mpv, JobObject, IPC por pipe nomeado e logs |
| Rust | `crates/ysp-desktop-ui` | Templates de overlay, EPG, monitor de cliques e diálogos |
| Rust | `crates/ysp-desktop` | Host Windows WebView2 (`tao`/`wry`) |
| Rust | `crates/ysp-android-jni` | Fachada JNI (`libysp_core_android.so`) |
| Kotlin / Swift / JS | `android/`, `ios/`, `assets/auth_bridge.js` | Hosts nativos e ponte oficial |

---

## Plataformas suportadas

| Plataforma | Entrada | Backend | Status |
|---|---|---|---|
| Android celular | `PhoneMainActivity` | WebView + libmpv / Oficial | ✅ Redmi K30S Ultra |
| Android TV | `TvMainActivity` | WebView + libmpv / Oficial | 🧪 Matriz TV pendente |
| Android Kiosk | `kiosk` | Igual ao Android | 🧪 Opcional |
| iPhone / iPad | SwiftUI + WKWebView | AVPlayer / Oficial | ✅ Build CI / iPhone Air parcial |
| Windows x64 | `ysp-desktop` | WebView2 + mpv | 🧪 50/51 canais gratuitos |

---

## Compilação e artefatos

Requer **Rust 1.85+** (`edition = "2021"`).

```powershell
cargo test -p ysp-core
cargo build --release -p ysp-desktop
```

- **Releases**: <https://github.com/shuying-code/ysp-live/releases/latest> (`ysp-live-android-arm64.apk`, `ysp-live-android-armv7.apk`, `ysp-live-ios-unsigned.ipa`, `SHA256SUMS.txt`).
- **Workflow unificado**: `.github/workflows/release.yml` (`Release Build`).

---

## Uso, configuração e dados

- Variáveis: `YSP_MPV`, `LOCALAPPDATA`/`HOME`, `CARGO_TARGET_DIR`, `ANDROID_HOME`/`ANDROID_NDK_HOME`/`JAVA_HOME`.
- Logs Windows: `%LOCALAPPDATA%\ysp-live\ysp-live.log` (apenas host e status). Android/iOS: somente memória.

---

## Protocolo ponte

`assets/auth_bridge.js` intercepta `/v1/player/get_live_info` e envia `bridge_ready`, `live_info`, `playing`, `buffering`, `video_progress`, `playback_error`, `error`. Veja [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md).

---

## Estrutura do projeto

```text
ysp-live/
├─ crates/ (ysp-core / ysp-desktop-mpv / ysp-desktop-ui / ysp-desktop / ysp-android-jni)
├─ android/   ios/   assets/   docs/   scripts/
├─ .github/workflows/release.yml
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
```

---

## Verificação, FAQ e feedback

- Windows: 50/51 canais gratuitos verificados (CCTV10 retorna `code=12` por direitos autorais).
- Sideload iOS: [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md).
- Issues: [docs/FEEDBACK.md](docs/FEEDBACK.md) · Segurança: [SECURITY.md](SECURITY.md).

---

## Resumo de atualizações

- **Arquitetura paralela de 5 Crates (v0.2.0)**, workflow unificado `.github/workflows/release.yml`, comentários em chinês em todo o código Rust e READMEs em 10 idiomas. Veja [CHANGELOG.md](CHANGELOG.md).

---

## Documentação

| Arquivo | Descrição |
|---|---|
| [docs/LANGUAGE_AND_MODULES.md](docs/LANGUAGE_AND_MODULES.md) | Linguagens e módulos |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Arquitetura |
| [docs/EXECUTION_PLAN.md](docs/EXECUTION_PLAN.md) | Plano de execução |
| [docs/ANDROID_AUTOSTART_AND_PRIORITY.md](docs/ANDROID_AUTOSTART_AND_PRIORITY.md) | Autostart Android |
| [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md) | Protocolo ponte |
| [docs/PACKAGING_AND_SIZES.md](docs/PACKAGING_AND_SIZES.md) | Tamanhos de pacotes |
| [docs/TEST_PLAN.md](docs/TEST_PLAN.md) | Plano de testes |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Guia de feedback |
| [docs/COMPLIANCE.md](docs/COMPLIANCE.md) | Conformidade |
| [docs/FEASIBILITY_AND_SIZES.md](docs/FEASIBILITY_AND_SIZES.md) | Viabilidade |
| [docs/LIBMPV_ANDROID.md](docs/LIBMPV_ANDROID.md) | Android libmpv |
| [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | Licenças de terceiros |
| [ios/README.md](ios/README.md) | Build iOS |
| [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Sideloadly no Windows |
| [CHANGELOG.md](CHANGELOG.md) | Histórico |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Contribuição |
| [SECURITY.md](SECURITY.md) | Segurança |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Código de conduta |

---

## Licença

Código: [MIT License](LICENSE). Veja [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) e [docs/COMPLIANCE.md](docs/COMPLIANCE.md).

© 2026 shuying-code
