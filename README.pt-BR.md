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

  <p><b>Cliente de TV ao vivo para Android TV · Android · iPhone / iPad · Windows · macOS · Linux</b><br />
  Um WebView oculto realiza a autenticação oficial; o reprodutor nativo reproduz fluxos verificados e o player oficial da página atua como fallback suave.</p>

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
    <a href="#highlights"><b>Destaques</b></a> ·
    <a href="#architecture"><b>Arquitetura</b></a> ·
    <a href="#platforms"><b>Plataformas e downloads</b></a> ·
    <a href="#quick-start"><b>Início rápido</b></a> ·
    <a href="#features"><b>Recursos</b></a> ·
    <a href="#verification"><b>Testes e limites</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#compliance"><b>Segurança e conformidade</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/ysp-live/releases/latest">📥 Baixar versão mais recente</a> ·
    <a href="https://github.com/shuying-code/ysp-live/issues/new?template=bug_report.yml">🐛 Relatar problema</a> ·
    <a href="docs/LANGUAGE_AND_MODULES.md">📖 Seleção de módulos</a> ·
    <a href="CHANGELOG.md">📜 Changelog</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 Sumário</kbd></summary>
  <ul>
  <li><a href="#highlights">Destaques</a></li>
  <li><a href="#architecture">Arquitetura</a></li>
  <li><a href="#platforms">Plataformas e downloads</a></li>
  <li><a href="#quick-start">Início rápido</a></li>
  <li><a href="#features">Recursos</a></li>
  <li><a href="#verification">Testes e limites</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#compliance">Segurança e conformidade</a></li>
  <li><a href="#contributors-trends">Contribuidores e tendências</a></li>
  </ul>
</details>

---

> [!NOTE]
> **Status real de testes (2026-11-22 / 2026-11-28)**  
> - **Android**: verificado no Redmi K30S Ultra (Android 12 / arm64) com reprodução, troca de canal, EPG, páginas alternativas de CCTV e libmpv nativo. Android TV, Kiosk, 4K/8K/HDR/AVS3 e demais canais ainda precisam de validação ampliada.  
> - **iOS**: GitHub Actions gera um IPA não assinado; alguns canais foram testados no iPhone Air.  
> - **Windows**: **50/51** canais gratuitos testados com sucesso (4 em mpv nativo + 46 em WebView2 oficial; CCTV10 retorna `code=12` por restrição de direitos autorais na origem).

> [!IMPORTANT]
> **Aviso de conformidade**  
> Este projeto oferece apenas uma camada técnica entre o player e as páginas oficiais: **não fornece fontes de conteúdo nem contorna DRM, pagamentos, assinaturas ou restrições regionais**, e não possui licença de redistribuição da CCTV, Yangshipin ou emissoras regionais. Obtenha autorização e revise as licenças de terceiros antes de distribuição pública ou uso comercial.

---

<a id="highlights"></a>

## ✨ Destaques

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🔑 Sem falsificar a autenticação oficial</h3>
      <p>Um WebView oculto carrega as páginas oficiais da Yangshipin para que o JavaScript oficial lide com a lógica mutável de <code>cKey</code>, <code>signature</code>, <code>token</code> e <code>ysign</code>, evitando engenharia reversa e parâmetros fixos.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🎬 Reprodução nativa + fallback oficial</h3>
      <p>Canais verificados enviam o stream HLS para <b>libmpv</b> (Android) / <b>AVPlayer</b> (iOS) / <b>mpv</b> (desktop), enquanto os demais retornam suavemente ao player oficial da página para equilibrar desempenho e compatibilidade.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>📺 85 canais semente / 72 gratuitos</h3>
      <p>Traz 40 canais CCTV, 24 via satélite, 18 Guangdong Litchi TV e 3 Phoenix Show. Após filtrar VIPs, exibe 72 canais gratuitos com EPG do dia (parse protobuf) e rotas alternativas CCTV.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🌍 Nativo multiplataforma + UI em 10 idiomas</h3>
      <p>Dois formatos Android (celular/TV com gaveta D-pad e Kiosk opcional), SwiftUI nativo no iOS e cliente desktop sem bordas (Windows / macOS / Linux) acompanhando automaticamente 10 idiomas do sistema.</p>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>

## 🏗️ Arquitetura

**Arquitetura políglota intencional**: APIs de plataforma em Kotlin / Swift, regras compartilhadas e validação em Rust (workspace de 5 crates) e interceptação de página em JavaScript sem frameworks.

```mermaid
flowchart TB
    JS["JS oficial da página (assets/auth_bridge.js)"] -->|"Mensagens JSON da ponte (HLS / qualidade / status)"| CORE["crates/ysp-core (Núcleo · validação / EPG / estados)"]
    CORE --> JNI["crates/ysp-android-jni (libysp_core_android.so)"]
    CORE --> MPV["crates/ysp-desktop-mpv (mpv / JobObject / Pipe IPC)"]
    CORE --> UI["crates/ysp-desktop-ui (Controles sobrepostos / EPG)"]
    JNI --> AND["Kotlin: Android celular / TV (WebView + libmpv)"]
    MPV --> DESK["crates/ysp-desktop (WebView2 / host desktop)"]
    UI --> DESK
    JS -.->|"Mesmo protocolo"| IOS["SwiftUI: iOS (WKWebView + AVPlayer)"]
```

**Fluxo de autenticação e reprodução**

```mermaid
flowchart LR
    Pick["Escolha do canal"] --> Pause["Salvar pid e pausar player anterior"]
    Pause --> WV["WebView oculto carrega página oficial"]
    WV --> XHR["Interceptar /v1/player/get_live_info"]
    XHR --> Check["Rust / Kotlin / Swift validam HTTPS / host / .m3u8"]
    Check -->|"Canal nativo verificado"| Native["Reprodução nativa libmpv / AVPlayer / mpv"]
    Check -->|"Outros ou fluxos instáveis"| Fallback["Fallback no player WebView oficial"]
```

**Restrições de segurança essenciais**: nunca fixar `cKey`/`token`/`ysign`; não enviar URLs `blob:` aos players nativos; manter apenas uma faixa de áudio após estabilizar a reprodução nativa; restringir a lista de permissão de navegação a `yangshipin.cn`, `cctv.com`, `cctv.cn`, `cntv.cn` e subdomínios; nunca gravar URLs completas, tokens ou cookies em logs, notificações ou armazenamento persistente.

<details>
<summary><b>🧩 Expandir divisão de módulos, grafo paralelo de 5 crates e estrutura de diretórios</b></summary>

| Linguagem / camada | Módulo principal | Responsabilidade |
|---|---|---|
| **Rust (núcleo compartilhado)** | `crates/ysp-core` | Modelo de canais, validação PID/data e URL HLS, ponte, concessão, URL EPG e transições de troca |
| **Rust (mpv desktop)** | `crates/ysp-desktop-mpv` | Ciclo de vida do mpv, Win32 JobObject, IPC por pipe nomeado e logs mascarados |
| **Rust (UI desktop)** | `crates/ysp-desktop-ui` | Templates de controles sobrepostos, gaveta EPG, monitoramento de cliques e diálogos de erro |
| **Rust (host desktop)** | `crates/ysp-desktop` | WebView2 oculto (`tao 0.37.3` + `wry 0.57.3`), scripts iniciais, IPC e tela cheia |
| **Rust (Android JNI)** | `crates/ysp-android-jni` | Exporta `libysp_core_android.so` (`jni 0.21`) para uso pelo Kotlin |
| **Kotlin (Android)** | `android/app/src/main/java` | Entradas celular/TV, auth WebView, serviço libmpv, D-pad, EPG, serviço em primeiro plano, início automático e Kiosk |
| **Swift (iOS)** | `ios/YspLive` | SwiftUI, WKWebView oculto, AVPlayer, EPG, recuperação em segundo plano (sem libmpv) |
| **JavaScript (ponte)** | `assets/auth_bridge.js` | Interceptação XHR/fetch, envio de HLS, pausa da mídia oficial e auxiliares de troca/fallback |

```mermaid
flowchart BT
    subgraph L0["L0: Núcleo multiplataforma (zero UI/WebView/JNI, ~1s .rmeta)"]
        CORE["ysp-core (channels.json / EPG / bridge / transition.rs)"]
    end

    subgraph L1["L1: Camadas paralelas do desktop"]
        MPV["ysp-desktop-mpv (zero wry/tao)"]
        UI["ysp-desktop-ui (zero mpv)"]
    end

    subgraph L2["L2: Artefatos por destino (default-members ignora Android JNI)"]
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

#### Estrutura de diretórios

```text
ysp-live/
├─ crates/
│  ├─ ysp-core/                 Núcleo compartilhado (DDD 4 camadas): canais, ponte, validação URL, EPG, transições e testes
│  ├─ ysp-desktop-mpv/          Infraestrutura desktop: gestão mpv, Win32 JobObject, IPC e logs mascarados
│  ├─ ysp-desktop-ui/           Interface desktop: templates de overlay, gaveta EPG, cliques e diálogos de erro
│  ├─ ysp-desktop/              Host Windows: WebView2 oculto (tao/wry), ponte de auth e orquestração
│  └─ ysp-android-jni/          Fachada JNI para Android (libysp_core_android.so)
├─ android/                     Host Kotlin Android celular/TV, variantes standard/kiosk
├─ ios/                         Cliente nativo SwiftUI + WKWebView + AVPlayer (XcodeGen e guia de sideload)
├─ assets/                      channels.json e auth_bridge.js
├─ docs/                        Arquitetura, fronteiras de linguagem, início automático, ponte, tamanhos, testes e conformidade
├─ scripts/                     Build, execução, download de libs nativas, testes de tela e verificações estáticas
├─ .github/workflows/           Workflow unificado de release (release.yml)
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
```

> Os arquivos `.so` em `android/app/src/main/jniLibs` são ignorados pelo `.gitignore`; após clonar, execute `scripts/fetch-android-natives.ps1`.

</details>

---

<a id="platforms"></a>

## 💻 Plataformas suportadas e artefatos

Baixe na [última Release](https://github.com/shuying-code/ysp-live/releases/latest) (inclui `SHA256SUMS.txt`):

| Plataforma | Arquitetura / entrada | Artefatos pré-compilados | Status atual |
|---|---|---|---|
| **Android celular / TV** | `arm64-v8a` / `armeabi-v7a` / `x86_64` | `ysp-live-android-{arm64,armv7,x86_64}.apk` (assinatura debug) | ✅ Verificado no celular; matriz TV pendente |
| **Android Kiosk** | `arm64-v8a` (com HOME alias) | `ysp-live-android-kiosk-arm64.apk` | 🧪 Variante opcional |
| **iPhone / iPad** | `arm64` (SwiftUI + AVPlayer) | `ysp-live-ios-unsigned.ipa` (não assinado, requer sideload) | ✅ Compila bem; teste parcial no iPhone Air |
| **Windows** | x64 (`ysp-desktop`) | `ysp-live-windows-x64-setup.exe` / `.zip` / `.exe` | ✅ 50/51 canais gratuitos testados |
| **macOS** | Universal (`arm64` + `x86_64`) | `ysp-live-macos-universal.dmg` / `.tar.gz` (ad-hoc) | 🧪 Empacotamento automático na CI |
| **Linux** | x64 (WebKit2GTK 4.1) | `ysp-live-linux-x64.AppImage` / `.deb` / `.tar.gz` | 🧪 Empacotamento automático na CI |

> No desktop, o `mpv` é opcional: caso não seja detectado (e `YSP_MPV` não esteja definido), o app volta automaticamente ao player WebView oficial embutido. APKs Android assinados com certificados debug diferentes não se instalam por cima um do outro; assinaturas iOS com Apple ID gratuito costumam expirar em 7 dias (veja [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md)).

---

<a id="quick-start"></a>

## 🚀 Início rápido

- **Android**: baixe e instale o APK da sua arquitetura. No celular toque para abrir a gaveta de canais; na TV use o D-pad para abrir a lista, cima/baixo para trocar de canal, direita para o EPG do dia e esquerda para voltar.
- **Desktop**: execute o instalador ou binário (aceita `--channel CCTV1`, `--pid <pid>`, `--list-channels`). Mova o mouse para exibir a gaveta esquerda, controles de janela e menu de qualidade; <kbd>Esc</kbd> recolhe e <kbd>Ctrl</kbd>+<kbd>Q</kbd> / <kbd>Cmd</kbd>+<kbd>Q</kbd> encerra.
- **iOS**: siga [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) ou assine e instale pelo Xcode.

<details>
<summary><b>🛠️ Expandir comandos de build a partir do código-fonte (Rust / Windows / Android / iOS / macOS / Linux)</b></summary>

Requer **Rust 1.85+** (`edition = "2021"`). Android requer JDK 17 + SDK/NDK `26.1.10909125`; iOS requer macOS + Xcode + XcodeGen.

```powershell
# 1. Testes do núcleo Rust e verificações estáticas
$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA 'ysp-live\cargo-target'
cargo test -p ysp-core
powershell -ExecutionPolicy Bypass -File .\scripts\check.ps1

# 2. Desktop Windows (YSP_MPV opcional)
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

# 5. Desktop macOS / Linux (no Ubuntu/Debian instale antes pacotes dev do GTK3 e WebKit2GTK 4.1)
cargo test --workspace --exclude ysp-android-jni
cargo build --release -p ysp-desktop
```

</details>

---

<a id="features"></a>

## 📖 Recursos

<details>
<summary><b>Expandir lista completa de recursos, variáveis de ambiente, logs e protocolo da ponte</b></summary>

#### Recursos principais

- **Catálogo multifonte**: 85 sementes integradas (40 CCTV, 24 satélite, 18 Guangdong Litchi TV, 3 Phoenix Show); exibe 72 canais gratuitos após filtrar VIPs.
- **Dois formatos Android**: celular `LAUNCHER` + `TextureView`, TV `LEANBACK_LAUNCHER` + `SurfaceView`; controles D-pad com recolhimento automático em 5 segundos.
- **EPG do dia e backup CCTV**: decodificação protobuf nativa com cache; os principais canais CCTV podem alternar para a página web CCTV após 10 s sem iniciar.
- **Reprodução em segundo plano**: serviço em primeiro plano `mediaPlayback` com notificação no Android, áudio em segundo plano no iOS e `activity-alias` HOME na variante `kiosk`.
- **UI multilíngue**: Android e iOS acompanham 10 idiomas do sistema (idioma por app no Android 13+).
- **Experiência no Windows**: mover o mouse revela canais/EPG à esquerda, botões de janela no canto superior direito e qualidade no canto inferior direito; transição em tela cheia; controles acompanham arraste da janela; 4 canais mpv nativos + 46 WebView2 oficiais.

#### Variáveis de ambiente e caminhos de log

| Variável | Escopo | Descrição |
|---|---|---|
| `YSP_MPV` | Windows desktop | Caminho absoluto para `mpv.exe` (desativa busca automática) |
| `LOCALAPPDATA` / `HOME` | Logs desktop | Windows: `%LOCALAPPDATA%\ysp-live\ysp-live.log`; macOS/Linux: `$HOME/ysp-live/ysp-live.log` |
| `CARGO_TARGET_DIR` | Build local | Recomendado: `%LOCALAPPDATA%\ysp-live\cargo-target` |
| `ANDROID_HOME` / `ANDROID_NDK_HOME` / `JAVA_HOME` | Build Android | Caminhos do Android SDK, NDK (`26.1.10909125`) e JDK 17 |

No Android / iOS, as URLs de reprodução ficam apenas na memória do processo e nunca são gravadas em SharedPreferences, notificações ou relatórios de travamento.

#### Protocolo da ponte (`assets/auth_bridge.js`)

| Direção | Mensagem / função | Descrição |
|---|---|---|
| Página → host | `bridge_ready` | Script injetado pronto |
| Página → host | `live_info` | `playurl` (HTTPS `.m3u8`), `defn`, `livepid`, `formats` e `backupurls` capturados |
| Página → host | `playing` / `buffering` / `video_progress` | Dimensões do vídeo, buffer e heartbeat de 2 s no iOS |
| Página → host | `playback_error` / `error` | Falha de reprodução ou erro de página (sem headers de auth nem URL completa) |
| Host → página | `window.__yspApplyLiveQuality(fn)` | Solicita troca de qualidade |
| Host → página | `window.__yspPlayBackupUrl(url)` / `window.__yspStopBackupPlayer()` | Inicia ou para o CDN de backup oficial `backurl_list` |

Especificação completa em [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md).

</details>

---

<a id="verification"></a>

## 🧪 Testes e limites

<details>
<summary><b>Expandir escopo verificado, limitações atuais e tamanhos de referência</b></summary>

- **Android**: validado no Redmi K30S Ultra (`M2007J3SC`, Android 12, arm64) em CCTV1/CCTV5, Beijing TV, Jiangsu TV, página alternativa CCTV1 e decodificação por hardware libmpv MediaCodec em Tianjin TV; matriz verificada em 13 viewports simulados.
- **iOS**: IPA não assinado gerado via Actions e instalado via Sideloadly no iPhone Air para retestes de 120 s em alguns canais.
- **Windows**: 50 de 51 canais gratuitos funcionam (46 WebView2 + 4 mpv nativo); CCTV10 retorna `code=12`.
- **Limitações atuais**: a allowlist nativa do Android inclui apenas Tianjin TV; alguns fluxos TS/H.264 geram artefatos na decodificação por software no desktop e retornam ao player oficial; Android TV / D-pad / Kiosk / 4K/8K/HDR/AVS3 / `MediaSession` precisam de mais testes; a página web alternativa da CCTV no iOS vem desativada por padrão.

| Artefato (2026-11-19 arm64) | Bytes | Aprox. |
|---|---:|---:|
| `standard` arm64 debug / release unsigned | 32,119,583 / 31,587,300 | 32,1 / 31,6 MB |
| `kiosk` arm64 debug | 32,120,410 | 32,1 MB |
| `standard` arm64 AAB | 15,203,349 | 15,2 MB |
| `standard` universal debug (arm64 + x86_64) | 68,120,196 | 68,1 MB |
| Rust JNI `libysp_core_android.so` arm64 | 574,208 | 0,57 MB |

</details>

---

<a id="faq"></a>

## ❓ Perguntas frequentes

<details>
<summary><b>Por que não capturar pacotes e fixar <code>cKey</code> / <code>token</code>?</b></summary>
Os parâmetros oficiais mudam com frequência e possuem verificações anti-abuso. Deixar o JS oficial se autenticar em um WebView oculto é mais estável e respeita o limite contra falsificação de assinaturas.
</details>

<details>
<summary><b>Por que o CCTV10 não reproduz?</b></summary>
A API oficial retorna `code=12` ("Sinal ao vivo suspenso a pedido do detentor dos direitos"). Trata-se de restrição na origem, não de falha do cliente.
</details>

<details>
<summary><b>Por que o APK debug do Android não instala por cima do anterior?</b></summary>
Certificados debug diferentes são incompatíveis. Desinstale a versão anterior antes de reinstalar; configure sua própria assinatura de release para distribuição formal.
</details>

<details>
<summary><b>Como instalar o IPA não assinado? E se o Windows não encontrar o mpv?</b></summary>
Assine e instale o IPA com Sideloadly, AltStore ou Xcode (veja [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md)). No Windows, adicione o mpv ao `PATH` ou defina `YSP_MPV`; sem ele, o app usa automaticamente o player WebView oficial.
</details>

---

<a id="compliance"></a>

## 🔐 Segurança e conformidade

- Não implementa descriptografia DRM, contorno de pagamento, remoção de anúncios, contorno geográfico ou falsificação de assinatura; URLs completas, tokens e cookies nunca são registrados ou persistidos.
- As bibliotecas nativas libmpv/FFmpeg embutidas no APK Android seguem GPL-3.0-or-later (a redistribuição exige cumprir tais obrigações); os pacotes iOS não incluem libmpv.
- Este projeto não detém direitos de distribuição de conteúdo. Obtenha autorização e revise as licenças e patentes do mpv/FFmpeg antes de uso comercial. Veja [docs/COMPLIANCE.md](docs/COMPLIANCE.md) e [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md).

<details>
<summary><b>📚 Expandir índice completo da documentação</b></summary>

| Arquivo | Conteúdo |
|---|---|
| [docs/LANGUAGE_AND_MODULES.md](docs/LANGUAGE_AND_MODULES.md) | Seleção de linguagens e módulos |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Arquitetura e fronteiras de execução |
| [docs/EXECUTION_PLAN.md](docs/EXECUTION_PLAN.md) | Plano de execução |
| [docs/ANDROID_AUTOSTART_AND_PRIORITY.md](docs/ANDROID_AUTOSTART_AND_PRIORITY.md) | Início automático e prioridade no Android |
| [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md) | Especificação do protocolo da ponte |
| [docs/PACKAGING_AND_SIZES.md](docs/PACKAGING_AND_SIZES.md) | Comparação de tamanhos de pacotes |
| [docs/TEST_PLAN.md](docs/TEST_PLAN.md) | Plano de testes |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | Guia de feedback |
| [docs/COMPLIANCE.md](docs/COMPLIANCE.md) | Conformidade e autorização de conteúdo |
| [docs/FEASIBILITY_AND_SIZES.md](docs/FEASIBILITY_AND_SIZES.md) | Viabilidade, plataformas e tamanhos |
| [docs/LIBMPV_ANDROID.md](docs/LIBMPV_ANDROID.md) | Implementação e tamanho do libmpv no Android |
| [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | Licenças de terceiros e limites de distribuição |
| [ios/README.md](ios/README.md) · [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Compilação iOS e sideload no Windows |

</details>

---

<a id="community"></a>

## 🤝 Contribuições e feedback

Antes de enviar uma issue, leia o [Guia de feedback](docs/FEEDBACK.md) e remova URLs HLS completas, tokens, cookies, Apple ID e identificadores de dispositivo.

- 🐞 [Bug / problema de reprodução](https://github.com/shuying-code/ysp-live/issues/new?template=bug_report.yml) · 💡 [Sugestão de recurso](https://github.com/shuying-code/ysp-live/issues/new?template=feature_request.yml) · ❓ [Dúvida](https://github.com/shuying-code/ysp-live/issues/new?template=question.yml) · 🔐 [Relatar vulnerabilidade](https://github.com/shuying-code/ysp-live/security/advisories/new)
- 📜 [Changelog](CHANGELOG.md) · 🤝 [Contribuir](CONTRIBUTING.md) · 🔐 [Política de segurança](SECURITY.md) · ⚖️ [Código de conduta](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 Contribuidores e tendências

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
  <p>⭐ Se o <b>YSP Live</b> foi útil para você, deixe uma Star para apoiar o desenvolvimento open source!</p>
  <p>
    <a href="https://github.com/shuying-code/ysp-live/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/ysp-live/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">Mais projetos (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ Voltar ao topo</a>)</p>
