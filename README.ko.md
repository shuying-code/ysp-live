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
