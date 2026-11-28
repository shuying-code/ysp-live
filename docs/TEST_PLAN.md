# 测试计划

## 1. 核心测试

```powershell
$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA 'ysp-live\cargo-target'
cargo test -p ysp-core
```

覆盖：

- 64 路频道目录、40 央视 + 24 卫视；
- 重复/非法 pid 拒绝；
- 真实样式桥 JSON 解析；
- `javascript:`、`file:`、非 HLS 拒绝；
- Debug 脱敏；
- URL 租约过期；
- EPG URL 和日期校验。
- 当天节目单 protobuf 解析、当前节目高亮、缓存命中、网络失败重试提示。
- 频道方向键切换时节目单同步刷新；右键进入节目单、左键返回频道。

## 2. Windows 原型

### 编译

```powershell
cargo clippy -p ysp-core -p ysp-desktop --all-targets -- -D warnings
cargo test -p ysp-core -p ysp-desktop
cargo build --release -p ysp-desktop
```

### CLI 与错误路径

- `--help`、`--list-channels` 返回 0，且不受错误的 `YSP_RUN_SECONDS` 影响；
- 非法频道、非法 PID、非 HTTPS/外域 URL、非法秒数、未知参数和缺少参数值返回 1；
- `YSP_RUN_SECONDS=abc` 返回 1，不弹出 GUI 错误框；
- `YSP_MPV` 指向不存在的文件时弹出“YSP Live 启动失败”，正文包含路径和日志位置；
- 用立即退出并返回非零的假 mpv 依次触发 fhd → shd → hd，三次都失败后弹出“YSP Live 播放失败”。

### 取流冒烟

```powershell
$env:YSP_MPV = 'F:\codex工作区\wallpaper-rs\bundled-mpv\mpv.exe'
cargo run -p ysp-desktop -- --channel CCTV1 --run-seconds 30
```

检查 `%LOCALAPPDATA%\ysp-live\ysp-live.log`：

- 有 `WebView2 已创建`；
- 有 `bridge_ready` 或 `live_info`；
- 加密频道有 `使用官方播放器`；`encrypt=0` 的原生频道有 `开始原生播放`；
- 没有完整 `playurl`、`ysign`、`token`。

如果隐藏 WebView 没有触发官方播放器：

```powershell
cargo run -p ysp-desktop -- --channel CCTV1 --debug-visible
```

观察页面是否加载、是否需要点击播放按钮；记录 WebView2 Runtime 版本。

### 桌面交互

- 鼠标在播放画面内移动或单击画面时，左侧频道/节目单、右上角“缩小 / 全屏 / 退出”和右下角清晰度同时显示，并按当前播放窗口重新定位；
- 再次单击视频区域收起；控件区域静止 5 秒自动收起；
- 抽屉高亮当前频道并自动滚动到当前行，右侧节目单高亮当前节目；
- 选台后抽屉保持显示，节目单刷新，新频道重新取流；官方↔原生切换期间保留旧画面直到新播放器可见，桌面暴露帧必须为 0；
- `Esc` 只收起控件；`Ctrl+Q` 和右上角“退出”结束应用并清理其子播放器；
- `缩小` 切换普通窗口并让控件跟随窗口边界，`全屏` 回到无边框全屏；
- 右下角清晰度可从 1080P 切到 720P/540P，日志应出现新的 `get_live_info` 清晰度且画面尺寸同步变化；
- 播放期间关闭该 mpv 窗口会触发下一清晰度，不应误判为整个应用退出；
- 稳定播放时 WebView2 不再抢占音频，只有当前 mpv 会话有非零音频峰值；
- 应用日志不出现完整播放 URL、`ysign` 或 `token`。

### 码流抽样

- CCTV1；
- CCTV5；
- CCTV8K；
- 天津卫视；
- 北京卫视；
- 至少一个需要登录/VIP 的频道，确认取不到地址时会在 60 秒超时后提示，而不是永久无窗口等待。

### 2026-11-28 全量结果

- 除天津卫视外的 50 路：49 路通过，CCTV10 因央视频官方接口 `code=12` 版权限制失败；
- 天津卫视单独复测通过，原生 mpv `avsync=0.000s`，音视频进度差 0.0473 秒；
- 官方频道通过 CDP 检查播放时间、音频解码字节和视频帧持续增长，截图非黑非绿；原生频道通过 mpv IPC 检查 `time-pos`、`audio-pts`、`avsync`、音轨和输出设备；
- 天津→北京、北京→天津均 1920x1080，桌面暴露帧为 0。

### 未覆盖

- 多显示器/混合 DPI、Windows 7、无 WebView2 Runtime 的干净机器、长时间稳定性和弱网切换仍需单独验收。

## 3. Android 静态构建

```powershell
$env:ANDROID_HOME = 'C:\Android\Sdk'
$env:ANDROID_NDK_HOME = 'C:\Android\Sdk\ndk\26.1.10909125'
$env:JAVA_HOME = 'D:\app\jdk-17.0.20.8-hotspot'
cd android
.\gradlew.bat :app:assembleStandardDebug -PyspAbi=arm64-v8a
.\gradlew.bat :app:assembleKioskRelease -PyspAbi=arm64-v8a
```

检查：

- 两个 APK 都能安装；
- TV APK 在 Leanback 启动器可见；
- 手机 APK 在桌面可见；
- Kiosk 版在系统 HOME 选择器可见；
- 当前 APK 应包含 `lib/arm64-v8a/libysp_core_android.so`、`libmpv.so` 和 `libmpvkt_jni.so`；
- `NativeCore.isNativeLoaded` 为 true；
- 如果故意移除 Rust JNI，Kotlin 校验回退不应阻止 UI 启动，但 libmpv 播放仍依赖原生库。

## 4. Android 真机

### 显示适配矩阵

先安装 `standardDebug` 并连接一台自然方向为竖屏的 Android 手机，然后运行：

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\test-display-matrix.ps1
```

脚本会保存原始 `wm size/density`，逐个切换目标视口、启动应用，先截图纯播放窗口，再打开频道抽屉截图；正常或异常退出都会恢复原设置。默认覆盖：

| 场景 | 横屏窗口 | 目标 dp |
|---|---:|---:|
| 16:9 入门/旧款 | 1920×1080 | 698×393 |
| 18:9 全面屏 | 2160×1080 | 785×393 |
| 19.5:9 旗舰机 | 2340×1080 | 851×393 |
| 20:9 主流小米/Redmi | 2400×1080 | 873×393 |
| 21:9 超宽手机 | 2520×1080 | 916×393 |
| 22:9 超长屏 | 2640×1080 | 960×393 |
| 折叠屏外屏 | 2268×832 | 864×317 |
| 折叠屏内屏近方形 | 2160×1920 | 785×698 |
| 折叠屏内屏 7:5 | 2440×2268 | 930×864 |
| 3:2 Android 平板 | 2400×1600 | 1200×800 |
| 16:10 平板 | 2560×1600 | 1280×800 |
| 4:3 平板/桌面模式 | 2048×1536 | 1024×768 |
| 小窗/分屏 | 1200×672 | 457×256 |

检查项：

- 覆盖层不越过挖孔安全区，播放窗口居中最大化并避开挖孔；
- 当前频道始终居中，频道列不挤压节目单到不可读，长名称使用省略而不是裁切；
- 布局日志的“窗口/面板/频道列/行高/安全区”与视口一致；
- “播放窗口/WxH @ x,y/舞台”日志中的窗口尺寸不超过舞台，宽高比与源一致；20:9 等超宽屏播放 16:9 源时左右留黑，折叠内屏等近方形窗口上下留黑；
- 运行中直接改窗口尺寸时进程 PID 不变，`YspMpv` 日志出现新的 `调整 Surface: WxH`；
- 原生频道（天津卫视）和官方播放器都保持源宽高比，折叠内屏上下留黑但不变形。

矩阵只是在一台手机上模拟窗口，不替代三星、华为、小米、OPPO、vivo、荣耀等品牌真机，也不覆盖半折叠 flex 模式、桌面模式和厂商铰链/圆角实现。

### 基础

- 冷启动 20 次无崩溃；
- 切换频道 100 次；
- 返回键/遥控返回键行为正确；
- 通知停止、重新鉴权、设置保存；
- 传感器横屏旋转、分屏/自由窗口、折叠展开/合拢、待机/唤醒；
- 锁屏播放（手机）和 HDMI 切换（TV）。

### 网络

- Wi-Fi 50 Mbps 首帧 < 5 s；
- 4G/5G 默认清晰度降低；
- 断网 30 s 恢复；
- CDN 403/404；
- URL 过期后重新鉴权；
- DNS 污染/代理/企业证书不绕过。

### 生命周期

- Activity 重建后复用播放器；
- 后台 30 分钟后返回；
- 系统回收 WebView 渲染进程；
- 系统回收播放服务；
- 低内存设备；
- 播放 8 小时；
- 温度/功耗；
- 4K/8K/AVC/HEVC/AVS3/HDR 逐路记录。

## 5. 开机自启专项

按 `ANDROID_AUTOSTART_AND_PRIORITY.md` 的设备矩阵记录：

- 冷启动是否进入 Activity；
- 如果失败，前台服务是否启动；
- 如果服务也失败，通知是否出现；
- 用户点击通知能否进入；
- 锁屏/待机后是否继续；
- 被“强行停止”后是否还能收到 BOOT_COMPLETED；
- Kiosk 版设为默认 HOME 后是否开机直达；
- Device Owner + Lock Task 的退出路径。

不把“某一次真机成功”写成“所有 Android 都能自启”。

## 6. 发布前

- `cargo fmt --check`；
- `cargo clippy`（可选，先处理项目自身问题）；
- Android lint；
- APK/AAB 签名；
- 隐私政策；
- 内容授权；
- 许可证和第三方通知；
- 崩溃上报脱敏；
- 灰度/回滚。

## 7. 2026-11-21 双端逐频道验收

### Android

```powershell
powershell -ExecutionPolicy Bypass -File .\work\test-android-channels.ps1 `
  -OutputRoot work\postfix-channel-matrix
```

结论：

- 51 路免费频道（27 央视 + 24 卫视）逐路冷启动；
- 45 路主矩阵实拍帧哈希变化，6 路在补测中实拍帧哈希变化，合计 51/51 至少一次真播放；
- 主矩阵起播 4.1–7.4 秒；补测 4.9–5.7 秒；
- 当次官方取流为 51/51 返回 1 条 `backurl_list` 备线；
- 单次 `buffering` 事件不重连；强制主播放器持续不推进后，先恢复直播沿，再切官方备线；
- 备线激活时原 `<video>` 为 `paused=true/muted=true`，备线为 `paused=false/muted=false`，只有一条非静音视频；
- 备线激活后从频道列表切到 CCTV2，`#yspBackupVideo` 被销毁，`#app` 恢复显示，CCTV2 单视频继续播放，两张间隔截图哈希不同。

### iPhone

```powershell
.\work\ios-tools\Scripts\python.exe .\work\test-ios-channels.py `
  --wait 35 --retest-low-diff-from work/ios-channel-matrix/summary.json `
  --output work/ios-channel-retest
```

后续对仍缓冲的频道分别做 70 秒、90 秒和 120 秒复测。判定要求截图像素发生变化且不是居中加载图标/文字；14 秒基线中约 1.23/14.58% 的变化是加载动画，不能算真播放。

结论：

- 已安装基线 IPA 在 51 路免费频道中 48 路至少一次实拍真播放；
- 26/27 央视通过，CCTV9 失败；
- 22/24 卫视通过，海南卫视、山东卫视失败；
- CCTV9、海南卫视、山东卫视在 120 秒复测中仍为加载图标或加载文字；
- 江苏卫视在 90 秒仍缓冲，120 秒复测出画，因此保留为通过；
- 本轮测试的是旧基线 IPA；Swift 新增官方备线逻辑尚未编译/侧载，必须另做 macOS 构建和真机复测。

### 边界

- 这是单设备、单网络、单轮次验证，不等同于 8 小时稳定性、弱网、4G/5G、CDN 故障或各运营商矩阵；
- Android 的备线自动切换已实测；iOS 新备线逻辑仅静态审查；
- 未量化验证亚秒级唇音同步；只验证了单音轨、媒体时间推进和卡顿恢复路径；
- 上游码流错误、DRM 不兼容、CDN 长时间不可用不能由客户端彻底修复。

