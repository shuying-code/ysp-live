# 架构与执行边界

> 语言分工与选型理由见 [语言与功能模块](LANGUAGE_AND_MODULES.md)。

## 1. 目标

在 Android TV 和 Android 手机上播放央视频 TV 页面内的央视/卫视直播，同时满足：

- 对已验证频道使用原生播放，其他频道允许官方 WebView 兼容回退；
- 页面改签名、改 token 时，尽量不跟着改原生播放器；
- TV 有可用遥控器焦点，手机有全屏/后台播放；
- 能解释并实现普通 Android 应用可用的前台服务和开机自启；
- 对“最高优先级”不作不存在的承诺。

## 2. 分层

```text
┌──────────────────────── 共享 Rust Core ────────────────────────┐
│ ChannelCatalog / ChannelKind / pid 校验                         │
│ BridgeEvent / PlayUrl 结构校验 / URL 租约 / 日志脱敏接口        │
│ EPG URL 构造 / 缓存/重试的扩展点                                │
└──────────────────────────────┬──────────────────────────────────┘
                               │
        ┌──────────────────────┴──────────────────────┐
        │                                             │
┌───────▼──────────────────────┐          ┌───────────▼─────────────────┐
│ Windows 桌面原型             │          │ Android 宿主（Kotlin）       │
│ tao + wry(WebView2)          │          │ PhoneMainActivity           │
│ 初始化脚本拦截 get_live_info │          │ TvMainActivity              │
│ mpv 子进程 / 全屏原生播放    │          │ Compose 不强制；当前用 View │
└──────────────────────────────┘          │ libmpv JNI + TextureView/  │
                                          │ SurfaceView               │
                                          │ WebView 鉴权/官方兼容回退  │
                                          │ mediaPlayback 前台服务     │
                                          └─────────────────────────────┘
```

## 3. 为什么桌面用 mpv，Android 用 libmpv

### 桌面

Windows/Linux 桌面已经有成熟的 mpv/libmpv 分发方式，直接使用 `--fullscreen`、硬件解码和 HLS 重连配置最省时间，适合作为鉴权链路和码流兼容性的 PoC。

### Android

- 已验证频道使用隐藏 WebView 鉴权，最终播放交给 libmpv JNI；其他频道使用官方播放器兼容回退；
- `PlaybackService` 持有 libmpv core，手机 Activity 把 `TextureView` 的 `Surface` 交给它，TV 使用 `SurfaceView`；
- 预编译原生库来自 `libmpv-kotlin-multiplatform` v0.3.0（mpv 0.41、FFmpeg 9.0.1），采用 GPL-3.0-or-later 的 Android 构建；
- `arm64-v8a` 单 ABI 调试包实测约 32.1 MB，release 约 31.6 MB；arm64 AAB 约 15.2 MB；
- 多 ABI universal APK 会把 `x86_64` 也打进去，实测约 68.1 MB，因此发布时优先按 ABI 拆分或使用 AAB；
- libmpv 并不自动保证 4K/8K/AVS3/HDR 硬解优于系统 MediaCodec，必须真机逐路验收。

Media3/ExoPlayer 仍是可替代的原生后端，但当前工程已经移除 Media3 依赖，默认路径是 libmpv。不要把“用原生播放”误解为“必须用浏览器 MSE”。

## 4. 运行序列

```text
用户选台
  │
  ▼
MainActivity 保存 pid，停止或暂停旧播放器
  │
  ▼
AuthWebViewBridge.load(pid)
  │  官方页面 + 官方播放器 JS/WASM
  │  XHR/fetch: /v1/player/get_live_info
  ▼
auth_bridge.js 捕获 data.playurl / data.backurl_list，只回传 HLS URL 和公开元数据
  │
  ▼
Rust/Kotlin 校验：https + host + .m3u8 + 非空
  │
  ├─ 已验证原生频道 → libmpv JNI（Android）/ mpv（Windows）
  │    ├─ 取流后暂停 <video>/<audio> 并暂停 WebView
  │    ├─ 失败：官方备线 → 低清晰度 → 重新加载官方页面鉴权
  │    └─ 已知码流异常 → 不再强行解码
  └─ 其他频道 → 官方 WebView 播放器兼容回退
```

## 5. 桥接实现细节

- `assets/auth_bridge.js` 同时支持：
  - `window.ipc.postMessage`（wry）；
  - `window.YspAndroidBridge.postMessage`（Android `addJavascriptInterface`）；
  - `window.chrome.webview.postMessage`（原生 WebView2 备用）。
- 只匹配 `/v1/player/get_live_info`，不读取 `video.currentSrc`。后者通常是 `blob:`，不能交给原生播放器。
- XHR 和 fetch 都包装；XHR 只在目标 URL 上 `addEventListener("load")`，fetch 只 clone 目标响应。
- 页面 JS 必须早于官方播放器脚本执行；Android 优先使用 `WebViewCompat.addDocumentStartJavaScript`，旧 WebView 在 `onPageStarted` 回退注入，并记录兼容性风险。
- `window.ipc` 只允许 `yangshipin.cn`/子域页面发消息；宿主再次校验消息类型和 HLS 结构，不能信任页面内容。
- URL 不进日志、不进通知、不写 SharedPreferences；只在内存中从桥传到播放器。
- 原生模式拿到 URL 后 JS 将官方视频静音并暂停，宿主再暂停 WebView；页面保留用于后续重新鉴权。
- 官方页首次加载完成后，后续切台调用同一 Vue 页面的 `changeTV()`，保留播放器实例和页面资源。
- 切台期间暂停旧频道媒体，并用页面状态与 `livepid` 双重校验隔离旧取流回调和旧 `playing` 事件。
- 官方兼容模式显示官方页面和播放器，不叠加常驻底栏；单击画面或按电视确认键唤起频道列表，5 秒无操作自动隐藏。
- 频道抽屉右侧显示当天 EPG。节目单接口返回 protobuf，由 `EpgRepository` 原生请求和解析，按 `pid/date` 做进程内缓存；当前节目高亮并自动定位，频道高亮变化时自动加载对应节目单。

## 6. TV/手机 UI

- TV：`TvMainActivity` 强制横屏，使用 `LEANBACK_LAUNCHER`；画面全屏，D-pad 确认键唤起频道列表，上下键选择频道，右键进入节目单，左键返回频道，确认键切台。
- 手机：`PhoneMainActivity` 使用 `LAUNCHER`，原生画面用 `TextureView`，同样支持全屏和后台播放，但不申请 TV 的 HOME 入口。
- 两个入口共享 `BaseLiveActivity`，避免播放、鉴权和自启逻辑分叉。
- 手机仍以横屏全屏直播为主；布局不读死物理分辨率，而是读取当前窗口尺寸。`onConfigurationChanged`、根视图尺寸变化和 WindowInsets 变化都会触发重新测量，因此分屏、自由窗口、折叠展开、显示密度和字体缩放不需要重建 Activity。
- 抽屉宽度以 dp 计算：手机窄窗口使用全屏抽屉，宽屏最多占 80% 且至少保留 200 dp 视频；频道列限制在 188–300 dp，节目单列占剩余空间。TV 面板最多 1100 dp/78%，保留至少 220 dp 视频，频道列为 224–340 dp。
- 列表行高按系统字体缩放计算；频道名和节目单保持单行省略，避免大字体下被固定行高裁切。
- 播放舞台先取当前窗口和挖孔后的可用矩形，再按视频源宽高比计算居中的最大内接 `videoWindow`。原生 `TextureView/SurfaceView` 和官方 WebView 播放器都约束在这个窗口内，源比例不符的屏幕区域留黑，不拉伸、不裁切。
- libmpv 的 `width/height` 与 HTML5 `video.videoWidth/videoHeight` 都上报到 `BaseLiveActivity`；元数据未到时使用 16:9，收到真实比例后立即重算。窗口尺寸变化会调用 libmpv 的 `android-surface-size`，折叠或分屏时不需要重新起播。
- 挖孔安全区约束播放窗口、抽屉和加载提示，但不会给整页加 padding，因此资源比例与屏幕一致时仍可铺满可用区域。
- 当前 UI 使用 Android View 而不是 Compose，减少依赖和首版构建风险；后续可以在不改变 Rust/桥协议的情况下替换为 Compose for TV。

## 7. 进程与生命周期

```text
MainActivity ──bind──► PlaybackService (foreground, mediaPlayback)
     │                         │
     │                         ├─ libmpv core + TextureView/SurfaceView Surface
     │                         └─ Notification + PendingIntent
     │
     └─ AuthWebViewBridge (attached WebView)
              ├─ 原生模式：1x1 鉴权、取流后暂停
              └─ 兼容模式：全屏官方播放器
```

- Activity `onStop` 解绑播放服务但不强制停止播放；通知提供停止入口。
- 服务在前台运行时持有 libmpv core；当前使用普通媒体通知，未接入 MediaSession。
- Activity 重新进入时，如果服务正在播放同一个 `pid`，直接复用；否则重新鉴权。
- WebView 出错、播放器 403/5xx 或 URL 过期时，重新加载官方页面，让官方播放器重新生成 URL。
- 同一份官方 `get_live_info` 响应中的 `backurl_list` 会在内存中保留为主线路之外的官方 CDN 备线，最多 4 条；切换日志只记录主机名。
- 兼容播放器主线路持续 8 秒无媒体时间推进、明确报错或音画异常时，先尝试跳到直播沿，再切换官方备线，之后才降清晰度/重新鉴权；单次 `buffering` 事件不触发重连。
- 备线激活时原页面 `<video>/<audio>` 全部暂停静音，只保留一个非静音备线 `<video>`；`playing/buffering` 消息标记 `backup`，避免状态回跳和双音轨。
- 原生 libmpv 以媒体时间连续 6 秒不推进作为卡顿，以 `avsync` 绝对值持续 3 秒超过 1.5 秒作为音画异常；恢复动作采用跳到直播沿、重新加载、备线和低清晰度的顺序。
- 央视网页 `tv.cctv.com/.../m/` 兜底需要 Widevine，Android WebView 实测返回 `Unsupported keySystem or supported configuration`；Android/iOS 均默认关闭该兜底，避免把无画面的网页当作备线。

## 8. 频道目录

`assets/channels.json` 是按 2026-11-19 页面快照生成的种子，当前 64 路：

- 央视 40 路；
- 卫视 24 路；
- 字段包括 `channelName`、`pid`、`streamId`、`channelType`、`payType`、`isVip`、`is4K`。

正式版本应从官方页面或授权 API 刷新，不要依赖这份快照的长期有效性。播放鉴权仍以官方 WebView 为准。

## 9. 安全边界

- WebView 导航白名单：`yangshipin.cn`/子域、`cctv.com`/子域；其他链接拦截。
- PlayURL 白名单：HTTPS、主机非空、路径以 `.m3u8` 结尾。
- 不保存完整播放 URL；不把 token/query 写入日志或崩溃上报。
- 不开启 WebView 文件访问、内容访问和外部窗口。
- 不尝试解密 DRM，不绕过付费、地区、广告或会员限制。
- 上游内容授权和 mpv/FFmpeg 许可证审查是发布前置条件。

