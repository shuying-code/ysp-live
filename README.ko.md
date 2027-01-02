# YSP Live

<p align="center">🌐 <b>语言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

<p align="center">
  <img src="ios/YspLive/Assets.xcassets/AppIcon.appiconset/AppIcon-1024.png" width="112" alt="YSP Live">
</p>

<p align="center">
  <b>Android TV · Android 휴대폰 · iPhone / iPad · Windows 라이브 클라이언트</b><br>
  숨김 WebView로 공식 인증을 처리하고, 검증된 스트림은 네이티브 플레이어로 재생하며, 그 외에는 공식 플레이어로 폴백합니다.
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

> **컴플라이언스 안내**: 이 프로젝트는 기술적 연동만 제공하며 DRM 우회나 콘텐츠 재배포 권한을 포함하지 않습니다.

---

## ysp-live를 선택하는 이유

- **공식 인증 비위조**: 숨김 WebView에서 공식 JS가 직접 `cKey`, `signature`, `token`, `ysign`을 생성합니다.
- **네이티브 재생 + 공식 폴백**: libmpv / AVPlayer / mpv와 공식 웹 플레이어를 조합합니다.
- **명확한 다중 언어 구조**: Kotlin/Swift(플랫폼), Rust(5-crate 공통 코어), JS(브리지).
- **민감 데이터 최소화**: 전체 URL, token, Cookie는 로그/저장소에 기록하지 않습니다.

---

## 기능 및 플랫폼

- 64개 채널 시드(VIP 제외 51개 무료 채널), 당일 EPG, D-pad, 백그라운드 재생, 10개 언어 지원.
- **Android 휴대폰** (✅ Redmi K30S Ultra), **Android TV** (🧪), **Android Kiosk** (🧪), **iPhone / iPad** (✅ CI / iPhone Air 일부), **Windows x64** (🧪 50/51 무료 채널, CCTV10은 `code=12` 저작권 제한).

---

## 기술 스택 및 프로젝트 구조

**5-Crate 병렬 Cargo Workspace & DDD 4계층**: `ysp-core`, `ysp-desktop-mpv`, `ysp-desktop-ui`, `ysp-desktop`, `ysp-android-jni`, `android/`, `ios/`, `assets/`, `docs/`, `scripts/`, `.github/workflows/release.yml`.

### 왜 Crate 단위로 나누는가 — Cargo Workspace 멀티 Crate 병렬 빌드

Cargo의 병렬 실행 및 증분 캐시 단위는 개별 `.rs` 파일이 아닌 **Crate**입니다. 단일 Crate에서는 프런트엔드 검사가 단일 스레드로 실행되고 한 곳만 수정해도 Crate 전체가 재빌드됩니다. 넓고 평탄한 DAG 형태의 **Cargo Workspace**에서는 상위 Crate가 `.rmeta` 메타데이터를 출력하는 즉시(LLVM 코드 생성을 기다리지 않고) 하위 Crate들이 병렬 컴파일됩니다. 여기에 `default-members`, `[target.'cfg(...)'.dependencies]`, 단계별 프로필(`[profile.dev]`의 `debug = "line-tables-only"` 및 의존성 `opt-level = 1`, `[profile.release-fast]`, `[profile.release]`의 `lto = "thin"` / thin LTO)을 결합해 가장 높은 빌드 효율을 얻습니다.

기존 3-Crate 구조에서는 Rust 코드의 약 81%가 `ysp-desktop`에 몰려 있었고(62 KB `webview_bridge.rs`가 `mpv` IPC, Win32 오버레이 UI, `wry`/`tao` WebView2를 강결합), `default-members` 부재로 데스크톱 빌드 시 Android용 `ysp-android-jni` `cdylib`까지 불필요하게 컴파일되었습니다. 현재 5-Crate 분할(`default-members = ["crates/ysp-core", "crates/ysp-desktop"]`):

```mermaid
flowchart BT
    subgraph L0["L0: 크로스 플랫폼 코어 (UI/WebView/JNI 제로, ~1s .rmeta)"]
        CORE["ysp-core<br/>channels.json / EPG / bridge / transition.rs"]
    end

    subgraph L1["L1: 데스크톱 이중 트랙 직교 병렬 계층"]
        MPV["ysp-desktop-mpv<br/>mpv / JobObject / pipe IPC (wry/tao 제로)"]
        UI["ysp-desktop-ui<br/>드로어 / 편성표 / 컨트롤 / 클릭스루 (mpv 제로)"]
    end

    subgraph L2["L2: 타깃별 산출물 (default-members로 Android JNI 생략)"]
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

| 계층 / Crate | 분리된 무거운 의존성 / 디커플링 경계 | 직접적 이점 |
|---|---|---|
| `crates/ysp-core` | 채널 시드, EPG 파싱, 브리지 프로토콜/URL 검증, 채널 전환 상태 머신 `transition.rs` (UI / WebView / JNI 의존성 제로) | 약 1초 만에 `.rmeta`를 출력하며 데스크톱·Android 공용 구동 |
| `crates/ysp-desktop-mpv` | `mpv` 프로세스 수명주기, Win32 JobObject, 네임드 파이프 JSON IPC, 마스킹 로깅 분리 (`wry` / `tao` / `ureq` 제로) | `ysp-desktop-ui`와 병렬 컴파일 가능 |
| `crates/ysp-desktop-ui` | 오버레이 컨트롤, 채널 드로어, EPG 가이드, 클릭스루 및 오류 대화상자 분리 (`mpv` 의존성 제로) | `ysp-desktop-mpv`와 병렬 컴파일 가능 |
| `crates/ysp-desktop` (bin: `ysp-desktop`) | `ysp-desktop-mpv`와 `ysp-desktop-ui`를 조율하는 얇은 숨김 WebView2(`tao`/`wry`) 인증 브리지 호스트 | 무거운 WebView2 호스트를 축소해 재링크 비용 절감 |
| `crates/ysp-android-jni` (cdylib: `ysp_core_android` → `libysp_core_android.so`) | 독립 Android `NativeCore` JNI 파사드 `cdylib` | `default-members`로 데스크톱 빌드에서 건너뛰며 `build-android-rust.ps1`, `build-desktop.ps1`, `check.ps1`, Gradle 무변경 호환 |

**증분 및 크로스 플랫폼 빌드 이점**:
- 오버레이 UI(`ysp-desktop-ui`) 수정 시 `mpv` IPC나 WebView2 바인딩을 재컴파일하지 않습니다.
- `cargo test -p ysp-core` / `cargo test -p ysp-desktop-mpv`가 헤드리스 환경에서 약 1초 만에 실행됩니다.
- 데스크톱 `default-members` 설정으로 Android JNI `cdylib`(`ysp-android-jni`) 빌드를 건너뜁니다.

---

## 빌드 및 배포

```powershell
cargo test -p ysp-core
cargo build --release -p ysp-desktop
```

- **Releases**: <https://github.com/shuying-code/ysp-live/releases/latest> (`ysp-live-android-arm64.apk`, `ysp-live-android-armv7.apk`, `ysp-live-ios-unsigned.ipa`, `SHA256SUMS.txt`).
- **통합 워크플로우**: `.github/workflows/release.yml` (`Release Build`).
- 환경 변수: `YSP_MPV`, `LOCALAPPDATA`/`HOME`, `CARGO_TARGET_DIR`, `ANDROID_HOME`/`ANDROID_NDK_HOME`/`JAVA_HOME`.
- Windows 로그: `%LOCALAPPDATA%\ysp-live\ysp-live.log`.
- 브리지 프로토콜: [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md).

---

## FAQ / 피드백 / 업데이트 요약

- iOS 사이드로드: [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md).
- 피드백: [docs/FEEDBACK.md](docs/FEEDBACK.md), 보안 보고: [SECURITY.md](SECURITY.md).
- **5-Crate 병렬 아키텍처(v0.2.0)**, 통합 `release.yml`, 전체 Rust 소스 중국어 주석 및 10개 언어 README. 상세: [CHANGELOG.md](CHANGELOG.md).

---

## 문서

| 파일 | 내용 |
|---|---|
| [docs/LANGUAGE_AND_MODULES.md](docs/LANGUAGE_AND_MODULES.md) | 언어 및 모듈 경계 |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | 아키텍처 |
| [docs/EXECUTION_PLAN.md](docs/EXECUTION_PLAN.md) | 실행 계획 |
| [docs/ANDROID_AUTOSTART_AND_PRIORITY.md](docs/ANDROID_AUTOSTART_AND_PRIORITY.md) | Android 자동 시작 |
| [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md) | 브리지 프로토콜 |
| [docs/PACKAGING_AND_SIZES.md](docs/PACKAGING_AND_SIZES.md) | 패키지 크기 비교 |
| [docs/TEST_PLAN.md](docs/TEST_PLAN.md) | 테스트 계획 |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | 피드백 가이드 |
| [docs/COMPLIANCE.md](docs/COMPLIANCE.md) | 컴플라이언스 |
| [docs/FEASIBILITY_AND_SIZES.md](docs/FEASIBILITY_AND_SIZES.md) | 타당성 분석 |
| [docs/LIBMPV_ANDROID.md](docs/LIBMPV_ANDROID.md) | Android libmpv |
| [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | 서드파티 고지 |
| [ios/README.md](ios/README.md) | iOS 빌드 |
| [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Windows 사이드로드 |
| [CHANGELOG.md](CHANGELOG.md) | 변경 이력 |
| [CONTRIBUTING.md](CONTRIBUTING.md) | 기여 가이드 |
| [SECURITY.md](SECURITY.md) | 보안 정책 |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | 행동 강령 |

---

## 라이선스

코드: [MIT License](LICENSE). 상세: [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) / [docs/COMPLIANCE.md](docs/COMPLIANCE.md).

© 2026 shuying-code
