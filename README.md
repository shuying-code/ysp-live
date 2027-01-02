<a id="readme-top"></a>

<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg" />
    <img alt="YSP Live" src="assets/banner-dark.svg" width="100%" />
  </picture>
</div>
# YSP Live

<p align="center">🌐 <b>语言 / Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

<p align="center">
  <img src="ios/YspLive/Assets.xcassets/AppIcon.appiconset/AppIcon-1024.png" width="112" alt="YSP Live">
</p>

<p align="center">
  <b>Android TV · Android 手机 · iPhone / iPad · Windows · macOS · Linux 直播客户端</b><br>
  隐藏 WebView 完成官方鉴权，原生播放器负责已验证码流，官方页内播放兜底。
</p>

<p align="center">
  <a href="https://github.com/shuying-code/ysp-live/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/shuying-code/ysp-live/actions/workflows/ci.yml/badge.svg"></a>
  <img alt="Release Build" src="https://github.com/shuying-code/ysp-live/actions/workflows/release.yml/badge.svg">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-1.85%2B-orange?logo=rust">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Android%20%7C%20iOS%20%7C%20Windows%20%7C%20macOS%20%7C%20Linux-2f6fed">
  <img alt="Android" src="https://img.shields.io/badge/Android-6.0%2B-3DDC84?logo=android&logoColor=white">
  <img alt="iOS" src="https://img.shields.io/badge/iOS-17.0%2B-000000?logo=apple&logoColor=white">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <a href="https://github.com/shuying-code/ysp-live/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/shuying-code/ysp-live?color=blue"></a>
</p>

> **项目状态（2026-11-22）**：Android 手机已在 Redmi K30S Ultra（Android 12 / arm64）完成真机播放、切台、EPG、CCTV 备选页和原生 libmpv 验证；iOS 已通过 GitHub Actions 构建未签名 IPA，并在 iPhone Air 上验证部分频道。Android TV、开机自启、Kiosk、4K/8K/HDR/AVS3 和全部频道仍需扩大验证。本文不把“能构建”写成“全部设备已通过”。

> **Windows 状态（2026-11-28）**：已对除天津卫视外的 50 路免费频道逐台检测，49 路通过；天津卫视单独复测通过，合计 50/51。CCTV10 的央视频官方接口返回 `code=12`“应版权方要求，暂停提供直播信号”，属于上游版权限制。窗口化/全屏/清晰度切换、鼠标呼出控件、切台过渡页和拖动窗口时控件跟随均已实测。

> **合规声明**：项目只做播放器与官方页面之间的技术适配，不提供内容源、不绕过 DRM/付费/会员/地区限制，也没有央视、央视频或卫视的内容再分发授权。公开发布或商业使用前请自行取得授权并完成第三方许可证审查。

---

## 为什么选择 ysp-live

- **不伪造官方鉴权**：隐藏 WebView 加载央视频官方页面，让官方 JavaScript 自己完成 `cKey`、`signature`、`token`、`ysign` 等易变鉴权逻辑，避免逆向与写死参数。
- **原生播放 + 官方回退双轨**：已验证频道把 HLS 流交给 libmpv / AVPlayer / mpv，其他频道平滑回退到官方页内播放器，兼顾流畅度与兼容性。
- **多语言职责清晰**：平台 API 交给 Kotlin / Swift，共享规则与校验交给 Rust（5-crate 工作区），页面内拦截交给零框架 JavaScript。
- **最小化敏感数据**：完整播放 URL、token、Cookie 不写日志、不写通知、不持久化；不做崩溃上报。

---

## 功能

- **多源直播入口**：内置 85 路频道种子（40 路央视、24 路卫视、18 路广东荔枝网、3 路凤凰秀），应用过滤 VIP/付费档后展示 72 路免费频道。
- **不伪造官方鉴权**：隐藏 WebView 加载央视频官方页面，让官方 JavaScript 自己完成 `cKey`、`signature`、`token`、`ysign` 等易变逻辑。
- **原生播放 + 官方回退**：已验证频道把 `get_live_info` 的 HLS 地址交给 libmpv/AVPlayer/mpv；其他频道保留官方页内播放器，不把未验证码流强行交给原生解码。
- **Android 双形态**：手机使用 `LAUNCHER` + `TextureView`，电视使用 `LEANBACK_LAUNCHER` + `SurfaceView`；共享同一套频道、鉴权和播放逻辑。
- **电视遥控器体验**：横屏全屏，D-pad 唤起频道列表，上下切台，右键进入节目单，左键返回，5 秒无操作自动收起。
- **当天 EPG**：频道抽屉内显示当天节目单，当前节目高亮定位；节目单接口返回 protobuf，由宿主原生解析并缓存。
- **连续切台与恢复**：官方页面内调用 `changeTV()` 切台；切台时暂停旧播放器、隔离旧回调；播放失败或播放 URL 过期时重新鉴权。
- **CCTV 备选线路**：主流 CCTV 频道在主源 10 秒未起播或明确失败时，可切换央视网直播页作为备选；其他频道不受影响。
- **后台与常驻播放**：Android 使用 `mediaPlayback` 前台服务与媒体通知；iOS 开启后台音频模式，并由 AVPlayer 管理音频会话。
- **多语言界面**：Android 与 iOS 界面跟随系统语言，支持 English、简体中文、繁體中文、日本語、한국어、Español、Français、Deutsch、Português (Brasil)、Русский；频道名和节目内容保留官方源语言，Android 13+ 支持分应用语言。
- **可选 Kiosk**：`kiosk` 变体增加 HOME activity-alias，适合专用电视/默认桌面场景；普通安装包不会静默修改系统设置。
- **最小化敏感数据**：播放 URL 只保存在进程内；日志、通知不输出完整 query；不写 SharedPreferences，不做崩溃上报。
- **iOS 原生入口**：SwiftUI 界面、隐藏 WKWebView 鉴权、AVPlayer 播放、EPG 与前后台恢复；不打包 libmpv。
- **Windows 交互层**：鼠标移动呼出左侧频道/节目单、右上角“缩小 / 全屏 / 退出”和右下角清晰度；切台先显示全屏过渡页，窗口拖动时三组控件实时跟随。
- **Windows 播放策略**：4 路频道使用原生 mpv，其余 46 路使用官方 WebView2；请求最高清晰度，起播失败时逐档回退，Release 不显示黑色控制台窗口。

> 原生播放并不自动等于“所有码流更兼容”。CCTV 和部分卫视的 TS/H.264 在桌面 mpv 软件解码时也会出现绿紫块，说明问题可能在上游码流。项目遇到已知异常时优先回退官方播放器，而不是用破解或解密掩盖问题。

---

## 技术栈与架构

这是刻意采用的多语言架构：**平台能力交给平台语言，共享规则交给 Rust，页面内适配交给 JavaScript**。

| 语言 / 层 | 主要模块 | 负责什么 |
|---|---|---|
| **Rust（共享核心）** | `crates/ysp-core` | 频道模型、PID/日期校验、HLS URL 校验、桥消息解析、租约、EPG URL、切台过渡状态（`serde`、`url`、`thiserror`） |
| **Rust（桌面 mpv 层）** | `crates/ysp-desktop-mpv` | mpv 进程生命周期、Win32 JobObject、命名管道 IPC 与脱敏日志 |
| **Rust（桌面 UI 层）** | `crates/ysp-desktop-ui` | 浮层控件模板、EPG 抽屉、点击监控、错误对话框（`ureq`、`windows-sys`） |
| **Rust（桌面宿主）** | `crates/ysp-desktop` | 隐藏 WebView2（`tao 0.37.3` + `wry 0.57.3`）、初始化脚本、IPC 与全屏播放 |
| **Rust（Android JNI）** | `crates/ysp-android-jni` | 导出 `libysp_core_android.so`（`jni 0.21`），供 Kotlin 调用 |
| **Kotlin（Android）** | `android/app/src/main/java` | 手机/TV 双入口、WebView 鉴权、libmpv 播放服务、D-pad、EPG、前台服务、自启、Kiosk |
| **Swift（iOS）** | `ios/YspLive` | SwiftUI、隐藏 WKWebView、AVPlayer、EPG、前后台恢复（不打包 libmpv） |
| **JavaScript（注入桥）** | `assets/auth_bridge.js` | 拦截 XHR/fetch、转发 HLS、暂停官方媒体、切台/备线辅助函数（零框架） |
| **构建与工作流** | `android/*.kts`、`scripts/`、`.github/workflows/release.yml` | 原生库下载校验、JNI 编译、统一 Release 构建 |

**5-Crate 并行 Cargo Workspace & DDD 四层架构**

```text
官方网页 JavaScript (assets/auth_bridge.js)：只做官方鉴权与页面内播放
        │  JSON 桥消息（HLS 地址、清晰度、状态）
        ▼
crates/ysp-core (interfaces -> application -> domain <- infrastructure)
        │  校验频道、URL、桥消息、日期、租约与过渡状态
        ├── crates/ysp-android-jni ──► Kotlin：Android WebView / libmpv / D-pad / 前台服务
        ├── crates/ysp-desktop-mpv ┐
        ├── crates/ysp-desktop-ui  ├──► crates/ysp-desktop：Windows WebView2 / mpv 桌面客户端
        └── (Swift 宿主按同协议实现：iOS WKWebView / AVPlayer / SwiftUI)
```

### 鉴权与播放数据流

```text
用户选台
  │
  ▼
宿主保存 pid，停止/暂停旧播放器
  │
  ▼
隐藏 WebView 加载 https://yangshipin.cn/tv/home?pid=...
  │  官方页面与官方播放器 JavaScript
  │  XHR/fetch: /v1/player/get_live_info
  ▼
auth_bridge.js 捕获 playurl，只发送 HLS 地址与公开元数据
  │
  ▼
Rust/Kotlin/Swift 再次校验：HTTPS、host、.m3u8、非空
  │
  ├─ 已验证原生频道 ──► libmpv（Android）/ AVPlayer（iOS）/ mpv（Windows）
  │     ├─ 取流后暂停官方 <video>/<audio> 与 WebView
  │     ├─ 403 / URL 过期 / 断网 ──► 重新加载官方页鉴权
  │     └─ 已知码流异常 ──► 不再强行解码，回退官方播放器
  │
  └─ 其他频道 ──► 官方 WebView 播放器兼容回退
```

关键约束：
- 不抓包后写死某个 `cKey`/`token`/`ysign`；
- 不把 `blob:` 地址交给原生播放器；
- 原生模式稳定后只保留一条音轨；
- WebView 导航白名单限制为 `yangshipin.cn`、`cctv.com`、`cctv.cn`、`cntv.cn` 及其子域；
- 不对网页输入盲信，宿主侧再次校验消息和 URL。

完整的模块职责、依赖方向与架构边界见 [docs/LANGUAGE_AND_MODULES.md](docs/LANGUAGE_AND_MODULES.md) 与 [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)。

### 为什么按 Crate（包）划分 —— Cargo Workspace 多 Crate 并行

Cargo 的并发调度与增量缓存单位是 **Crate**（而非单个 `.rs` 文件）。单 Crate 结构下，类型检查与前端分析只能单线程执行，任意一处改动都会触发整个 Crate 重编。改为扁平宽 DAG 的 **Cargo Workspace** 后，上游 Crate 一旦生成 `.rmeta` 元数据，下游多个 Crate 即可立即并行编译（无需等待上游完成耗时的 LLVM 代码生成）。配合 `default-members`、`[target.'cfg(...)'.dependencies]` 以及分层编译配置（`[profile.dev]` 的 `debug = "line-tables-only"` 与依赖 `opt-level = 1`、`[profile.release-fast]`、以及 `[profile.release]` 的 `lto = "thin"` 即 thin LTO），可以用最低改动成本获得最高编译与迭代收益。

`ysp-live` 旧版 3-Crate 布局中约 81% 的 Rust 代码堆积在 `ysp-desktop` 内（仅 62 KB 的 `webview_bridge.rs` 就同时耦合了 `mpv` IPC、Win32 浮层 UI 与 `wry`/`tao` WebView2），且缺少 `default-members` 导致桌面构建会无谓编译 Android 的 `ysp-android-jni` `cdylib`。当前 5-Crate 划分（`default-members = ["crates/ysp-core", "crates/ysp-desktop"]`）如下：

```mermaid
flowchart BT
    subgraph L0["L0: 跨平台核心（零 UI/WebView/JNI，约 1s 生成 .rmeta）"]
        CORE["ysp-core<br/>channels.json / EPG / bridge / transition.rs"]
    end

    subgraph L1["L1: 桌面端双轨正交并行层"]
        MPV["ysp-desktop-mpv<br/>mpv / JobObject / pipe IPC（零 wry/tao）"]
        UI["ysp-desktop-ui<br/>抽屉 / 节目单 / 控件 / 点击穿透（零 mpv）"]
    end

    subgraph L2["L2: 分目标产物（default-members 跳过 Android JNI）"]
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

| 层级 / Crate | 隔离的重依赖或解耦边界 | 直接收益 |
|---|---|---|
| `crates/ysp-core` | 共享频道种子、EPG 解析、桥协议与 URL 校验，并下沉切台状态机 `transition.rs`；零 UI / WebView / JNI 依赖 | 约 1 秒内输出 `.rmeta`，同时支撑桌面端与 Android |
| `crates/ysp-desktop-mpv` | 隔离 `mpv` 进程生命周期、Win32 JobObject、命名管道 JSON IPC 与脱敏日志；零 `wry` / `tao` / `ureq` | 与 `ysp-desktop-ui` 完全解耦并可并行编译 |
| `crates/ysp-desktop-ui` | 隔离浮层控件、频道抽屉、EPG 节目单、点击穿透与错误对话框；零 `mpv` 依赖 | 与 `ysp-desktop-mpv` 并行编译，修改 UI 不动底层播放 |
| `crates/ysp-desktop`（bin: `ysp-desktop`） | 保持为精简的隐藏 WebView2（`tao` / `wry`）鉴权桥宿主，编排 `ysp-desktop-mpv` 与 `ysp-desktop-ui` | 缩小重型 WebView2 宿主体积，降低链接与重编成本 |
| `crates/ysp-android-jni`（cdylib: `ysp_core_android` → `libysp_core_android.so`） | 独立的 Android `NativeCore` JNI 门面 `cdylib` | 日常桌面构建通过 `default-members` 直接跳过，同时保持 `build-android-rust.ps1`、`build-desktop.ps1`、`check.ps1` 与 Gradle 零改动兼容 |

**增量与跨平台构建收益**：
- 修改浮层 UI（`ysp-desktop-ui`）不会重新编译 `mpv` IPC（`ysp-desktop-mpv`）或 WebView2 绑定代码。
- 执行 `cargo test -p ysp-core` 或 `cargo test -p ysp-desktop-mpv` 可在无窗口环境约 1 秒内跑完核心与 IPC 测试。
- 桌面构建受 `default-members` 控制，默认跳过 Android JNI `cdylib`（`ysp-android-jni`）编译。

---

## 前端与客户端概览

- **Android 手机 / TV**（`android/`）：`PhoneMainActivity`（`LAUNCHER` + `TextureView`）与 `TvMainActivity`（`LEANBACK_LAUNCHER` + `SurfaceView`），内置频道抽屉、当天 EPG、D-pad 遥控器导航与 5 秒自动收起。提供 `standard` 与 `kiosk`（HOME activity-alias）双变体。
- **iPhone / iPad**（`ios/`）：原生 SwiftUI 界面 + 隐藏 WKWebView 鉴权 + AVPlayer 播放 + 当天 EPG，支持 10 种系统语言跟随。
- **Windows 桌面端**（`crates/ysp-desktop` + `crates/ysp-desktop-ui`）：无控制台窗口 Release 应用，鼠标移入呼出左侧频道/节目单抽屉、右上角“缩小 / 全屏 / 退出”控件与右下角清晰度切换，切台时显示全屏过渡页。

---

## 支持的平台

| 平台 | 入口 | 播放后端 | 当前状态 |
|---|---|---|---|
| **Android 手机 / 平板** | `PhoneMainActivity` / LAUNCHER | 隐藏 WebView + libmpv / 官方播放器 | ✅ 已在 Redmi K30S Ultra 真机验证（`arm64-v8a` / `armeabi-v7a` / `x86_64`） |
| **Android TV** | `TvMainActivity` / LEANBACK_LAUNCHER | 隐藏 WebView + libmpv / 官方播放器 | 🧪 代码与构建完成，TV 真机与 D-pad 仍需矩阵验收 |
| **Android Kiosk** | `kiosk` 变体 + HOME alias | 同 Android | 🧪 可选变体，随 Release 提供 `arm64-v8a` 预览包 |
| **iPhone / iPad** | SwiftUI + WKWebView | AVPlayer / 官方播放器 | ✅ GitHub Actions 可构建；部分频道已在 iPhone Air 验证 |
| **Windows x64** | `ysp-desktop` | WebView2 + 可选外部 mpv | ✅ 50/51 央视频道实测通过；未装 mpv 时自动回退内置官方播放器 |
| **macOS Universal (arm64 + x86_64)** | `YSP Live.app` / `ysp-desktop` | WKWebView + 可选外部 mpv | 🧪 已完成跨平台适配与 GitHub Actions 自动打包（未签名 `.dmg` / `.tar.gz`） |
| **Linux x64** | `ysp-desktop` | WebKit2GTK + 可选外部 mpv | 🧪 已完成跨平台适配与 GitHub Actions 自动打包（`.AppImage` / `.deb` / `.tar.gz`） |

---

## 构建

需要 **Rust 1.85+**（`edition = "2021"`），Android 需 JDK 17 + Android SDK/NDK `26.1.10909125`，iOS 需 macOS + Xcode + XcodeGen。

### 1. Rust 核心测试与静态检查

```powershell
$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA 'ysp-live\cargo-target'
cargo test -p ysp-core
powershell -ExecutionPolicy Bypass -File .\scripts\check.ps1
```

### 2. Windows 桌面端

需要 WebView2 Runtime 和 mpv。`YSP_MPV` 可用于指定 `mpv.exe` 路径：

```powershell
$env:YSP_MPV = 'C:\path\to\mpv.exe'
$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA 'ysp-live\cargo-target'
powershell -ExecutionPolicy Bypass -File .\scripts\run-desktop.ps1 -Channel CCTV1 -Visible -RunSeconds 30
```

去掉 `-Visible` 即为隐藏鉴权模式，也可以直接构建运行：

```powershell
cargo build --release -p ysp-desktop
cargo run -p ysp-desktop -- --channel CCTV1
cargo run -p ysp-desktop -- --pid 600001859
cargo run -p ysp-desktop -- --list-channels
```

### 3. Android（APK）

```powershell
$env:ANDROID_HOME = 'C:\Android\Sdk'
$env:ANDROID_NDK_HOME = 'C:\Android\Sdk\ndk\26.1.10909125'
$env:JAVA_HOME = 'C:\Program Files\Java\jdk-17'

# 下载并校验 libmpv/FFmpeg 原生库，再编译 Rust JNI
powershell -ExecutionPolicy Bypass -File .\scripts\fetch-android-natives.ps1 -Abi arm64-v8a
powershell -ExecutionPolicy Bypass -File .\scripts\build-android-rust.ps1 -Abi arm64-v8a

# 构建 standard 调试 APK（可用 ABI: arm64-v8a / armeabi-v7a / x86_64 / x86）
Push-Location android
.\gradlew.bat :app:assembleStandardDebug -PyspAbi=arm64-v8a
Pop-Location
```

产物位于 `android\app\build\outputs\apk\standard\debug\app-standard-debug.apk`。Kiosk 变体：

```powershell
Push-Location android
.\gradlew.bat :app:assembleKioskRelease -PyspAbi=arm64-v8a
Pop-Location
```

连接手机后可运行显示矩阵回归（临时修改 `wm size/density`，结束自动恢复）：

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\test-display-matrix.ps1
```

### 4. iOS（Xcode / IPA）

```bash
cd ios
brew install xcodegen
xcodegen generate
open YspLive.xcodeproj
```

Windows 用户通过 Sideloadly 侧载未签名 IPA 的步骤见 [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md)。

### 5. macOS / Linux（桌面端 & Rust 核心库）

```bash
# macOS / Linux 编译桌面端（Ubuntu/Debian 需先装 GTK3 与 WebKit2GTK 4.1 开发包）
# sudo apt-get install -y pkg-config libgtk-3-dev libwebkit2gtk-4.1-dev libsoup-3.0-dev libjavascriptcoregtk-4.1-dev libxdo-dev
cargo test --workspace --exclude ysp-android-jni
cargo build --release -p ysp-desktop
```

---

## 预编译 / 跨平台产物

前往 [最新 Release](https://github.com/shuying-code/ysp-live/releases/latest)（或查看 [全部 Releases](https://github.com/shuying-code/ysp-live/releases)）：

| 平台 | 架构 | 产物 | 说明 |
|---|---|---|---|
| **Windows** | x64 | `ysp-live-windows-x64-setup.exe` / `.zip` / `.exe` | 安装包、便携包与单文件版；需 WebView2 Runtime，未装 `mpv` 自动回退内置官方播放器 |
| **macOS** | Universal (`arm64` + `x86_64`) | `ysp-live-macos-universal.dmg` / `.tar.gz` | ad-hoc 未签名预览包；首次打开如遇 Gatekeeper 提示可在「隐私与安全性」放行 |
| **Linux** | x64 | `ysp-live-linux-x64.AppImage` / `.deb` / `.tar.gz` | 依赖 `libwebkit2gtk-4.1-0` / `libgtk-3-0`；推荐安装 `mpv` 以获得原生解码 |
| **Android TV / 手机** | `arm64-v8a` | `ysp-live-android-arm64.apk` | Android 6.0+；**调试签名预览包**，可直接侧载 |
| **Android Kiosk** | `arm64-v8a` | `ysp-live-android-kiosk-arm64.apk` | 含 HOME alias，适合专用电视/盒子场景；**调试签名预览包** |
| **Android 老设备 / 32 位盒子** | `armeabi-v7a` | `ysp-live-android-armv7.apk` | Android 6.0+；适合 32 位 ARM 老电视/盒子；**调试签名预览包** |
| **Android 模拟器 / x86_64 平板** | `x86_64` | `ysp-live-android-x86_64.apk` | Android 6.0+；适合模拟器与 x86_64 设备；**调试签名预览包** |
| **iPhone / iPad** | `arm64` | `ysp-live-ios-unsigned.ipa` | iOS 17+；**未签名 IPA**，需 Sideloadly / AltStore / Xcode 自行签名 |
| **校验文件** | — | `SHA256SUMS.txt` | 下载后建议先校验 |

- **统一发布工作流**：`.github/workflows/release.yml`（`Release Build`）支持手动触发（自动递增 `vXX.XX.XX` 标签）及 `vXX.XX.XX` 标签触发，并行构建 Windows、macOS Universal、Linux x64、Android（`arm64-v8a` standard/kiosk、`armeabi-v7a`、`x86_64`）与 iOS 未签名 IPA，自动生成 `SHA256SUMS.txt` 并附加到 Release。
- **Android 签名提示**：当前 APK 使用调试证书签名，适合预览与真机验证；不同调试证书之间不能直接覆盖安装。
- **iOS 签名提示**：未签名 IPA 不含 Apple 开发者证书，免费 Apple ID 签名通常 7 天后过期。
- **桌面端 `mpv` 为可选项**：未检测到 `mpv`（且未设置 `YSP_MPV`）时，Windows / macOS / Linux 桌面端会自动回退到内置官方 WebView 播放器，开箱即可观看；安装 `mpv` 或指定 `YSP_MPV` 后可对支持的未加密 HLS 频道启用原生解码。

---

## 使用

- **Android 手机 / TV**：下载对应架构 APK 侧载安装；手机点击打开频道抽屉，电视用遥控器方向键唤起频道列表、上下切台、右键看当天节目单、左键返回。
- **iPhone / iPad**：按 [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) 或 Xcode 签名安装 `ysp-live-ios-unsigned.ipa`。
- **Windows / macOS / Linux 桌面端**：启动安装包或可执行文件（命令行支持 `--channel CCTV1`、`--pid <pid>`、`--list-channels`）；移动鼠标可呼出频道/节目单、窗口控制和清晰度菜单，按 `Esc` 收起、`Ctrl+Q` / `Cmd+Q` 退出。

---

## 配置

客户端以内置频道种子（`assets/channels.json`）开箱即用，无需外部配置文件。常用环境变量：

| 变量 | 适用范围 | 说明 |
|---|---|---|
| `YSP_MPV` | Windows 桌面端 | 指定 `mpv.exe` 绝对路径；一旦设置必须指向有效文件，不再回退搜索其他内置路径 |
| `LOCALAPPDATA` / `HOME` | 桌面端日志 | 解析日志存放目录（优先 `LOCALAPPDATA`，其次 `HOME`，最后临时目录） |
| `CARGO_TARGET_DIR` | 本地构建 | 可选，指定 Cargo 构建产物目录（推荐放至 `%LOCALAPPDATA%\ysp-live\cargo-target`） |
| `ANDROID_HOME` / `ANDROID_NDK_HOME` / `JAVA_HOME` | Android 构建 | Android SDK、NDK（`26.1.10909125`）与 JDK 17 路径 |

---

## 工作区与数据目录

| 平台 | 日志 / 缓存位置 | 说明 |
|---|---|---|
| Windows 桌面端 | `%LOCALAPPDATA%\ysp-live\ysp-live.log` | 只记录 HLS 主机名和状态结果，不记录完整播放 URL、token 或 Cookie |
| macOS / Linux（桌面端日志逻辑） | `$HOME/ysp-live/ysp-live.log` | 若未设置 `HOME` 则回退至系统临时目录 |
| Android | 仅进程内内存 | 播放 URL 不写 SharedPreferences、不写通知、不做崩溃上报 |
| iOS | 仅进程内内存 | 播放 URL 不持久化，音频会话由 AVPlayer 管理 |

---

## 桥协议与接口概览

官方页面注入脚本（`assets/auth_bridge.js`）通过拦截 `XMLHttpRequest` 与 `fetch` 的 `/v1/player/get_live_info` 响应，向宿主发送 JSON 桥消息。

**页面 → 宿主**：

| 消息类型 | 说明 |
|---|---|
| `bridge_ready` | 确认注入脚本已运行、页面已进入可观察状态 |
| `live_info` | 捕获的 `playurl`（HTTPS `.m3u8`）、`defn`、`livepid`、公开清晰度列表 `formats` 与备用线路 `backupurls`（最多 4 条） |
| `playing` | 视频开始出画（含真实 `width`/`height` 与 `backup` 标记） |
| `buffering` | 视频缓冲状态上报 |
| `video_progress` | iOS WKWebView 每 2 秒心跳（`currentTime`、`width`、`height`、`backup`） |
| `playback_error` | 官方页内 `<video>` 或备线播放失败告警 |
| `error` | 页面级错误提示（不含鉴权 header 或完整 URL） |

**宿主 → 页面辅助函数**：
- `window.__yspApplyLiveQuality(fn)`：请求官方播放器切换清晰度；
- `window.__yspPlayBackupUrl(url)` / `window.__yspStopBackupPlayer()`：启用/停止官方 `backurl_list` 备用 CDN 播放。

宿主侧（`ysp-core` 与 Android/iOS）均会再次校验 JSON、协议（HTTPS）、主机名、`.m3u8` 后缀及导航域名白名单。完整规范见 [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md)。

---

## 项目结构

仓库已拆分为 **5-Crate 并行 Cargo Workspace**（共享核心 + 桌面拆分 + Android JNI）：

```text
ysp-live/
├─ crates/
│  ├─ ysp-core/                 共享核心（DDD 四层）：频道模型、桥协议、URL 校验、EPG、过渡状态与单元测试
│  ├─ ysp-desktop-mpv/          桌面基础设施层：mpv 进程管理、Win32 JobObject、命名管道 IPC 与脱敏日志
│  ├─ ysp-desktop-ui/           桌面接口层：浮层控件模板、EPG 抽屉、点击监控与错误对话框
│  ├─ ysp-desktop/              Windows 桌面宿主：隐藏 WebView2（tao/wry）鉴权桥与播放流程编排
│  └─ ysp-android-jni/          Android JNI 门面（libysp_core_android.so）
├─ android/                     Kotlin Android 手机/TV 宿主，standard/kiosk 双变体
├─ ios/                         SwiftUI + WKWebView + AVPlayer 原生入口（含 XcodeGen 配置与侧载文档）
├─ assets/
│  ├─ channels.json             64 路频道种子
│  └─ auth_bridge.js            官方页面内 XHR/fetch 拦截与桥接脚本
├─ docs/                        架构、语言边界、自启、桥协议、体积、测试、合规与反馈文档
├─ scripts/                     构建、运行、原生库下载、显示矩阵测试与静态检查脚本
├─ .github/
│  ├─ ISSUE_TEMPLATE/           Bug、功能建议、使用咨询模板
│  ├─ workflows/                统一发布工作流（release.yml）
│  └─ PULL_REQUEST_TEMPLATE.md
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
```

`android/app/src/main/jniLibs` 中的 `.so` 默认被 `.gitignore` 忽略，重新 clone 后需执行 `scripts/fetch-android-natives.ps1`。

---

## 验收

### 已验收范围

- **Android**：Redmi K30S Ultra（`M2007J3SC`，Android 12，arm64）安装 `standardDebug`；CCTV1/CCTV5、北京卫视、江苏卫视官方播放已实测；CCTV1 央视网备选页已实测全屏出画；天津卫视已实测 libmpv MediaCodec 硬解。
- **Android 交互**：频道切换、页内快速切台、重新鉴权、连续快切、官方与原生之间切换均已验证。
- **Android 显示**：已在 K30S Ultra 上用 16:9、18:9、19.5:9、20:9、21:9、22:9、折叠内外屏、3:2/16:10/4:3 平板和 457×256dp 小窗共 13 组模拟视口验收。
- **iOS**：GitHub Actions 构建未签名 IPA，并已通过 Sideloadly 在 iPhone Air 上安装；部分频道完成 120 秒出画复测。
- **Windows**：51 路免费频道中 50 路可播放（46 路官方 WebView2、4 路原生 mpv）；CCTV10 因官方版权限制返回 `code=12` 不可播放。窗口/全屏/清晰度切换、切台过渡页、控件自动收起和拖动窗口时控件跟随均已实测。

### 当前限制

- Android 原生白名单目前只有天津卫视；其余 23 路卫视未逐路验证，默认走官方播放器。
- CCTV 和部分卫视原生播放会出现上游 H.264 损坏；回退官方播放器可正常出画和出声。
- Android TV、Surface 输出、D-pad、多厂商 ROM/WebView、开机自启和 Kiosk 仍需分别验收。
- 4K/8K、HDR、AVS3、VIP 频道必须逐路验证；频道种子是 2026-11-19 页面快照。
- 节目单当前只显示当天；尚未接入 `MediaSession`。
- iOS 央视网网页备选页默认关闭（无可用 Widevine 解码路径）；未做完整 51 路回归与仪器级唇音同步测量。
- Windows 原型需要本机安装 mpv，不是零依赖安装包。

### 体积参考（2026-11-19 arm64 记录）

| 产物 | 字节数 | 约 |
|---|---:|---:|
| `standard` arm64 debug | 32,119,583 | 32.1 MB |
| `kiosk` arm64 debug | 32,120,410 | 32.1 MB |
| `standard` arm64 release unsigned | 31,587,300 | 31.6 MB |
| `standard` arm64 AAB | 15,203,349 | 15.2 MB |
| `standard` universal debug（arm64 + x86_64） | 68,120,196 | 68.1 MB |
| Rust JNI `libysp_core_android.so` arm64 | 574,208 | 0.57 MB |

---

## 常见问题（FAQ）

**Q：为什么不直接抓包写死 `cKey` / `token`？**
官方鉴权参数易变且存在风控；通过隐藏 WebView 让官方 JS 自行鉴权更稳、也遵守不伪造签名的边界。

**Q：为什么 CCTV10 无法播放？**
央视频官方接口返回 `code=12`“应版权方要求，暂停提供直播信号”，属于上游版权限制，不是客户端故障。

**Q：为什么 Android 调试签名 APK 无法直接覆盖安装？**
不同的调试证书签名不兼容；重新安装前需卸载旧包，正式分发请自行配置发布签名。

**Q：iOS 未签名 IPA 怎么安装？**
可使用 Sideloadly、AltStore 或 Xcode 自行签名安装；免费 Apple ID 签名通常 7 天后过期，详见 [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md)。

**Q：Windows 提示找不到 mpv 怎么办？**
请先安装 mpv 并将其加入 `PATH`，或通过环境变量 `YSP_MPV` 指定 `mpv.exe` 的完整路径。

---

## 安全与合规

- 项目不实现 DRM 解密、付费绕过、去广告、地区绕过或接口签名伪造。
- 完整播放 URL、token、Cookie 等敏感信息不写日志、不写通知、不持久化。
- Android APK 内置的 libmpv/FFmpeg 原生库是 GPL-3.0-or-later 构建；分发 APK 前必须满足对应许可证义务。iOS 包不包含 libmpv。
- 本项目没有节目内容分发授权；商业发布前必须取得央视/央视频及相应卫视的内容授权，并审查 mpv/FFmpeg 的许可证与专利问题。
- 安全问题请按 [SECURITY.md](SECURITY.md) 私下上报，不要公开披露。

详见 [docs/COMPLIANCE.md](docs/COMPLIANCE.md) 与 [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md)。

---

## 问题反馈（Issues）

遇到问题或有建议，请先阅读 **[使用反馈指南](docs/FEEDBACK.md)**，再通过 GitHub Issues 提交：

- 🐞 [Bug / 播放问题](https://github.com/shuying-code/ysp-live/issues/new?template=bug_report.yml)
- 💡 [功能建议](https://github.com/shuying-code/ysp-live/issues/new?template=feature_request.yml)
- ❓ [使用咨询](https://github.com/shuying-code/ysp-live/issues/new?template=question.yml)
- 🔐 [私下报告安全漏洞](https://github.com/shuying-code/ysp-live/security/advisories/new)

提交前请移除完整 HLS 地址、token、Cookie、Apple ID 和设备标识。播放问题请写明平台、设备、系统、频道、原生/官方路径以及是否必现。维护者会尽力处理，但项目没有商业 SLA。

---

## 更新摘要

- **5-Crate 并行架构（v0.2.0）**：拆分为 `ysp-core`、`ysp-desktop-mpv`、`ysp-desktop-ui`、`ysp-desktop`、`ysp-android-jni` 5 个独立 Crate，编译并行度更高、DDD 分层更清晰。
- **统一发布流程**：GitHub Actions 统一为单个 `.github/workflows/release.yml`（`Release Build`），支持自动递增 `vXX.XX.XX` 标签，并行构建 Android `arm64-v8a` / `armeabi-v7a` APK 与 iOS 未签名 IPA 并生成 `SHA256SUMS.txt`。
- **源码逐行中文注释**：全部 Rust 源码补充中文行级注释，便于阅读与二次开发。
- **多语言 README**：新增 10 种语言文档同步。
- **Windows 实测完善**：50/51 免费频道实测通过，支持控件自动收起、全屏切台过渡页与拖动跟随。
- 详见 [CHANGELOG.md](CHANGELOG.md)。

---

## 文档

| 文件 | 内容 |
|---|---|
| [docs/LANGUAGE_AND_MODULES.md](docs/LANGUAGE_AND_MODULES.md) | 语言与功能模块（为什么用 Rust / Kotlin / Swift / JavaScript） |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | 架构与执行边界 |
| [docs/EXECUTION_PLAN.md](docs/EXECUTION_PLAN.md) | 执行计划 |
| [docs/ANDROID_AUTOSTART_AND_PRIORITY.md](docs/ANDROID_AUTOSTART_AND_PRIORITY.md) | Android 开机自启与“最高优先级” |
| [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md) | 桥协议规范 |
| [docs/PACKAGING_AND_SIZES.md](docs/PACKAGING_AND_SIZES.md) | 打包体积对比 |
| [docs/TEST_PLAN.md](docs/TEST_PLAN.md) | 测试计划 |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | 使用反馈指南 |
| [docs/COMPLIANCE.md](docs/COMPLIANCE.md) | 合规与内容授权 |
| [docs/FEASIBILITY_AND_SIZES.md](docs/FEASIBILITY_AND_SIZES.md) | 原始可行性 / 平台选型 / 体积方案 |
| [docs/LIBMPV_ANDROID.md](docs/LIBMPV_ANDROID.md) | Android libmpv 实现与体积 |
| [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | 第三方许可证与分发边界 |
| [ios/README.md](ios/README.md) | iOS 构建与说明 |
| [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | Windows 下 Sideloadly 侧载指南 |
| [CHANGELOG.md](CHANGELOG.md) | 版本更新记录 |
| [CONTRIBUTING.md](CONTRIBUTING.md) | 贡献指南 |
| [SECURITY.md](SECURITY.md) | 安全策略 |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | 行为准则 |

---

## 许可

代码采用 [MIT License](LICENSE)。第三方组件、预编译原生库和节目内容的授权边界分别见 [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) 与 [docs/COMPLIANCE.md](docs/COMPLIANCE.md)。

© 2026 shuying-code

---

<div align="center">
  <p>
    <a href="#readme-top">⬆️ 返回顶部</a> ·
    <a href="https://github.com/shuying-code/ysp-live/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/ysp-live/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">更多开源项目 (@shuying-code)</a>
  </p>
</div>
