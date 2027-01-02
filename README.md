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

  <p><b>Android TV · Android 手机 · iPhone / iPad · Windows · macOS · Linux 直播客户端</b><br />
  隐藏 WebView 完成官方鉴权，原生播放器负责已验证码流，官方页内播放平滑兜底。</p>

  <p>🌐 <b>Language</b>：<a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português</a></p>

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
    <a href="#-核心亮点"><b>核心亮点</b></a> ·
    <a href="#-架构设计"><b>架构设计</b></a> ·
    <a href="#-支持的平台与产物"><b>平台与下载</b></a> ·
    <a href="#-快速开始"><b>快速开始</b></a> ·
    <a href="#-功能详解"><b>功能详解</b></a> ·
    <a href="#-验收与限制"><b>验收与限制</b></a> ·
    <a href="#-常见问题"><b>FAQ</b></a> ·
    <a href="#-安全与合规"><b>安全与合规</b></a>
  </p>

  <p>
    <a href="https://github.com/shuying-code/ysp-live/releases/latest">📥 下载最新版</a> ·
    <a href="https://github.com/shuying-code/ysp-live/issues/new?template=bug_report.yml">🐛 报告问题</a> ·
    <a href="docs/LANGUAGE_AND_MODULES.md">📖 模块选型</a> ·
    <a href="CHANGELOG.md">📜 更新日志</a>
  </p>
</div>

---

<details>
  <summary><kbd>📑 目录导航 / Table of Contents</kbd></summary>
  <ul>
  <li><a href="#-核心亮点">核心亮点</a></li>
  <li><a href="#-架构设计">架构设计</a></li>
  <li><a href="#-支持的平台与产物">平台与下载</a></li>
  <li><a href="#-快速开始">快速开始</a></li>
  <li><a href="#-功能详解">功能详解</a></li>
  <li><a href="#-验收与限制">验收与限制</a></li>
  <li><a href="#-常见问题">FAQ</a></li>
  <li><a href="#-安全与合规">安全与合规</a></li>
  <li><a href="#contributors-trends">贡献者与趋势</a></li>
  </ul>
</details>

---

> [!NOTE]
> **项目实测状态（2026-11-22 / 2026-11-28）**  
> - **Android**：Redmi K30S Ultra（Android 12 / arm64）完成真机播放、切台、EPG、CCTV 备选页与原生 libmpv 验证。Android TV、Kiosk、4K/8K/HDR/AVS3 和全部频道仍需扩大验证。  
> - **iOS**：GitHub Actions 已构建未签名 IPA，并在 iPhone Air 上验证部分频道。  
> - **Windows**：51 路免费频道中 **50/51** 实测通过（4 路原生 mpv + 46 路官方 WebView2；CCTV10 因上游版权限制返回 `code=12`）。

> [!IMPORTANT]
> **合规声明**  
> 本项目只做播放器与官方页面之间的技术适配，**不提供内容源、不绕过 DRM / 付费 / 会员 / 地区限制**，也没有央视、央视频或卫视的内容再分发授权。公开发布或商业使用前请自行取得授权并完成第三方许可证审查。

---

## ✨ 核心亮点

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🔑 不伪造官方鉴权</h3>
      <p>隐藏 WebView 加载央视频官方页面，让官方 JavaScript 自己完成 <code>cKey</code>、<code>signature</code>、<code>token</code>、<code>ysign</code> 等易变鉴权逻辑，避免逆向与写死参数。</p>
    </td>
    <td width="50%" valign="top">
      <h3>🎬 原生播放 + 官方回退双轨</h3>
      <p>已验证频道将 HLS 流交给 <b>libmpv</b>（Android）/ <b>AVPlayer</b>（iOS）/ <b>mpv</b>（桌面），其余平滑回退官方页内播放器，兼顾流畅度与兼容性。</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>📺 85 路种子 / 72 路免费频道</h3>
      <p>内置 40 路央视、24 路卫视、18 路广东荔枝网、3 路凤凰秀；过滤 VIP 后展示 72 路免费频道，支持当天 EPG 节目单（protobuf 解析）与 CCTV 备选线路。</p>
    </td>
    <td width="50%" valign="top">
      <h3>🌍 多端原生 + 10 国语言 UI</h3>
      <p>Android 手机/TV 双形态（D-pad 遥控器抽屉、可选 Kiosk）、SwiftUI 原生 iOS、无黑框桌面客户端（Windows / macOS / Linux），界面自动跟随 10 种系统语言。</p>
    </td>
  </tr>
</table>

---

## 🏗️ 架构设计

**刻意采用的多语言架构**：平台 API 交给 Kotlin / Swift，共享规则与校验交给 Rust（5-Crate 工作区），页面内拦截交给零框架 JavaScript。

```mermaid
flowchart TB
    JS["官方网页 JS (assets/auth_bridge.js)"] -->|"JSON 桥消息 (HLS / 清晰度 / 状态)"| CORE["crates/ysp-core (共享核心 · 校验 / EPG / 状态机)"]
    CORE --> JNI["crates/ysp-android-jni (libysp_core_android.so)"]
    CORE --> MPV["crates/ysp-desktop-mpv (mpv / JobObject / 管道 IPC)"]
    CORE --> UI["crates/ysp-desktop-ui (浮层控件 / EPG 抽屉)"]
    JNI --> AND["Kotlin: Android 手机 / TV (WebView + libmpv)"]
    MPV --> DESK["crates/ysp-desktop (WebView2 / 桌面宿主)"]
    UI --> DESK
    JS -.->|"同协议"| IOS["SwiftUI: iOS (WKWebView + AVPlayer)"]
```

**鉴权与播放数据流**

```mermaid
flowchart LR
    Pick["用户选台"] --> Pause["宿主保存 pid 并暂停旧播放器"]
    Pause --> WV["隐藏 WebView 加载官方页面"]
    WV --> XHR["拦截 /v1/player/get_live_info"]
    XHR --> Check["Rust / Kotlin / Swift 校验 HTTPS / host / .m3u8"]
    Check -->|"已验证原生频道"| Native["libmpv / AVPlayer / mpv 原生播放"]
    Check -->|"其他或已知码流异常"| Fallback["官方 WebView 播放器兼容回退"]
```

**关键安全约束**：不写死 `cKey`/`token`/`ysign`；不把 `blob:` 交给原生播放器；原生稳定后只保留一条音轨；导航白名单限定为 `yangshipin.cn`、`cctv.com`、`cctv.cn`、`cntv.cn` 及其子域；完整播放 URL / token / Cookie 不写日志、不写通知、不持久化。

<details>
<summary><b>🧩 展开查看语言模块分工、5-Crate 并行构建图与目录结构</b></summary>

| 语言 / 层 | 主要模块 | 负责什么 |
|---|---|---|
| **Rust（共享核心）** | `crates/ysp-core` | 频道模型、PID/日期校验、HLS URL 校验、桥消息解析、租约、EPG URL、切台过渡状态 |
| **Rust（桌面 mpv 层）** | `crates/ysp-desktop-mpv` | mpv 进程生命周期、Win32 JobObject、命名管道 IPC 与脱敏日志 |
| **Rust（桌面 UI 层）** | `crates/ysp-desktop-ui` | 浮层控件模板、EPG 抽屉、点击监控、错误对话框 |
| **Rust（桌面宿主）** | `crates/ysp-desktop` | 隐藏 WebView2（`tao 0.37.3` + `wry 0.57.3`）、初始化脚本、IPC 与全屏播放 |
| **Rust（Android JNI）** | `crates/ysp-android-jni` | 导出 `libysp_core_android.so`（`jni 0.21`），供 Kotlin 调用 |
| **Kotlin（Android）** | `android/app/src/main/java` | 手机/TV 双入口、WebView 鉴权、libmpv 播放服务、D-pad、EPG、前台服务、自启、Kiosk |
| **Swift（iOS）** | `ios/YspLive` | SwiftUI、隐藏 WKWebView、AVPlayer、EPG、前后台恢复（不打包 libmpv） |
| **JavaScript（注入桥）** | `assets/auth_bridge.js` | 拦截 XHR/fetch、转发 HLS、暂停官方媒体、切台/备线辅助函数（零框架） |

```mermaid
flowchart BT
    subgraph L0["L0: 跨平台核心（零 UI/WebView/JNI，约 1s 生成 .rmeta）"]
        CORE["ysp-core (channels.json / EPG / bridge / transition.rs)"]
    end

    subgraph L1["L1: 桌面端双轨正交并行层"]
        MPV["ysp-desktop-mpv (零 wry/tao)"]
        UI["ysp-desktop-ui (零 mpv)"]
    end

    subgraph L2["L2: 分目标产物（default-members 跳过 Android JNI）"]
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

#### 目录结构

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
├─ assets/                      channels.json 与 auth_bridge.js
├─ docs/                        架构、语言边界、自启、桥协议、体积、测试、合规与反馈文档
├─ scripts/                     构建、运行、原生库下载、显示矩阵测试与静态检查脚本
├─ .github/workflows/           统一发布工作流（release.yml）
└─ CHANGELOG.md / CONTRIBUTING.md / SECURITY.md / CODE_OF_CONDUCT.md
```

> `android/app/src/main/jniLibs` 中的 `.so` 默认被 `.gitignore` 忽略，重新 clone 后需执行 `scripts/fetch-android-natives.ps1`。

</details>

---

## 💻 支持的平台与产物

前往 [最新 Release](https://github.com/shuying-code/ysp-live/releases/latest) 下载（含 `SHA256SUMS.txt`）：

| 平台 | 架构 / 入口 | 预编译产物 | 当前状态 |
|---|---|---|---|
| **Android 手机 / TV** | `arm64-v8a` / `armeabi-v7a` / `x86_64` | `ysp-live-android-{arm64,armv7,x86_64}.apk`（调试签名） | ✅ 手机真机已验证；TV 仍需矩阵验收 |
| **Android Kiosk** | `arm64-v8a`（含 HOME alias） | `ysp-live-android-kiosk-arm64.apk` | 🧪 可选变体 |
| **iPhone / iPad** | `arm64`（SwiftUI + AVPlayer） | `ysp-live-ios-unsigned.ipa`（未签名，需自签侧载） | ✅ 可构建；部分频道 iPhone Air 验证 |
| **Windows** | x64（`ysp-desktop`） | `ysp-live-windows-x64-setup.exe` / `.zip` / `.exe` | ✅ 50/51 免费频道实测通过 |
| **macOS** | Universal（`arm64` + `x86_64`） | `ysp-live-macos-universal.dmg` / `.tar.gz`（ad-hoc） | 🧪 CI 自动打包 |
| **Linux** | x64（WebKit2GTK 4.1） | `ysp-live-linux-x64.AppImage` / `.deb` / `.tar.gz` | 🧪 CI 自动打包 |

> 桌面端 `mpv` 为可选项：未检测到 `mpv`（且未设置 `YSP_MPV`）时自动回退内置官方 WebView 播放器。Android 调试签名证书之间无法直接覆盖安装；iOS 免费 Apple ID 签名通常 7 天过期（详见 [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md)）。

---

## 🚀 快速开始

- **Android**：下载对应架构 APK 侧载安装；手机点击打开频道抽屉，电视用遥控器方向键唤起列表、上下切台、右键看当天节目单、左键返回。
- **桌面端**：启动安装包或可执行文件（支持 `--channel CCTV1`、`--pid <pid>`、`--list-channels`）；移动鼠标呼出左侧抽屉、窗口控制与清晰度菜单，<kbd>Esc</kbd> 收起，<kbd>Ctrl</kbd>+<kbd>Q</kbd> / <kbd>Cmd</kbd>+<kbd>Q</kbd> 退出。
- **iOS**：按 [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) 或 Xcode 签名安装。

<details>
<summary><b>🛠️ 展开查看源码构建命令（Rust / Windows / Android / iOS / macOS / Linux）</b></summary>

需要 **Rust 1.85+**（`edition = "2021"`），Android 需 JDK 17 + SDK/NDK `26.1.10909125`，iOS 需 macOS + Xcode + XcodeGen。

```powershell
# 1. Rust 核心测试与静态检查
$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA 'ysp-live\cargo-target'
cargo test -p ysp-core
powershell -ExecutionPolicy Bypass -File .\scripts\check.ps1

# 2. Windows 桌面端（可选指定 YSP_MPV）
$env:YSP_MPV = 'C:\path\to\mpv.exe'
powershell -ExecutionPolicy Bypass -File .\scripts\run-desktop.ps1 -Channel CCTV1 -Visible -RunSeconds 30
cargo build --release -p ysp-desktop
cargo run -p ysp-desktop -- --channel CCTV1

# 3. Android（standard / kiosk）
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
# 4. iOS（XcodeGen）
cd ios && brew install xcodegen && xcodegen generate && open YspLive.xcodeproj

# 5. macOS / Linux 桌面端（Ubuntu/Debian 需先装 GTK3 与 WebKit2GTK 4.1 开发包）
cargo test --workspace --exclude ysp-android-jni
cargo build --release -p ysp-desktop
```

</details>

---

## 📖 功能详解

<details>
<summary><b>展开查看全部功能特性、环境变量、数据目录与桥协议规范</b></summary>

#### 核心功能列表

- **多源直播入口**：内置 85 路频道种子（40 路央视、24 路卫视、18 路广东荔枝网、3 路凤凰秀），过滤 VIP/付费档后展示 72 路免费频道。
- **Android 双形态**：手机 `LAUNCHER` + `TextureView`，电视 `LEANBACK_LAUNCHER` + `SurfaceView`；D-pad 唤起频道列表、上下切台、右键节目单、左键返回、5 秒自动收起。
- **当天 EPG & CCTV 备选线路**：protobuf 原生解析并缓存当天节目单；主流 CCTV 主源 10 秒未起播或失败可切换央视网直播页作为备选。
- **后台与常驻播放**：Android `mediaPlayback` 前台服务 + 媒体通知；iOS 后台音频模式；可选 `kiosk` 变体增加 HOME activity-alias。
- **多语言界面**：Android 与 iOS 跟随系统语言，支持 10 种语言（Android 13+ 支持分应用语言）。
- **Windows 交互与策略**：鼠标移动呼出左侧频道/节目单、右上角“缩小 / 全屏 / 退出”、右下角清晰度；切台全屏过渡页；拖动窗口时控件实时跟随；4 路原生 mpv + 46 路官方 WebView2。

#### 常用环境变量与日志路径

| 变量 | 适用范围 | 说明 |
|---|---|---|
| `YSP_MPV` | Windows 桌面端 | 指定 `mpv.exe` 绝对路径（一旦设置不再回退搜索） |
| `LOCALAPPDATA` / `HOME` | 桌面端日志 | Windows：`%LOCALAPPDATA%\ysp-live\ysp-live.log`；macOS/Linux：`$HOME/ysp-live/ysp-live.log` |
| `CARGO_TARGET_DIR` | 本地构建 | 推荐放至 `%LOCALAPPDATA%\ysp-live\cargo-target` |
| `ANDROID_HOME` / `ANDROID_NDK_HOME` / `JAVA_HOME` | Android 构建 | Android SDK、NDK（`26.1.10909125`）与 JDK 17 路径 |

Android / iOS 播放 URL 仅保存在进程内内存，不写 SharedPreferences、不写通知、不做崩溃上报。

#### 桥协议（`assets/auth_bridge.js`）

| 方向 | 消息 / 函数 | 说明 |
|---|---|---|
| 页面 → 宿主 | `bridge_ready` | 注入脚本就绪 |
| 页面 → 宿主 | `live_info` | 捕获的 `playurl`（HTTPS `.m3u8`）、`defn`、`livepid`、`formats`、`backupurls` |
| 页面 → 宿主 | `playing` / `buffering` / `video_progress` | 出画尺寸、缓冲与 iOS 2 秒心跳 |
| 页面 → 宿主 | `playback_error` / `error` | 播放失败或页面错误提示（不含鉴权 header 或完整 URL） |
| 宿主 → 页面 | `window.__yspApplyLiveQuality(fn)` | 请求切换清晰度 |
| 宿主 → 页面 | `window.__yspPlayBackupUrl(url)` / `window.__yspStopBackupPlayer()` | 启用/停止官方 `backurl_list` 备用 CDN |

完整规范见 [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md)。

</details>

---

## 🧪 验收与限制

<details>
<summary><b>展开查看已验收范围、当前限制与体积参考</b></summary>

- **Android**：Redmi K30S Ultra（`M2007J3SC`，Android 12，arm64）实测 CCTV1/CCTV5、北京卫视、江苏卫视官方播放、CCTV1 备选页与天津卫视 libmpv MediaCodec 硬解；13 组模拟视口完成显示矩阵验收。
- **iOS**：Actions 构建未签名 IPA 并经 Sideloadly 在 iPhone Air 上完成部分频道 120 秒出画复测。
- **Windows**：51 路免费频道中 50 路可播放（46 官方 WebView2 + 4 原生 mpv）；CCTV10 上游版权限制返回 `code=12`。
- **当前限制**：Android 原生白名单目前仅天津卫视；部分上游 TS/H.264 码流在桌面软件解码会出现绿紫块，回退官方播放器正常；Android TV / D-pad / Kiosk / 4K/8K/HDR/AVS3 / `MediaSession` 仍需扩大验收；iOS 央视网网页备选页默认关闭。

| 产物（2026-11-19 arm64） | 字节数 | 约 |
|---|---:|---:|
| `standard` arm64 debug / release unsigned | 32,119,583 / 31,587,300 | 32.1 / 31.6 MB |
| `kiosk` arm64 debug | 32,120,410 | 32.1 MB |
| `standard` arm64 AAB | 15,203,349 | 15.2 MB |
| `standard` universal debug（arm64 + x86_64） | 68,120,196 | 68.1 MB |
| Rust JNI `libysp_core_android.so` arm64 | 574,208 | 0.57 MB |

</details>

---

## ❓ 常见问题

<details>
<summary><b>为什么不直接抓包写死 <code>cKey</code> / <code>token</code>？</b></summary>
官方鉴权参数易变且存在风控；通过隐藏 WebView 让官方 JS 自行鉴权更稳，也遵守不伪造签名的边界。
</details>

<details>
<summary><b>为什么 CCTV10 无法播放？</b></summary>
央视频官方接口返回 `code=12`“应版权方要求，暂停提供直播信号”，属于上游版权限制，不是客户端故障。
</details>

<details>
<summary><b>为什么 Android 调试签名 APK 无法直接覆盖安装？</b></summary>
不同的调试证书签名不兼容；重新安装前需卸载旧包，正式分发请自行配置发布签名。
</details>

<details>
<summary><b>iOS 未签名 IPA 怎么安装？Windows 提示找不到 mpv 怎么办？</b></summary>
iOS 可使用 Sideloadly、AltStore 或 Xcode 自行签名安装（详见 [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md)）。Windows 可安装 mpv 加入 `PATH` 或设置 `YSP_MPV`；未安装时也会自动回退官方 WebView 播放器。
</details>

---

## 🔐 安全与合规

- 不实现 DRM 解密、付费绕过、去广告、地区绕过或接口签名伪造；完整 URL、token、Cookie 不落盘不写日志。
- Android APK 内置的 libmpv/FFmpeg 原生库为 GPL-3.0-or-later 构建（分发前须满足对应许可证义务）；iOS 包不包含 libmpv。
- 本项目没有节目内容分发授权；商业发布前须取得授权并审查 mpv/FFmpeg 许可证与专利。详情见 [docs/COMPLIANCE.md](docs/COMPLIANCE.md) 与 [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md)。

<details>
<summary><b>📚 展开查看完整文档索引</b></summary>

| 文件 | 内容 |
|---|---|
| [docs/LANGUAGE_AND_MODULES.md](docs/LANGUAGE_AND_MODULES.md) | 语言与功能模块选型 |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | 架构与执行边界 |
| [docs/EXECUTION_PLAN.md](docs/EXECUTION_PLAN.md) | 执行计划 |
| [docs/ANDROID_AUTOSTART_AND_PRIORITY.md](docs/ANDROID_AUTOSTART_AND_PRIORITY.md) | Android 开机自启与“最高优先级” |
| [docs/BRIDGE_PROTOCOL.md](docs/BRIDGE_PROTOCOL.md) | 桥协议规范 |
| [docs/PACKAGING_AND_SIZES.md](docs/PACKAGING_AND_SIZES.md) | 打包体积对比 |
| [docs/TEST_PLAN.md](docs/TEST_PLAN.md) | 测试计划 |
| [docs/FEEDBACK.md](docs/FEEDBACK.md) | 使用反馈指南 |
| [docs/COMPLIANCE.md](docs/COMPLIANCE.md) | 合规与内容授权 |
| [docs/FEASIBILITY_AND_SIZES.md](docs/FEASIBILITY_AND_SIZES.md) | 可行性 / 平台选型 / 体积方案 |
| [docs/LIBMPV_ANDROID.md](docs/LIBMPV_ANDROID.md) | Android libmpv 实现与体积 |
| [docs/THIRD_PARTY_NOTICES.md](docs/THIRD_PARTY_NOTICES.md) | 第三方许可证与分发边界 |
| [ios/README.md](ios/README.md) · [ios/SIDELOAD_WINDOWS.md](ios/SIDELOAD_WINDOWS.md) | iOS 构建与 Windows 侧载指南 |

</details>

---

## 🤝 参与贡献与反馈

提交前请先阅读 [使用反馈指南](docs/FEEDBACK.md)，并移除完整 HLS 地址、token、Cookie、Apple ID 与设备标识。

- 🐞 [Bug / 播放问题](https://github.com/shuying-code/ysp-live/issues/new?template=bug_report.yml) · 💡 [功能建议](https://github.com/shuying-code/ysp-live/issues/new?template=feature_request.yml) · ❓ [使用咨询](https://github.com/shuying-code/ysp-live/issues/new?template=question.yml) · 🔐 [私下报告安全漏洞](https://github.com/shuying-code/ysp-live/security/advisories/new)
- 📜 [更新日志](CHANGELOG.md) · 🤝 [贡献指南](CONTRIBUTING.md) · 🔐 [安全政策](SECURITY.md) · ⚖️ [行为准则](CODE_OF_CONDUCT.md) · 📄 [MIT License](LICENSE)

---

<a id="contributors-trends"></a>

## 👥 贡献者与趋势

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
  <p>⭐ 如果 <b>YSP Live</b> 对你有帮助，欢迎点一颗 Star 支持开源开发！</p>
  <p>
    <a href="https://github.com/shuying-code/ysp-live/releases">Releases</a> ·
    <a href="https://github.com/shuying-code/ysp-live/issues">Issues</a> ·
    <a href="https://github.com/shuying-code">更多开源项目 (@shuying-code)</a>
  </p>
</div>

<p align="right">(<a href="#readme-top">⬆ 返回顶部</a>)</p>
