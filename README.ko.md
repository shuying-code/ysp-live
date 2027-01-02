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

  <p><b>Android TV · Android 스마트폰 · iPhone / iPad · Windows · macOS · Linux 라이브 TV 클라이언트</b><br />
  숨겨진 WebView로 공식 인증을 처리하고, 검증된 스트림은 네이티브 플레이어로 재생하며, 공식 웹 플레이어로 매끄럽게 폴백합니다.</p>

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
    <a href="#highlights"><b>핵심 특징</b></a> ·
    <a href="#architecture"><b>아키텍처</b></a> ·
    <a href="#platforms"><b>지원 플랫폼</b></a> ·
    <a href="#quick-start"><b>빠른 시작</b></a> ·
    <a href="#features"><b>상세 기능</b></a> ·
    <a href="#verification"><b>검증 및 제한</b></a> ·
    <a href="#faq"><b>FAQ</b></a> ·
    <a href="#compliance"><b>보안 및 규정 준수</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/ysp-live/releases/latest">📥 최신 버전 다운로드</a> ·
    <a href="https://github.com/shuying-code/ysp-live/issues/new?template=bug_report.yml">🐛 문제 신고</a> ·
    <a href="docs/LANGUAGE_AND_MODULES.md">📖 모듈 설계</a> ·
    <a href="CHANGELOG.md">📜 변경 로그</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 목차</kbd></summary>
  <ul>
  <li><a href="#highlights">핵심 특징</a></li>
  <li><a href="#architecture">아키텍처</a></li>
  <li><a href="#platforms">지원 플랫폼</a></li>
  <li><a href="#quick-start">빠른 시작</a></li>
  <li><a href="#features">상세 기능</a></li>
  <li><a href="#verification">검증 및 제한</a></li>
  <li><a href="#faq">FAQ</a></li>
  <li><a href="#compliance">보안 및 규정 준수</a></li>
  <li><a href="#contributors-trends">기여자 및 트렌드</a></li>
  </ul>
</details>

---

> [!NOTE]
> **실제 테스트 현황 (2026-11-22 / 2026-11-28)**  
> - **Android**: Redmi K30S Ultra (Android 12 / arm64)에서 실기기 재생, 채널 전환, EPG, CCTV 대체 페이지 및 네이티브 libmpv 검증 완료. Android TV, Kiosk, 4K/8K/HDR/AVS3 및 전체 채널은 추가 검증이 필요합니다.  
> - **iOS**: GitHub Actions로 미서명 IPA를 빌드했으며 iPhone Air에서 일부 채널을 검증했습니다.  
> - **Windows**: 무료 51개 채널 중 **50/51** 검증 통과 (네이티브 mpv 4개 + 공식 WebView2 46개; CCTV10은 상위 저작권 제한으로 `code=12` 반환).

> [!IMPORTANT]
> **규정 준수 안내**  
> 본 프로젝트는 플레이어와 공식 웹페이지 간의 기술적 연동만 제공하며, **콘텐츠 소스를 제공하거나 DRM·유료·멤버십·지역 제한을 우회하지 않습니다**. 또한 CCTV, Yangshipin 또는 위성 방송사의 재배포 권한을 보유하고 있지 않습니다. 공개 배포 또는 상업적 사용 전 적절한 권한을 확보하고 서드파티 라이선스를 검토하세요.

---

<a id="highlights"></a>

## ✨ 핵심 특징

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🔑 공식 인증 위조 없음</h3>
      <p>숨겨진 WebView로 공식 페이지를 불러와 <code>cKey</code>, <code>signature</code>, <code>token</code>, <code>ysign</code> 등 자주 바뀌는 인증 로직을 공식 JavaScript가 직접 처리하도록 하여 리버스 엔지니어링과 하드코딩을 피합니다.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🎬 네이티브 재생 + 공식 폴백 듀얼 트랙</h3>
      <p>검증된 채널은 HLS 스트림을 <b>libmpv</b>(Android) / <b>AVPlayer</b>(iOS) / <b>mpv</b>(데스크톱)로 전달하고, 나머지는 공식 페이지 내 플레이어로 부드럽게 폴백하여 성능과 호환성을 모두 챙깁니다.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>📺 85개 시드 / 72개 무료 채널</h3>
      <p>CCTV 40개, 위성 채널 24개, 광둥 리치TV 18개, 피닉스쇼 3개를 내장합니다. VIP를 제외한 72개 무료 채널을 표시하며 당일 EPG(protobuf 파싱)와 CCTV 백업 경로를 지원합니다.</p>
    </td>
    <td width="50%" valign="top">
      <h3>🌍 멀티 플랫폼 네이티브 + 10개 언어 UI</h3>
      <p>Android 스마트폰/TV 듀얼 형태(D-pad 리모컨 서랍, 선택적 Kiosk), SwiftUI 네이티브 iOS, 프레임 없는 데스크톱 클라이언트(Windows / macOS / Linux)를 제공하며 UI가 10개 시스템 언어를 자동 추적합니다.</p>
    </td>
  </tr>
</table>

---

<a id="architecture"></a>

## 🏗️ 아키텍처

**의도된 다중 언어 아키텍처**: 플랫폼 API는 Kotlin / Swift, 공통 규칙과 검증은 Rust(5-Crate 워크스페이스), 페이지 내 인터셉션은 프레임워크 없는 JavaScript가 담당합니다.

```mermaid
flowchart TB
    JS["공식 웹 JS (assets/auth_bridge.js)"] -->|"JSON 브리지 메시지 (HLS / 화질 / 상태)"| CORE["crates/ysp-core (공통 코어 · 검증 / EPG / 상태 머신)"]
    CORE --> JNI["crates/ysp-android-jni (libysp_core_android.so)"]
    CORE --> MPV["crates/ysp-desktop-mpv (mpv / JobObject / 파이프 IPC)"]
    CORE --> UI["crates/ysp-desktop-ui (오버레이 컨트롤 / EPG 서랍)"]
    JNI --> AND["Kotlin: Android 폰 / TV (WebView + libmpv)"]
    MPV --> DESK["crates/ysp-desktop (WebView2 / 데스크톱 호스트)"]
    UI --> DESK
    JS -.->|"동일 프로토콜"| IOS["SwiftUI: iOS (WKWebView + AVPlayer)"]
```

**인증 및 재생 데이터 흐름**

```mermaid
flowchart LR
    Pick["채널 선택"] --> Pause["pid 저장 후 이전 플레이어 일시정지"]
    Pause --> WV["숨겨진 WebView로 공식 페이지 로드"]
    WV --> XHR["/v1/player/get_live_info 가로채기"]
    XHR --> Check["Rust / Kotlin / Swift에서 HTTPS / host / .m3u8 검증"]
    Check -->|"검증된 네이티브 채널"| Native["libmpv / AVPlayer / mpv 네이티브 재생"]
    Check -->|"기타 또는 알려진 스트림 오류"| Fallback["공식 WebView 플레이어 폴백"]
```

**핵심 보안 제약**: `cKey`/`token`/`ysign` 하드코딩 금지; `blob:` URL을 네이티브 플레이어로 전달 금지; 네이티브 안정화 후 오디오 트랙 1개만 유지; 탐색 허용 목록을 `yangshipin.cn`, `cctv.com`, `cctv.cn`, `cntv.cn` 및 하위 도메인으로 제한; 전체 재생 URL / token / 쿠키는 로그·알림·영구 저장소에 기록하지 않습니다.

<details>
<summary><b>🧩 언어/모듈 역할, 5-Crate 병렬 빌드 그래프 및 디렉터리 구조 펼치기</b></summary>

| 언어 / 계층 | 주요 모듈 | 담당 기능 |
|---|---|---|
| **Rust (공통 코어)** | `crates/ysp-core` | 채널 모델, PID/날짜 검증, HLS URL 검증, 브리지 메시지 파싱, 리스, EPG URL, 전환 상태 |
| **Rust (데스크톱 mpv)** | `crates/ysp-desktop-mpv` | mpv 프로세스 수명 주기, Win32 JobObject, 명명된 파이프 IPC 및 마스킹 로그 |
| **Rust (데스크톱 UI)** | `crates/ysp-desktop-ui` | 오버레이 컨트롤 템플릿, EPG 서랍, 클릭 모니터링, 오류 대화상자 |
| **Rust (데스크톱 호스트)** | `crates/ysp-desktop` | 숨겨진 WebView2(`tao 0.37.3` + `wry 0.57.3`), 초기화 스크립트, IPC 및 전체 화면 재생 |
| **Rust (Android JNI)** | `crates/ysp-android-jni` | Kotlin 호출용 `libysp_core_android.so`(`jni 0.21`) 내보내기 |
| **Kotlin (Android)** | `android/app/src/main/java` | 폰/TV 듀얼 진입점, WebView 인증, libmpv 서비스, D-pad, EPG, 포그라운드 서비스, 자동 시작, Kiosk |
| **Swift (iOS)** | `ios/YspLive` | SwiftUI, 숨겨진 WKWebView, AVPlayer, EPG, 백그라운드 복구 (libmpv 미포함) |
| **JavaScript (브리지)** | `assets/auth_bridge.js` | XHR/fetch 가로채기, HLS 전달, 공식 미디어 정지, 전환/백업 보조 함수 (무프레임워크) |

```mermaid
flowchart BT
    subgraph L0["L0: 크로스 플랫폼 코어 (UI/WebView/JNI 없음, 약 1초 .rmeta 생성)"]
        CORE["ysp-core (channels.json / EPG / bridge / transition.rs)"]
    end

    subgraph L1["L1: 데스크톱 병렬 레이어"]
        MPV["ysp-desktop-mpv (wry/tao 없음)"]
        UI["ysp-desktop-ui (mpv 없음)"]
    end

    subgraph L2["L2: 타깃별 산출물 (default-members는 Android JNI 제외)"]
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

#### 디렉터리 구조

```text
ysp-live/
├─ crates/
│  ├─ ysp-core/                 공통 코어(DDD 4계층): 채널 모델, 브리지 규약, URL 검증, EPG, 전환 상태 및 단위 테스트
│  ├─ ysp-desktop-mpv/          데스크톱 인프라: mpv 프로세스 관리, Win32 JobObject, 명명된 파이프 IPC 및 마스킹 로그
│  ├─ ysp-desktop-ui/           데스크톱 UI: 오버레이 컨트롤 템플릿, EPG 서랍, 클릭 모니터링 및 오류 대화상자
│  ├─ ysp-desktop/              Windows 데스크톱 호스트: 숨겨진 WebView2(tao/wry) 인증 브리지 및 재생 오케스트레이션
│  └─ ysp-android-jni/          Android JNI 퍼사드(libysp_core_android.so)
├─ android/                     Kotlin Android 폰/TV 호스트, standard/kiosk 듀얼 변형
├─ ios/                         SwiftUI + WKWebView + AVPlayer 네이티브 진입점 (XcodeGen 설정 및 사이드로딩 문서 포함)
├─ assets/                      channels.json 및 auth_bridge.js
├─ docs/                        아키텍처, 언어 경계, 자동 시작, 브리지 규약, 크기, 테스트, 규정 준수 및 피드백
├─ scripts/                     빌드, 실행, 네이티브 라이브러리 다운로드, 디스플레이 매트릭스 테스트 및 정적 검사
├─ .github/workflows/           통합 릴리스 워크플로(release.yml)
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
```

> `android/app/src/main/jniLibs`의 `.so` 파일은 기본적으로 `.gitignore`에 포함되므로 클론 후 `scripts/fetch-android-natives.ps1`을 실행하세요.

</details>

---

<a id="platforms"></a>

## 💻 지원 플랫폼 및 배포 파일

[최신 Release](https://github.com/shuying-code/ysp-live/releases/latest)에서 다운로드하세요 (`SHA256SUMS.txt` 포함):

| 플랫폼 | 아키텍처 / 진입점 | 사전 빌드 산출물 | 현재 상태 |
|---|---|---|---|
| **Android 폰 / TV** | `arm64-v8a` / `armeabi-v7a` / `x86_64` | `ysp-live-android-{arm64,armv7,x86_64}.apk` (디버그 서명) | ✅ 폰 실기기 검증 완료 / TV 매트릭스 예정 |
| **Android Kiosk** | `arm64-v8a` (HOME alias 포함) | `ysp-live-android-kiosk-arm64.apk` | 🧪 선택 변형 |
| **iPhone / iPad** | `arm64` (SwiftUI + AVPlayer) | `ysp-live-ios-unsigned.ipa` (미서명, 자체 서명 사이드로딩) | ✅ 빌드 가능 / iPhone Air 일부 검증 |
| **Windows** | x64 (`ysp-desktop`) | `ysp-live-windows-x64-setup.exe` / `.zip` / `.exe` | ✅ 무료 50/51 채널 검증 통과 |
| **macOS** | Universal (`arm64` + `x86_64`) | `ysp-live-macos-universal.dmg` / `.tar.gz` (ad-hoc) | 🧪 CI 자동 패키징 |
| **Linux** | x64 (WebKit2GTK 4.1) | `ysp-live-linux-x64.AppImage` / `.deb` / `.tar.gz` | 🧪 CI 자동 패키징 |

> 데스크톱 `mpv`는 선택 사항이며 감지되지 않으면(그리고 `YSP_MPV`가 미설정이면) 내장 공식 WebView 플레이어로 자동 폴백합니다. 서로 다른 디버그 서명의 Android APK는 덮어쓰기 설치가 불가능하며, 무료 Apple ID의 iOS 서명은 보통 7일 후 만료됩니다([ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) 참조).

---

<a id="quick-start"></a>

## 🚀 빠른 시작

- **Android**: 아키텍처에 맞는 APK를 다운로드해 사이드로딩합니다. 스마트폰은 탭하여 채널 서랍을 열고, TV는 리모컨 방향키로 목록 열기, 위/아래로 채널 전환, 오른쪽으로 당일 EPG, 왼쪽으로 뒤로 가기를 사용합니다.
- **데스크톱**: 설치 프로그램 또는 실행 파일을 시작합니다(`--channel CCTV1`, `--pid <pid>`, `--list-channels` 지원). 마우스를 움직여 왼쪽 서랍·창 제어·화질 메뉴를 호출하고 <kbd>Esc</kbd>로 닫거나 <kbd>Ctrl</kbd>+<kbd>Q</kbd> / <kbd>Cmd</kbd>+<kbd>Q</kbd>로 종료합니다.
- **iOS**: [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) 또는 Xcode로 서명하여 설치합니다.

<details>
<summary><b>🛠️ 소스 빌드 명령어 펼치기 (Rust / Windows / Android / iOS / macOS / Linux)</b></summary>

**Rust 1.85+**(`edition = "2021"`)가 필요하며 Android는 JDK 17 + SDK/NDK `26.1.10909125`, iOS는 macOS + Xcode + XcodeGen이 필요합니다.

```powershell
# 1. Rust 코어 테스트 및 정적 검사
$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA 'ysp-live\cargo-target'
cargo test -p ysp-core
powershell -ExecutionPolicy Bypass -File .\scripts\check.ps1

# 2. Windows 데스크톱 (선택 사항: YSP_MPV 지정)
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

# 5. macOS / Linux 데스크톱 (Ubuntu/Debian은 GTK3 및 WebKit2GTK 4.1 개발 패키지 사전 설치 필요)
cargo test --workspace --exclude ysp-android-jni
cargo build --release -p ysp-desktop
```

</details>

---

<a id="features"></a>

## 📖 상세 기능

<details>
<summary><b>전체 기능, 환경 변수, 로그 경로 및 브리지 프로토콜 규약 펼치기</b></summary>

#### 핵심 기능 목록

- **다중 소스 라이브 목록**: 85개 시드(CCTV 40, 위성 24, 광둥 리치TV 18, 피닉스쇼 3)를 내장하고 VIP/유료 항목 필터 후 72개 무료 채널을 표시.
- **Android 듀얼 형태**: 스마트폰 `LAUNCHER` + `TextureView`, TV `LEANBACK_LAUNCHER` + `SurfaceView`; D-pad 제어 및 5초 자동 숨김.
- **당일 EPG 및 CCTV 백업 경로**: protobuf 네이티브 파싱 및 캐싱; 주요 CCTV는 10초 내 재생 실패 시 CCTV 웹 라이브 페이지로 전환 가능.
- **백그라운드 재생**: Android `mediaPlayback` 포그라운드 서비스 + 미디어 알림, iOS 백그라운드 오디오 모드, `kiosk` 변형의 HOME activity-alias.
- **다국어 UI**: Android와 iOS에서 10개 시스템 언어 자동 지원(Android 13+ 앱별 언어 지원).
- **Windows 상호작용 및 정책**: 마우스 이동 시 왼쪽 채널/EPG, 우측 상단 창 제어, 우측 하단 화질 메뉴 표시; 전환 전체 화면 오버레이; 창 드래그 시 컨트롤 실시간 추적; 네이티브 mpv 4개 + 공식 WebView2 46개.

#### 주요 환경 변수 및 로그 경로

| 변수 | 적용 범위 | 설명 |
|---|---|---|
| `YSP_MPV` | Windows 데스크톱 | `mpv.exe` 절대 경로 지정 (설정 시 자동 검색 중지) |
| `LOCALAPPDATA` / `HOME` | 데스크톱 로그 | Windows: `%LOCALAPPDATA%\ysp-live\ysp-live.log` / macOS·Linux: `$HOME/ysp-live/ysp-live.log` |
| `CARGO_TARGET_DIR` | 로컬 빌드 | `%LOCALAPPDATA%\ysp-live\cargo-target` 권장 |
| `ANDROID_HOME` / `ANDROID_NDK_HOME` / `JAVA_HOME` | Android 빌드 | Android SDK, NDK(`26.1.10909125`), JDK 17 경로 |

Android / iOS에서 재생 URL은 프로세스 메모리에만 유지되며 SharedPreferences, 알림 또는 크래시 리포트에 저장되지 않습니다.

#### 브리지 프로토콜 (`assets/auth_bridge.js`)

| 방향 | 메시지 / 함수 | 설명 |
|---|---|---|
| 페이지 → 호스트 | `bridge_ready` | 주입 스크립트 준비 완료 |
| 페이지 → 호스트 | `live_info` | 캡처한 `playurl`(HTTPS `.m3u8`), `defn`, `livepid`, `formats`, `backupurls` |
| 페이지 → 호스트 | `playing` / `buffering` / `video_progress` | 영상 크기, 버퍼링 상태 및 iOS 2초 하트비트 |
| 페이지 → 호스트 | `playback_error` / `error` | 재생 실패 또는 페이지 오류 알림 (인증 헤더 및 전체 URL 제외) |
| 호스트 → 페이지 | `window.__yspApplyLiveQuality(fn)` | 화질 전환 요청 |
| 호스트 → 페이지 | `window.__yspPlayBackupUrl(url)` / `window.__yspStopBackupPlayer()` | 공식 `backurl_list` 백업 CDN 재생 시작/중지 |

전체 규약은 [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md)를 참고하세요.

</details>

---

<a id="verification"></a>

## 🧪 검증 및 제한

<details>
<summary><b>검증 범위, 현재 제한 사항 및 빌드 크기 참고 펼치기</b></summary>

- **Android**: Redmi K30S Ultra(`M2007J3SC`, Android 12, arm64)에서 CCTV1/CCTV5, 베이징 위성, 장쑤 위성 공식 재생, CCTV1 백업 페이지 및 톈진 위성 libmpv MediaCodec 하드웨어 디코딩 검증 완료; 13개 모의 뷰포트 디스플레이 매트릭스 확인.
- **iOS**: Actions로 미서명 IPA를 빌드하고 Sideloadly로 iPhone Air에 설치해 일부 채널 120초 재생 재검증 완료.
- **Windows**: 무료 51개 중 50개 재생 가능(공식 WebView2 46 + 네이티브 mpv 4); CCTV10은 상위 저작권 제한으로 `code=12`.
- **현재 제한**: Android 네이티브 허용 목록은 현재 톈진 위성만 포함; 일부 상위 TS/H.264 스트림은 데스크톱 SW 디코딩 시 화면 깨짐이 발생해 공식 플레이어로 폴백; Android TV / D-pad / Kiosk / 4K/8K/HDR/AVS3 / `MediaSession`은 추가 검증 필요; iOS CCTV 백업 웹페이지는 기본 비활성화.

| 산출물 (2026-11-19 arm64) | 바이트 | 약 |
|---|---:|---:|
| `standard` arm64 debug / release unsigned | 32,119,583 / 31,587,300 | 32.1 / 31.6 MB |
| `kiosk` arm64 debug | 32,120,410 | 32.1 MB |
| `standard` arm64 AAB | 15,203,349 | 15.2 MB |
| `standard` universal debug (arm64 + x86_64) | 68,120,196 | 68.1 MB |
| Rust JNI `libysp_core_android.so` arm64 | 574,208 | 0.57 MB |

</details>

---

<a id="faq"></a>

## ❓ 자주 묻는 질문

<details>
<summary><b>왜 패킷을 캡처해 <code>cKey</code> / <code>token</code>을 하드코딩하지 않나요?</b></summary>
공식 인증 파라미터는 수시로 변경되며 안티어뷰징 검사가 존재합니다. 숨겨진 WebView에서 공식 JS가 직접 인증하게 두는 것이 훨씬 안정적이며 서명 위조 금지 원칙에도 부합합니다.
</details>

<details>
<summary><b>왜 CCTV10이 재생되지 않나요?</b></summary>
공식 API가 `code=12`("저작권자의 요청으로 라이브 신호 제공 일시 중지")를 반환하는 상위 저작권 제한이며 클라이언트 오류가 아닙니다.
</details>

<details>
<summary><b>왜 Android 디버그 서명 APK는 덮어쓰기 설치가 안 되나요?</b></summary>
서로 다른 디버그 인증서는 호환되지 않습니다. 기존 앱을 제거한 뒤 다시 설치하거나 공식 배포 시 별도의 릴리스 서명을 설정하세요.
</details>

<details>
<summary><b>iOS 미서명 IPA 설치 방법과 Windows에서 mpv를 찾을 수 없다는 경고 해결법은?</b></summary>
iOS는 Sideloadly, AltStore 또는 Xcode로 서명해 설치하세요([ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) 참조). Windows는 mpv를 `PATH`에 추가하거나 `YSP_MPV`를 설정할 수 있으며 미설치 시에도 공식 WebView 플레이어로 자동 폴백합니다.
</details>

---

<a id="compliance"></a>

## 🔐 보안 및 규정 준수

- DRM 복호화, 유료 우회, 광고 제거, 지역 우회 및 서명 위조를 구현하지 않으며 전체 URL, token, 쿠키는 저장하거나 로그에 남기지 않습니다.
- Android APK에 포함된 libmpv/FFmpeg는 GPL-3.0-or-later 빌드입니다(배포 시 라이선스 의무 준수 필요). iOS 패키지에는 libmpv가 포함되지 않습니다.
- 본 프로젝트는 방송 콘텐츠 배포 권한을 보유하지 않습니다. 상업적 배포 전에 권한을 확보하고 mpv/FFmpeg 라이선스 및 특허를 검토하세요. [docs/COMPLIANCE.md](docs/COMPLIANCE.md) 및 [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md)를 참고하세요.

<details>
<summary><b>📚 전체 문서 목차 펼치기</b></summary>

| 파일 | 내용 |
|---|---|
| [docs/LANGUAGE_AND_MODULES.md](docs/LANGUAGE_AND_MODULES.md) | 언어 및 모듈 선정 |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | 아키텍처 및 실행 경계 |
| [docs/EXECUTION_PLAN.md](docs/EXECUTION_PLAN.md) | 실행 계획 |
| [docs/ANDROID_AUTOSTART_AND_PRIORITY.md](docs/ANDROID_AUTOSTART_AND_PRIORITY.md) | Android 자동 시작 및 우선순위 처리 |
| [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md) | 브리지 프로토콜 규약 |
| [docs/PACKAGING_AND_SIZES.md](docs/PACKAGING_AND_SIZES.md) | 패키징 크기 비교 |
| [docs/TEST_PLAN.md](docs/TEST_PLAN.md) | 테스트 계획 |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | 피드백 가이드 |
| [docs/COMPLIANCE.md](docs/COMPLIANCE.md) | 규정 준수 및 콘텐츠 권한 |
| [docs/FEASIBILITY_AND_SIZES.md](docs/FEASIBILITY_AND_SIZES.md) | 타당성, 플랫폼 선택 및 크기 전략 |
| [docs/LIBMPV_ANDROID.md](docs/LIBMPV_ANDROID.md) | Android libmpv 구현 및 크기 |
| [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | 서드파티 라이선스 및 배포 경계 |
| [ios/README.md](ios/README.md) · [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | iOS 빌드 및 Windows 사이드로딩 가이드 |

</details>

---

<a id="community"></a>

## 🤝 기여 및 피드백

제보 전에 [피드백 가이드](docs/FEEDBACK.md)를 읽고 전체 HLS URL, token, 쿠키, Apple ID 및 기기 식별자를 제거해 주세요.

- 🐞 [버그 / 재생 문제](https://github.com/shuying-code/ysp-live/issues/new?template=bug_report.yml) · 💡 [기능 제안](https://github.com/shuying-code/ysp-live/issues/new?template=feature_request.yml) · ❓ [사용 질문](https://github.com/shuying-code/ysp-live/issues/new?template=question.yml) · 🔐 [보안 취약점 비공개 신고](https://github.com/shuying-code/ysp-live/security/advisories/new)
- 📜 [변경 로그](CHANGELOG.md) · 🤝 [기여 가이드](CONTRIBUTING.md) · 🔐 [보안 정책](SECURITY.md) · ⚖️ [행동 강령](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 기여자 및 트렌드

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
  <p>⭐ <b>YSP Live</b>가 도움이 되었다면 Star를 눌러 오픈소스 개발을 응원해 주세요!</p>
  <p>
    <a href="https://github.com/shuying-code/ysp-live/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/ysp-live/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">더 많은 프로젝트 (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ 맨 위로 돌아가기</a>)</p>
