use anyhow::{bail, Context, Result}; // 引入模块 anyhow::
use std::collections::{HashMap, VecDeque}; // 引入模块 std::collections::
use std::sync::atomic::{AtomicBool, Ordering}; // 引入模块 std::sync::atomic::
use std::sync::mpsc::{self, Sender}; // 引入模块 std::sync::mpsc::
use std::sync::{Arc, Mutex}; // 引入模块 std::sync::
use std::thread; // 引入模块 std::thread
use std::time::{Duration, Instant}; // 引入模块 std::time::
use tao::dpi::{LogicalSize, PhysicalPosition, PhysicalSize}; // 引入模块 tao::dpi::
use tao::event::{Event, WindowEvent}; // 引入模块 tao::event::
use tao::event_loop::{ControlFlow, EventLoop}; // 引入模块 tao::event_loop::
#[cfg(windows)] // 条件编译属性
use tao::platform::windows::{WindowBuilderExtWindows, WindowExtWindows}; // 引入模块 tao::platform::windows::
#[cfg(target_os = "linux")]
use tao::platform::unix::{WindowBuilderExtUnix, WindowExtUnix};
use tao::window::{Fullscreen, Window, WindowBuilder}; // 引入模块 tao::window::
use url::Url; // 引入模块 url::Url
use wry::{NewWindowResponse, PermissionResponse, WebView, WebViewBuilder}; // 引入模块 wry::
use ysp_core::{
    formats_high_to_low, is_allowed_official_host, is_yangshipin_pid, BridgeEvent, Channel,
    ChannelCatalog, ChannelSource, LiveInfo, StreamFormat,
}; // 引入模块 ysp_core::

use ysp_core::domain::transition; // 引入模块 ysp_core::domain::transition
use ysp_desktop_mpv::logging; // 引入模块 ysp_desktop_mpv::logging
use ysp_desktop_mpv::mpv::MpvController; // 引入模块 ysp_desktop_mpv::mpv::MpvController
#[cfg(windows)]
use ysp_desktop_ui::click::{ // 引入模块 ysp_desktop_ui::click::
    cursor_inside_window, cursor_over_any_process, cursor_over_process, foreground_belongs_to,
    ClickWatcher,
}; // 结束代码块
use ysp_desktop_ui::controls::{self, ControlsMessage}; // 引入模块 ysp_desktop_ui::controls::
use ysp_desktop_ui::drawer::{self, DrawerMessage, DrawerState}; // 引入模块 ysp_desktop_ui::drawer::
use ysp_desktop_ui::guide::{self, EpgProgram}; // 引入模块 ysp_desktop_ui::guide::

const DEFAULT_START_URL: &str = "https://yangshipin.cn/tv/home?pid=600152137"; // 定义常量 DEFAULT_START_URL
const QUALITY_REQUEST_TIMEOUT: Duration = Duration::from_secs(10); // 定义常量 QUALITY_REQUEST_TIMEOUT
const EVENT_POLL_INTERVAL: Duration = Duration::from_millis(16); // 定义常量 EVENT_POLL_INTERVAL
const OVERLAY_TRACK_INTERVAL: Duration = Duration::from_millis(50); // 定义常量 OVERLAY_TRACK_INTERVAL
const OVERLAY_AUTO_HIDE: Duration = Duration::from_secs(5); // 定义常量 OVERLAY_AUTO_HIDE
const LIVE_INFO_TIMEOUT: Duration = Duration::from_secs(60); // 定义常量 LIVE_INFO_TIMEOUT
const TRANSITION_TIMEOUT: Duration = Duration::from_secs(20); // 定义常量 TRANSITION_TIMEOUT
const TRANSITION_NATIVE_SETTLE: Duration = Duration::from_millis(900); // 定义常量 TRANSITION_NATIVE_SETTLE
const TRANSITION_RAISE_INTERVAL: Duration = Duration::from_millis(250); // 定义常量 TRANSITION_RAISE_INTERVAL
const MAX_BRIDGE_MESSAGE_LEN: usize = 256 * 1024; // 定义常量 MAX_BRIDGE_MESSAGE_LEN

#[cfg(not(windows))]
const DESKTOP_INTERACTION_SCRIPT: &str = r#"
(function () {
  if (window.__yspDesktopInteractionInstalled) return;
  window.__yspDesktopInteractionInstalled = true;
  var lastX = -1;
  var lastY = -1;
  var lastSent = 0;
  function send(type) {
    try {
      if (window.ipc && typeof window.ipc.postMessage === "function") {
        window.ipc.postMessage(JSON.stringify({ type: type }));
      }
    } catch (_) {}
  }
  document.addEventListener("mousemove", function (event) {
    var now = Date.now();
    if (now - lastSent < 250) return;
    if (lastX >= 0 && Math.abs(event.clientX - lastX) < 3 && Math.abs(event.clientY - lastY) < 3) {
      return;
    }
    lastX = event.clientX;
    lastY = event.clientY;
    lastSent = now;
    send("host_pointer");
  }, { capture: true, passive: true });
  document.addEventListener("mousedown", function (event) {
    if (event.button === 0) send("host_click");
  }, { capture: true, passive: true });
  document.addEventListener("keydown", function (event) {
    if (event.key === "Escape") send("host_escape");
    if ((event.ctrlKey || event.metaKey) && String(event.key || "").toLowerCase() === "q") {
      send("host_exit");
    }
  }, true);
})();
"#;

#[cfg(not(windows))]
#[derive(Debug, Clone, Copy)]
enum HostUiSignal {
    Pointer,
    Click,
    Escape,
    Exit,
}

#[cfg(not(windows))]
fn parse_host_ui_signal(raw: &str) -> Option<HostUiSignal> {
    let value: serde_json::Value = serde_json::from_str(raw).ok()?;
    match value.get("type")?.as_str()? {
        "host_pointer" => Some(HostUiSignal::Pointer),
        "host_click" => Some(HostUiSignal::Click),
        "host_escape" => Some(HostUiSignal::Escape),
        "host_exit" => Some(HostUiSignal::Exit),
        _ => None,
    }
}

fn build_webview(builder: WebViewBuilder<'_>, window: &Window) -> wry::Result<WebView> {
    #[cfg(target_os = "linux")]
    {
        use wry::WebViewBuilderExtUnix;
        if let Some(vbox) = window.default_vbox() {
            builder.build_gtk(vbox)
        } else {
            builder.build_gtk(window.gtk_window())
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        builder.build(window)
    }
}

fn is_cursor_inside_window(window: &Window) -> bool {
    #[cfg(windows)]
    {
        cursor_inside_window(window.hwnd())
    }
    #[cfg(not(windows))]
    {
        let _ = window;
        false
    }
}

static GUI_STARTED: AtomicBool = AtomicBool::new(false); // 定义静态变量 GUI_STARTED

pub fn gui_started() -> bool { // 定义公开函数 gui_started
    GUI_STARTED.load(Ordering::Relaxed) // 执行语句
} // 结束代码块

#[derive(Debug)] // 派生常用特征实现
struct Config { // 定义结构体 Config
    start_url: String, // 字段/参数 start_url
    visible: bool, // 字段/参数 visible
    run_seconds: Option<u64>, // 字段/参数 run_seconds
} // 结束代码块

#[derive(Clone, Copy, Debug, PartialEq)] // 派生常用特征实现
struct ScreenBounds { // 定义结构体 ScreenBounds
    x: i32, // 字段/参数 x
    y: i32, // 字段/参数 y
    width: u32, // 字段/参数 width
    height: u32, // 字段/参数 height
    scale: f64, // 字段/参数 scale
} // 结束代码块

#[derive(Clone, Copy)] // 派生常用特征实现
struct ViewContext<'a> { // 定义结构体 ViewContext
    auth_window: &'a Window, // 字段/参数 auth_window
    screen: ScreenBounds, // 字段/参数 screen
    bridge_visible: bool, // 字段/参数 bridge_visible
} // 结束代码块

struct Inbox<T> { // 定义结构体 Inbox
    events: Mutex<VecDeque<T>>, // 字段/参数 events
} // 结束代码块

impl<T> Inbox<T> { // 实现方法或特征
    fn new() -> Self { // 定义函数 new
        Self { // 构造或分支 Self
            events: Mutex::new(VecDeque::new()), // 字段/参数 events
        } // 结束代码块
    } // 结束代码块

    fn push(&self, event: T) { // 定义函数 push
        if let Ok(mut events) = self.events.lock() { // 模式匹配条件分支
            events.push_back(event); // 执行语句
        } // 结束代码块
    } // 结束代码块

    fn pop(&self) -> Option<T> { // 定义函数 pop
        self.events.lock().ok()?.pop_front() // 执行语句
    } // 结束代码块

    fn clear(&self) { // 定义函数 clear
        if let Ok(mut events) = self.events.lock() { // 模式匹配条件分支
            events.clear(); // 执行语句
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

struct EpgResult { // 定义结构体 EpgResult
    generation: u64, // 字段/参数 generation
    pid: String, // 字段/参数 pid
    result: std::result::Result<Vec<EpgProgram>, String>, // 字段/参数 result
} // 结束代码块

struct AwaitingQuality { // 定义结构体 AwaitingQuality
    definition: String, // 字段/参数 definition
    started_at: Instant, // 字段/参数 started_at
} // 结束代码块

#[derive(Default)] // 派生常用特征实现
struct TransitionState { // 定义结构体 TransitionState
    active: bool, // 字段/参数 active
    started_at: Option<Instant>, // 字段/参数 started_at
    last_raised_at: Option<Instant>, // 字段/参数 last_raised_at
} // 结束代码块

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)] // 派生常用特征实现
enum PlaybackMode { // 定义枚举 PlaybackMode
    #[default] // 标记默认枚举分支
    Native, // 构造或分支 Native
    Official, // 构造或分支 Official
} // 结束代码块

#[derive(Default)] // 派生常用特征实现
struct QualityFlow { // 定义结构体 QualityFlow
    ladder: Vec<StreamFormat>, // 字段/参数 ladder
    index: Option<usize>, // 字段/参数 index
    awaiting: Option<AwaitingQuality>, // 字段/参数 awaiting
    mpv_expected: bool, // 字段/参数 mpv_expected
    played_any: bool, // 字段/参数 played_any
    native_mode: Option<bool>, // 字段/参数 native_mode
    mode: PlaybackMode, // 字段/参数 mode
    official_fullscreen: bool, // 字段/参数 official_fullscreen
    official_pending: bool, // 字段/参数 official_pending
    official_playing: bool, // 字段/参数 official_playing
    official_started_at: Option<Instant>, // 字段/参数 official_started_at
    native_started_at: Option<Instant>, // 字段/参数 native_started_at
    encrypt: Option<i64>, // 字段/参数 encrypt
} // 结束代码块

impl QualityFlow { // 实现方法或特征
    fn reset(&mut self) { // 定义函数 reset
        let mode = self.mode; // 绑定变量 mode
        let official_fullscreen = self.official_fullscreen; // 绑定变量 official_fullscreen
        *self = Self { // 赋值 *self
            mode, // 传入或列举 mode
            official_fullscreen, // 传入或列举 official_fullscreen
            ..Self::default() // 链式调用
        }; // 结束代码块
    } // 结束代码块
} // 结束代码块

pub fn run() -> Result<()> { // 定义公开函数 run
    logging::init(); // 字段/参数 logging
    if let Some(path) = logging::log_path() { // 模式匹配条件分支
        logging::info(&format!("日志文件：{}", path.display())); // 字段/参数 logging
    } // 结束代码块
    let config = Config::parse()?; // 绑定变量 config
    GUI_STARTED.store(true, Ordering::Relaxed); // 执行语句
    let catalog = ChannelCatalog::bundled().context("读取内置频道失败")?; // 绑定变量 catalog
    let initial_pid = pid_from_url(&config.start_url); // 绑定变量 initial_pid
    let drawer_html = drawer::build_html(&catalog, &guide::today_label(), initial_pid.as_deref())?; // 绑定变量 drawer_html
    logging::info(&format!( // 字段/参数 logging
        "YSP Live 原型启动；WebView={}；mpv={}", // 执行语句
        if config.visible { "可见" } else { "隐藏" }, // 条件判断
        ysp_desktop_mpv::mpv::locate_mpv() // 字段/参数 ysp_desktop_mpv
            .map(|path| path.display().to_string()) // 映射转换值
            .unwrap_or_else(|| "未找到".to_string()) // 调用方法 unwrap_or_else
    )); // 执行语句

    let event_loop = EventLoop::new(); // 绑定变量 event_loop
    let main_window_builder = WindowBuilder::new() // 绑定变量 window
        .with_title("YSP Live Auth Bridge") // 调用方法 with_title
        .with_inner_size(LogicalSize::new( // 调用方法 with_inner_size
            if config.visible { 960.0 } else { 2.0 }, // 条件判断
            if config.visible { 540.0 } else { 2.0 }, // 条件判断
        )) // 执行语句
        .with_visible(config.visible) // 调用方法 with_visible
        .with_decorations(config.visible); // 调用方法 with_decorations
    #[cfg(target_os = "linux")]
    let main_window_builder = main_window_builder.with_cursor_moved_event(true);
    let window = main_window_builder
        .build(&event_loop) // 调用方法 build
        .context("创建窗口失败")?; // 错误处理与转换

    if !config.visible { // 条件判断
        window.set_visible(false); // 执行语句
    } // 结束代码块

    let mut mpv = MpvController::new(); // 声明可变变量 mpv
    if std::env::var_os("YSP_MPV").is_some() {
        ysp_desktop_mpv::mpv::assert_mpv_available(&mpv)?;
    } else if mpv.executable().is_none() {
        logging::warn("未检测到 mpv，将自动使用内置官方播放器播放全部频道（安装 mpv 或设置 YSP_MPV 可启用原生播放）");
    }

    let screen = screen_bounds(&event_loop); // 绑定变量 screen
    let (drawer_position, drawer_size) = drawer_geometry(screen); // 解构绑定变量
    let drawer_builder = WindowBuilder::new() // 声明可变变量 drawer_builder
        .with_title("YSP Live 频道") // 调用方法 with_title
        .with_inner_size(drawer_size) // 调用方法 with_inner_size
        .with_position(drawer_position) // 调用方法 with_position
        .with_visible(false) // 调用方法 with_visible
        .with_focused(false) // 调用方法 with_focused
        .with_decorations(false) // 调用方法 with_decorations
        .with_resizable(false) // 调用方法 with_resizable
        .with_always_on_top(true); // 调用方法 with_always_on_top
    #[cfg(any(windows, target_os = "linux"))] // 条件编译属性
    let drawer_builder = drawer_builder.with_skip_taskbar(true); // 赋值 drawer_builder
    let drawer_window = drawer_builder // 绑定变量 drawer_window
        .build(&event_loop) // 调用方法 build
        .context("创建频道抽屉窗口失败")?; // 错误处理与转换
    drawer_window.set_visible(false); // 执行语句
    let drawer_window_id = drawer_window.id(); // 绑定变量 drawer_window_id

    let (controls_position, controls_size) = controls_geometry(screen); // 解构绑定变量
    let controls_builder = WindowBuilder::new() // 声明可变变量 controls_builder
        .with_title("YSP Live 控制") // 调用方法 with_title
        .with_inner_size(controls_size) // 调用方法 with_inner_size
        .with_position(controls_position) // 调用方法 with_position
        .with_visible(false) // 调用方法 with_visible
        .with_focused(false) // 调用方法 with_focused
        .with_decorations(false) // 调用方法 with_decorations
        .with_resizable(false) // 调用方法 with_resizable
        .with_always_on_top(true); // 调用方法 with_always_on_top
    #[cfg(any(windows, target_os = "linux"))] // 条件编译属性
    let controls_builder = controls_builder.with_skip_taskbar(true); // 赋值 controls_builder
    let controls_window = controls_builder // 绑定变量 controls_window
        .build(&event_loop) // 调用方法 build
        .context("创建右上角控制条窗口失败")?; // 错误处理与转换
    controls_window.set_visible(false); // 执行语句
    let controls_window_id = controls_window.id(); // 绑定变量 controls_window_id

    let (quality_position, quality_size) = quality_geometry(screen); // 解构绑定变量
    let quality_builder = WindowBuilder::new() // 声明可变变量 quality_builder
        .with_title("YSP Live 清晰度") // 调用方法 with_title
        .with_inner_size(quality_size) // 调用方法 with_inner_size
        .with_position(quality_position) // 调用方法 with_position
        .with_visible(false) // 调用方法 with_visible
        .with_focused(false) // 调用方法 with_focused
        .with_decorations(false) // 调用方法 with_decorations
        .with_resizable(false) // 调用方法 with_resizable
        .with_always_on_top(true); // 调用方法 with_always_on_top
    #[cfg(any(windows, target_os = "linux"))] // 条件编译属性
    let quality_builder = quality_builder.with_skip_taskbar(true); // 赋值 quality_builder
    let quality_window = quality_builder // 绑定变量 quality_window
        .build(&event_loop) // 调用方法 build
        .context("创建右下角清晰度窗口失败")?; // 错误处理与转换
    quality_window.set_visible(false); // 执行语句
    let quality_window_id = quality_window.id(); // 绑定变量 quality_window_id

    let transition_builder = WindowBuilder::new() // 声明可变变量 transition_builder
        .with_title("YSP Live 切换") // 调用方法 with_title
        .with_inner_size(PhysicalSize::new(screen.width, screen.height)) // 调用方法 with_inner_size
        .with_position(PhysicalPosition::new(screen.x, screen.y)) // 调用方法 with_position
        .with_visible(false) // 调用方法 with_visible
        .with_focused(false) // 调用方法 with_focused
        .with_focusable(false) // 调用方法 with_focusable
        .with_decorations(false) // 调用方法 with_decorations
        .with_resizable(false) // 调用方法 with_resizable
        .with_always_on_top(true); // 调用方法 with_always_on_top
    #[cfg(any(windows, target_os = "linux"))] // 条件编译属性
    let transition_builder = transition_builder.with_skip_taskbar(true); // 赋值 transition_builder
    let transition_window = transition_builder // 绑定变量 transition_window
        .build(&event_loop) // 调用方法 build
        .context("创建切台过渡窗口失败")?; // 错误处理与转换
    transition_window.set_visible(false); // 执行语句

    let inbox = Arc::new(Inbox::new()); // 绑定变量 inbox
    let handler_inbox = Arc::clone(&inbox); // 绑定变量 handler_inbox
    #[cfg(not(windows))]
    let host_ui_inbox = Arc::new(Inbox::new());
    #[cfg(not(windows))]
    let handler_host_ui_inbox = Arc::clone(&host_ui_inbox);
    let ipc = move |request: wry::http::Request<String>| { // 绑定变量 ipc
        let raw = request.body(); // 绑定变量 raw
        if raw.len() > MAX_BRIDGE_MESSAGE_LEN { // 条件判断
            logging::warn("拒绝过大的鉴权桥消息"); // 字段/参数 logging
            return; // 返回结果
        } // 结束代码块
        if !is_allowed_bridge_source(request.uri().to_string().as_str()) { // 条件判断
            logging::warn("拒绝来源不在白名单内的鉴权桥消息"); // 字段/参数 logging
            return; // 返回结果
        } // 结束代码块
        #[cfg(not(windows))]
        if let Some(signal) = parse_host_ui_signal(raw) {
            handler_host_ui_inbox.push(signal);
            return;
        }
        match BridgeEvent::from_ipc(raw) { // 模式匹配分支
            Ok(event) => handler_inbox.push(event), // 返回成功结果
            Err(error) => { // 返回错误结果
                logging::error(&format!("拒绝桥消息: {error}")); // 字段/参数 logging
            } // 结束代码块
        } // 结束代码块
    }; // 结束代码块

    #[cfg(windows)]
    let init_script = include_str!("../../../../assets/auth_bridge.js");
    #[cfg(not(windows))]
    let init_script = format!(
        "{}\n{}",
        include_str!("../../../../assets/auth_bridge.js"),
        DESKTOP_INTERACTION_SCRIPT
    );

    let builder = WebViewBuilder::new() // 绑定变量 builder
        .with_url(&config.start_url) // 调用方法 with_url
        .with_autoplay(true) // 调用方法 with_autoplay
        .with_initialization_script(init_script) // 调用方法 with_initialization_script
        .with_ipc_handler(ipc) // 调用方法 with_ipc_handler
        .with_navigation_handler(|url| is_allowed_auth_navigation(&url)) // 调用方法 with_navigation_handler
        .with_permission_handler(|_| PermissionResponse::Deny) // 调用方法 with_permission_handler
        .with_new_window_req_handler(|_, _| NewWindowResponse::Deny) // 调用方法 with_new_window_req_handler
        .with_download_started_handler(|_, _| false); // 调用方法 with_download_started_handler

    let webview = build_webview(builder, &window).context("创建 WebView 失败")?; // 绑定变量 webview
    logging::info("WebView 已创建，等待官方播放器鉴权"); // 字段/参数 logging

    let drawer_inbox = Arc::new(Inbox::new()); // 绑定变量 drawer_inbox
    let drawer_handler_inbox = Arc::clone(&drawer_inbox); // 绑定变量 drawer_handler_inbox
    let drawer_ipc = move |request: wry::http::Request<String>| { // 绑定变量 drawer_ipc
        drawer_handler_inbox.push(request.body().clone()); // 执行语句
    }; // 结束代码块
    let drawer_webview = build_webview(
        WebViewBuilder::new()
            .with_html(drawer_html)
            .with_ipc_handler(drawer_ipc),
        &drawer_window,
    )
    .context("创建频道抽屉 WebView 失败")?;

    let controls_inbox = Arc::new(Inbox::new()); // 绑定变量 controls_inbox
    let controls_handler_inbox = Arc::clone(&controls_inbox); // 绑定变量 controls_handler_inbox
    let controls_ipc = move |request: wry::http::Request<String>| { // 绑定变量 controls_ipc
        controls_handler_inbox.push(request.body().clone()); // 执行语句
    }; // 结束代码块
    let controls_webview = build_webview(
        WebViewBuilder::new()
            .with_html(controls::build_actions_html())
            .with_ipc_handler(controls_ipc),
        &controls_window,
    )
    .context("创建右上角控制条 WebView 失败")?;
    let quality_handler_inbox = Arc::clone(&controls_inbox); // 绑定变量 quality_handler_inbox
    let quality_ipc = move |request: wry::http::Request<String>| { // 绑定变量 quality_ipc
        quality_handler_inbox.push(request.body().clone()); // 执行语句
    }; // 结束代码块
    let quality_webview = build_webview(
        WebViewBuilder::new()
            .with_html(controls::build_quality_html())
            .with_ipc_handler(quality_ipc),
        &quality_window,
    )
    .context("创建右下角清晰度 WebView 失败")?;
    let transition_webview = build_webview(
        WebViewBuilder::new().with_html(transition::build_html()),
        &transition_window,
    )
    .context("创建切台过渡页面失败")?;
    logging::info("桌面交互已就绪：移动鼠标显示左侧频道、右上角按钮与右下角清晰度"); // 字段/参数 logging

    let deadline = config // 绑定变量 deadline
        .run_seconds // 调用方法 run_seconds
        .map(|seconds| Instant::now() + Duration::from_secs(seconds)); // 映射转换值
    let mut flow = QualityFlow { // 声明可变变量 flow
        official_fullscreen: true, // 字段/参数 official_fullscreen
        ..QualityFlow::default() // 链式调用
    }; // 结束代码块
    let mut drawer = DrawerState::new(initial_pid); // 声明可变变量 drawer
    #[cfg(windows)]
    let mut mouse = ClickWatcher::new(); // 声明可变变量 mouse
    #[cfg(windows)]
    if !mouse.hook_installed() { // 条件判断
        logging::warn("安装鼠标钩子失败，回退到轮询检测单击"); // 字段/参数 logging
    } // 结束代码块
    #[cfg(not(windows))]
    let mut overlay_hover_flags = [false; 3];
    #[cfg(not(windows))]
    let mut last_mpv_mouse_poll = Instant::now();
    let mut epg_cache: HashMap<String, (String, Vec<EpgProgram>)> = HashMap::new(); // 声明可变变量 epg_cache
    let (epg_tx, epg_rx) = mpsc::channel::<EpgResult>(); // 解构绑定变量
    let mut awaiting_live_info_since = Instant::now(); // 声明可变变量 awaiting_live_info_since
    let mut last_actions_signature = String::new(); // 声明可变变量 last_actions_signature
    let mut last_quality_signature = String::new(); // 声明可变变量 last_quality_signature
    let mut transition = TransitionState::default(); // 声明可变变量 transition
    let mut last_overlay_bounds = None; // 声明可变变量 last_overlay_bounds
    let mut last_overlay_track_at = Instant::now(); // 声明可变变量 last_overlay_track_at
    let mut exiting = false; // 声明可变变量 exiting

    event_loop.run(move |event, _, control_flow| { // 执行语句
        *control_flow = ControlFlow::WaitUntil(Instant::now() + EVENT_POLL_INTERVAL); // 赋值 *control_flow

        if deadline.is_some_and(|deadline| Instant::now() >= deadline) { // 条件判断
            if !exiting { // 条件判断
                exiting = true; // 赋值 exiting
                logging::info("达到运行时间限制，退出"); // 字段/参数 logging
            } // 结束代码块
            *control_flow = ControlFlow::Exit; // 赋值 *control_flow
            return; // 返回结果
        } // 结束代码块

        while let Some(bridge_event) = inbox.pop() { // 模式匹配循环
            match bridge_event { // 模式匹配分支
                BridgeEvent::LiveInfo(info) => { // 匹配分支处理
                    if let Err(error) = handle_live_info( // 模式匹配条件分支
                        info, // 传入或列举 info
                        &catalog, // 传入频道目录以解析来源 Referer
                        drawer.current_pid.as_deref(), // 执行语句
                        &mut flow, // 执行语句
                        &mut mpv, // 执行语句
                        &webview, // 执行语句
                        ViewContext { // 构造或分支 ViewContext
                            auth_window: &window, // 字段/参数 auth_window
                            screen, // 传入或列举 screen
                            bridge_visible: config.visible, // 字段/参数 bridge_visible
                        }, // 结束代码块
                    ) { // 执行语句
                        fatal_error(&format!("{error:#}")); // 调用 fatal_error
                        *control_flow = ControlFlow::Exit; // 赋值 *control_flow
                        return; // 返回结果
                    } // 结束代码块
                } // 结束代码块
                BridgeEvent::Playback(status) => match status.kind.as_str() { // 匹配分支处理
                    "playing" => { // 匹配分支处理
                        if flow.mode == PlaybackMode::Official { // 条件判断
                            flow.official_pending = false; // 赋值 flow.official_pending
                            flow.official_playing = true; // 赋值 flow.official_playing
                            flow.official_started_at = None; // 赋值 flow.official_started_at
                            logging::info(&format!( // 字段/参数 logging
                                "官方播放器开始播放：{}x{} backup={}", // 执行语句
                                status.width, status.height, status.backup // 执行语句
                            )); // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                    "video_size" => { // 匹配分支处理
                        logging::info(&format!( // 字段/参数 logging
                            "官方播放器画面尺寸：{}x{} backup={}", // 执行语句
                            status.width, status.height, status.backup // 执行语句
                        )); // 执行语句
                    } // 结束代码块
                    "video_progress" => { // 匹配分支处理
                        if let Some(current) = status.current_time { // 模式匹配条件分支
                            logging::info(&format!( // 字段/参数 logging
                                "官方播放器进度：{current:.2}s {}x{}", // 执行语句
                                status.width, status.height // 执行语句
                            )); // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                    "buffering" => { // 匹配分支处理
                        if flow.mode == PlaybackMode::Official { // 条件判断
                            logging::warn("官方播放器缓冲中"); // 字段/参数 logging
                        } // 结束代码块
                    } // 结束代码块
                    "playback_error" => { // 匹配分支处理
                        logging::error(&format!( // 字段/参数 logging
                            "官方播放器错误：{}", // 执行语句
                            status.message.as_deref().unwrap_or("未知错误") // 执行语句
                        )); // 执行语句
                        if flow.mode == PlaybackMode::Official { // 条件判断
                            flow.official_pending = false; // 赋值 flow.official_pending
                            let current = flow.index.unwrap_or(0); // 绑定变量 current
                            if !request_quality_at( // 条件判断
                                &mut flow, // 执行语句
                                current + 1, // 执行语句
                                "官方播放器播放失败", // 执行语句
                                &webview, // 执行语句
                            ) { // 执行语句
                                logging::error("官方播放器所有清晰度均无法播放"); // 字段/参数 logging
                            } // 结束代码块
                        } // 结束代码块
                    } // 结束代码块
                    _ => {} // 匹配分支处理
                }, // 结束代码块
                BridgeEvent::Ready { url } => { // 匹配分支处理
                    let host = url // 绑定变量 host
                        .as_deref() // 调用方法 as_deref
                        .and_then(|raw| Url::parse(raw).ok()) // 映射转换值
                        .and_then(|url| url.host_str().map(str::to_owned)) // 映射转换值
                        .unwrap_or_else(|| "unknown".to_string()); // 调用方法 unwrap_or_else
                    logging::info(&format!("鉴权桥页面就绪：host={host}")); // 字段/参数 logging
                } // 结束代码块
                BridgeEvent::Error { code, message } => { // 匹配分支处理
                    logging::error(&format!( // 字段/参数 logging
                        "鉴权桥页面错误：{} {}", // 执行语句
                        code.as_deref().unwrap_or("-"), // 执行语句
                        message // 执行语句
                    )); // 执行语句
                    if code.as_deref() == Some("geo_blocked") {
                        hide_transition(&transition_window, &mut transition);
                        if config.run_seconds.is_some() {
                            logging::error(&message);
                            *control_flow = ControlFlow::Exit;
                            return;
                        }
                        if flow.played_any {
                            show_switch_error(&message);
                            awaiting_live_info_since = Instant::now();
                        } else {
                            fatal_error(&message);
                            *control_flow = ControlFlow::Exit;
                            return;
                        }
                    }
                } // 结束代码块
                BridgeEvent::Ignored { .. } => {} // 匹配分支处理
            } // 结束代码块
        } // 结束代码块

        while let Some(raw) = drawer_inbox.pop() { // 模式匹配循环
            match DrawerMessage::parse(&raw) { // 模式匹配分支
                Some(DrawerMessage::SelectChannel(pid)) => { // 构造有值选项
                    let Some(channel) = catalog.find_pid(&pid).cloned() else { // 绑定变量 Some
                        logging::warn(&format!("忽略未知频道 PID: {pid}")); // 字段/参数 logging
                        continue; // 跳过本轮继续循环
                    }; // 结束代码块
                    let changed = drawer.current_pid.as_deref() != Some(channel.pid.as_str()); // 绑定变量 changed
                    drawer.hide_at = Some(Instant::now() + OVERLAY_AUTO_HIDE); // 赋值 drawer.hide_at
                    drawer.scroll_at = Some(Instant::now() + Duration::from_millis(120)); // 赋值 drawer.scroll_at
                    if changed { // 条件判断
                        show_transition( // 调用 show_transition
                            &transition_window, // 执行语句
                            &transition_webview, // 执行语句
                            &channel.name, // 执行语句
                            screen, // 传入或列举 screen
                            &mut transition, // 执行语句
                        ); // 执行语句
                        inbox.clear(); // 执行语句
                        match switch_channel(&mut flow, &webview, &channel) { // 模式匹配分支
                            Ok(()) => { // 返回成功结果
                                drawer.current_pid = Some(channel.pid.clone()); // 赋值 drawer.current_pid
                                awaiting_live_info_since = Instant::now(); // 赋值 awaiting_live_info_since
                            } // 结束代码块
                            Err(error) => { // 返回错误结果
                                hide_transition(&transition_window, &mut transition); // 调用 hide_transition
                                let message = format!("切换频道失败：{error:#}"); // 绑定变量 message
                                logging::error(&message); // 字段/参数 logging
                                show_switch_error(&message); // 调用 show_switch_error
                                set_current(&drawer_webview, drawer.current_pid.as_deref()); // 调用 set_current
                                request_guide( // 调用 request_guide
                                    &drawer_webview, // 执行语句
                                    &mut drawer, // 执行语句
                                    &mut epg_cache, // 执行语句
                                    &epg_tx, // 执行语句
                                ); // 执行语句
                                continue; // 跳过本轮继续循环
                            } // 结束代码块
                        } // 结束代码块
                    } // 结束代码块
                    set_current(&drawer_webview, Some(&channel.pid)); // 调用 set_current
                    request_guide(&drawer_webview, &mut drawer, &mut epg_cache, &epg_tx); // 调用 request_guide
                } // 结束代码块
                Some(DrawerMessage::Activity) => { // 构造有值选项
                    if drawer.visible { // 条件判断
                        drawer.hide_at = Some(Instant::now() + OVERLAY_AUTO_HIDE); // 赋值 drawer.hide_at
                    } // 结束代码块
                } // 结束代码块
                Some(DrawerMessage::Close) => hide_overlays( // 构造有值选项
                    &drawer_window, // 执行语句
                    &controls_window, // 执行语句
                    &quality_window, // 执行语句
                    &mut drawer, // 执行语句
                ), // 结束代码块
                Some(DrawerMessage::Quit) => { // 构造有值选项
                    logging::info("用户退出"); // 字段/参数 logging
                    exiting = true; // 赋值 exiting
                    *control_flow = ControlFlow::Exit; // 赋值 *control_flow
                    return; // 返回结果
                } // 结束代码块
                None => logging::warn("忽略无效的频道抽屉消息"), // 匹配分支处理
            } // 结束代码块
        } // 结束代码块

        while let Some(raw) = controls_inbox.pop() { // 模式匹配循环
            match ControlsMessage::parse(&raw) { // 模式匹配分支
                Some(ControlsMessage::Quality(definition)) => { // 构造有值选项
                    let index = flow // 绑定变量 index
                        .ladder // 调用方法 ladder
                        .iter() // 调用方法 iter
                        .position(|format| format.fn_name.as_deref() == Some(definition.as_str())); // 调用方法 position
                    if let Some(index) = index { // 模式匹配条件分支
                        if !request_quality_at(&mut flow, index, "用户切换清晰度", &webview) // 条件判断
                        { // 开始代码块
                            logging::warn(&format!("用户请求清晰度 {definition} 失败")); // 字段/参数 logging
                        } // 结束代码块
                        drawer.hide_at = Some(Instant::now() + OVERLAY_AUTO_HIDE); // 赋值 drawer.hide_at
                    } else { // 否则分支
                        logging::warn(&format!("忽略未知清晰度: {definition}")); // 字段/参数 logging
                    } // 结束代码块
                } // 结束代码块
                Some(ControlsMessage::Windowed) => { // 构造有值选项
                    match flow.mode { // 模式匹配分支
                        PlaybackMode::Native => { // 匹配分支处理
                            if let Err(error) = mpv.set_fullscreen(false) { // 模式匹配条件分支
                                logging::error(&format!("切回窗口模式失败: {error:#}")); // 字段/参数 logging
                            } // 结束代码块
                        } // 结束代码块
                        PlaybackMode::Official => { // 匹配分支处理
                            flow.official_fullscreen = false; // 赋值 flow.official_fullscreen
                            show_official_window(&window, screen, false); // 调用 show_official_window
                        } // 结束代码块
                    } // 结束代码块
                    hide_overlays( // 调用 hide_overlays
                        &drawer_window, // 执行语句
                        &controls_window, // 执行语句
                        &quality_window, // 执行语句
                        &mut drawer, // 执行语句
                    ); // 执行语句
                } // 结束代码块
                Some(ControlsMessage::Fullscreen) => { // 构造有值选项
                    match flow.mode { // 模式匹配分支
                        PlaybackMode::Native => { // 匹配分支处理
                            if let Err(error) = mpv.set_fullscreen(true) { // 模式匹配条件分支
                                logging::error(&format!("切换全屏失败: {error:#}")); // 字段/参数 logging
                            } // 结束代码块
                        } // 结束代码块
                        PlaybackMode::Official => { // 匹配分支处理
                            flow.official_fullscreen = true; // 赋值 flow.official_fullscreen
                            show_official_window(&window, screen, true); // 调用 show_official_window
                        } // 结束代码块
                    } // 结束代码块
                    hide_overlays( // 调用 hide_overlays
                        &drawer_window, // 执行语句
                        &controls_window, // 执行语句
                        &quality_window, // 执行语句
                        &mut drawer, // 执行语句
                    ); // 执行语句
                } // 结束代码块
                Some(ControlsMessage::Exit) => { // 构造有值选项
                    logging::info("用户退出"); // 字段/参数 logging
                    exiting = true; // 赋值 exiting
                    *control_flow = ControlFlow::Exit; // 赋值 *control_flow
                    return; // 返回结果
                } // 结束代码块
                Some(ControlsMessage::Activity) => { // 构造有值选项
                    if drawer.visible { // 条件判断
                        drawer.hide_at = Some(Instant::now() + OVERLAY_AUTO_HIDE); // 赋值 drawer.hide_at
                    } // 结束代码块
                } // 结束代码块
                Some(ControlsMessage::Close) => hide_overlays( // 构造有值选项
                    &drawer_window, // 执行语句
                    &controls_window, // 执行语句
                    &quality_window, // 执行语句
                    &mut drawer, // 执行语句
                ), // 结束代码块
                None => logging::warn("忽略无效的控制条消息"), // 匹配分支处理
            } // 结束代码块
        } // 结束代码块

        while let Ok(result) = epg_rx.try_recv() { // 模式匹配循环
            if result.generation != drawer.generation // 条件判断
                || drawer.current_pid.as_deref() != Some(result.pid.as_str()) // 执行语句
            { // 开始代码块
                continue; // 跳过本轮继续循环
            } // 结束代码块
            match result.result { // 模式匹配分支
                Ok(programs) => { // 返回成功结果
                    let status = if programs.is_empty() { // 绑定变量 status
                        "empty" // 执行语句
                    } else { // 否则分支
                        "ready" // 执行语句
                    }; // 结束代码块
                    logging::info(&format!( // 字段/参数 logging
                        "节目单已加载：{} 条（PID {}）", // 执行语句
                        programs.len(), // 执行语句
                        result.pid // 执行语句
                    )); // 执行语句
                    epg_cache.insert(result.pid.clone(), (guide::today_key(), programs.clone())); // 执行语句
                    set_guide(&drawer_webview, &result.pid, &programs, status, ""); // 调用 set_guide
                } // 结束代码块
                Err(error) => { // 返回错误结果
                    logging::warn(&format!("节目单加载失败：{error}")); // 字段/参数 logging
                    set_guide(&drawer_webview, &result.pid, &[], "error", &error); // 调用 set_guide
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块

        if drawer // 条件判断
            .scroll_at // 调用方法 scroll_at
            .is_some_and(|deadline| Instant::now() >= deadline) // 调用方法 is_some_and
        { // 开始代码块
            drawer.scroll_at = None; // 赋值 drawer.scroll_at
            set_current(&drawer_webview, drawer.current_pid.as_deref()); // 调用 set_current
        } // 结束代码块

        let mpv_pid = mpv.process_id(); // 绑定变量 mpv_pid
        let playback_bounds_now = playback_bounds(&mpv, &flow, &window, screen); // 绑定变量 playback_bounds_now
        if transition.active { // 条件判断
            let should_raise = transition // 绑定变量 should_raise
                .last_raised_at // 调用方法 last_raised_at
                .is_none_or(|raised| raised.elapsed() >= TRANSITION_RAISE_INTERVAL); // 调用方法 is_none_or
            if should_raise { // 条件判断
                raise_topmost(&transition_window); // 调用 raise_topmost
                transition.last_raised_at = Some(Instant::now()); // 赋值 transition.last_raise...
            } // 结束代码块
            let native_settled = flow.mode == PlaybackMode::Native // 绑定变量 native_settled
                && flow // 执行语句
                    .native_started_at // 调用方法 native_started_at
                    .is_some_and(|started| started.elapsed() >= TRANSITION_NATIVE_SETTLE) // 调用方法 is_some_and
                && mpv.is_running(); // 执行语句
            let official_settled = flow.mode == PlaybackMode::Official // 绑定变量 official_settled
                && flow.official_playing // 执行语句
                && !flow.official_pending; // 执行语句
            let timed_out = transition // 绑定变量 timed_out
                .started_at // 调用方法 started_at
                .is_some_and(|started| started.elapsed() >= TRANSITION_TIMEOUT); // 调用方法 is_some_and
            if native_settled || official_settled || timed_out { // 条件判断
                if timed_out && !native_settled && !official_settled { // 条件判断
                    logging::warn("切台过渡页等待超时，恢复播放界面"); // 字段/参数 logging
                } // 结束代码块
                hide_transition(&transition_window, &mut transition); // 调用 hide_transition
            } // 结束代码块
        } // 结束代码块

        if drawer.visible // 条件判断
            && !transition.active // 执行语句
            && last_overlay_track_at.elapsed() >= OVERLAY_TRACK_INTERVAL // 执行语句
        { // 开始代码块
            last_overlay_track_at = Instant::now(); // 赋值 last_overlay_track_at
            if last_overlay_bounds != Some(playback_bounds_now) { // 条件判断
                layout_overlays( // 调用 layout_overlays
                    &drawer_window, // 执行语句
                    &controls_window, // 执行语句
                    &quality_window, // 执行语句
                    playback_bounds_now, // 传入或列举 playback_bounds_now
                ); // 执行语句
                last_overlay_bounds = Some(playback_bounds_now); // 赋值 last_overlay_bounds
            } // 结束代码块
        } // 结束代码块

        #[cfg(not(windows))]
        let mut signal_pointer_moved = false;
        #[cfg(not(windows))]
        let mut signal_clicked = false;
        #[cfg(not(windows))]
        while let Some(signal) = host_ui_inbox.pop() {
            match signal {
                HostUiSignal::Pointer => signal_pointer_moved = true,
                HostUiSignal::Click => signal_clicked = true,
                HostUiSignal::Escape => hide_overlays(
                    &drawer_window,
                    &controls_window,
                    &quality_window,
                    &mut drawer,
                ),
                HostUiSignal::Exit => {
                    logging::info("用户退出");
                    exiting = true;
                    *control_flow = ControlFlow::Exit;
                    return;
                }
            }
        }

        #[cfg(windows)]
        let overlay_hovered = drawer.visible // 绑定变量 overlay_hovered
            && (is_cursor_inside_window(&drawer_window) // 执行语句
                || is_cursor_inside_window(&controls_window) // 执行语句
                || is_cursor_inside_window(&quality_window)); // 执行语句
        #[cfg(not(windows))]
        let overlay_hovered = drawer.visible
            && (overlay_hover_flags[0]
                || overlay_hover_flags[1]
                || overlay_hover_flags[2]
                || is_cursor_inside_window(&drawer_window)
                || is_cursor_inside_window(&controls_window)
                || is_cursor_inside_window(&quality_window));
        #[cfg(windows)]
        let foreground_ok = // 绑定变量 foreground_ok
            foreground_belongs_to(&[std::process::id(), mpv_pid.unwrap_or_default()]); // 调用 foreground_belongs_to
        #[cfg(not(windows))]
        let foreground_ok = true;
        #[cfg(windows)]
        let cursor_moved = mouse.moved(); // 绑定变量 cursor_moved
        #[cfg(not(windows))]
        let cursor_moved = {
            let mut moved = signal_pointer_moved;
            if flow.mode == PlaybackMode::Native
                && last_mpv_mouse_poll.elapsed() >= Duration::from_millis(150)
            {
                last_mpv_mouse_poll = Instant::now();
                if mpv.poll_mouse_activity() {
                    moved = true;
                }
            }
            moved
        };
        #[cfg(windows)]
        let cursor_on_video = if flow.mode == PlaybackMode::Official { // 绑定变量 cursor_on_video
            cursor_over_any_process(&[std::process::id()]) // 字段/参数 ysp_desktop_ui
        } else { // 否则分支
            cursor_over_process(mpv_pid) // 调用 cursor_over_process
        }; // 结束代码块
        #[cfg(not(windows))]
        let cursor_on_video = {
            let _ = mpv_pid;
            true
        };

        if overlay_hovered { // 条件判断
            drawer.hide_at = Some(Instant::now() + OVERLAY_AUTO_HIDE); // 赋值 drawer.hide_at
        } // 结束代码块
        if cursor_moved // 条件判断
            && foreground_ok // 执行语句
            && !transition.active // 执行语句
            && (overlay_hovered || cursor_on_video) // 执行语句
        { // 开始代码块
            if drawer.visible { // 条件判断
                drawer.hide_at = Some(Instant::now() + OVERLAY_AUTO_HIDE); // 赋值 drawer.hide_at
            } else { // 否则分支
                show_overlays( // 调用 show_overlays
                    &drawer_window, // 执行语句
                    &controls_window, // 执行语句
                    &quality_window, // 执行语句
                    playback_bounds_now, // 传入或列举 playback_bounds_now
                    &mut drawer, // 执行语句
                ); // 执行语句
                last_overlay_bounds = Some(playback_bounds_now); // 赋值 last_overlay_bounds
                set_current(&drawer_webview, drawer.current_pid.as_deref()); // 调用 set_current
                request_guide(&drawer_webview, &mut drawer, &mut epg_cache, &epg_tx); // 调用 request_guide
            } // 结束代码块
        } // 结束代码块
        if drawer.visible && !foreground_ok { // 条件判断
            hide_overlays( // 调用 hide_overlays
                &drawer_window, // 执行语句
                &controls_window, // 执行语句
                &quality_window, // 执行语句
                &mut drawer, // 执行语句
            ); // 执行语句
        } // 结束代码块
        if drawer.visible // 条件判断
            && drawer // 执行语句
                .hide_at // 调用方法 hide_at
                .is_some_and(|deadline| Instant::now() >= deadline) // 调用方法 is_some_and
        { // 开始代码块
            hide_overlays( // 调用 hide_overlays
                &drawer_window, // 执行语句
                &controls_window, // 执行语句
                &quality_window, // 执行语句
                &mut drawer, // 执行语句
            ); // 执行语句
        } // 结束代码块

        #[cfg(windows)]
        let clicked_video = !transition.active // 绑定变量 clicked_video
            && match flow.mode { // 执行语句
                PlaybackMode::Native => mouse.poll(mpv_pid), // 匹配分支处理
                PlaybackMode::Official => !overlay_hovered && mouse.poll_any(&[std::process::id()]), // 匹配分支处理
            }; // 结束代码块
        #[cfg(not(windows))]
        let clicked_video = !transition.active && !overlay_hovered && signal_clicked;
        if clicked_video { // 条件判断
            if drawer.visible { // 条件判断
                let just_shown = drawer // 绑定变量 just_shown
                    .shown_at // 调用方法 shown_at
                    .is_some_and(|shown| shown.elapsed() < Duration::from_millis(350)); // 调用方法 is_some_and
                if !just_shown { // 条件判断
                    hide_overlays( // 调用 hide_overlays
                        &drawer_window, // 执行语句
                        &controls_window, // 执行语句
                        &quality_window, // 执行语句
                        &mut drawer, // 执行语句
                    ); // 执行语句
                } // 结束代码块
            } else { // 否则分支
                show_overlays( // 调用 show_overlays
                    &drawer_window, // 执行语句
                    &controls_window, // 执行语句
                    &quality_window, // 执行语句
                    playback_bounds_now, // 传入或列举 playback_bounds_now
                    &mut drawer, // 执行语句
                ); // 执行语句
                last_overlay_bounds = Some(playback_bounds_now); // 赋值 last_overlay_bounds
                set_current(&drawer_webview, drawer.current_pid.as_deref()); // 调用 set_current
                request_guide(&drawer_webview, &mut drawer, &mut epg_cache, &epg_tx); // 调用 request_guide
            } // 结束代码块
        } // 结束代码块

        if flow.mpv_expected && !mpv.is_running() { // 条件判断
            flow.mpv_expected = false; // 赋值 flow.mpv_expected
            let current = flow.index.unwrap_or(0); // 绑定变量 current
            logging::warn(&format!( // 字段/参数 logging
                "清晰度 {} 播放失败，尝试下一档", // 执行语句
                quality_label(&flow, current) // 调用 quality_label
            )); // 执行语句
            if !request_quality_at(&mut flow, current + 1, "mpv 播放失败", &webview) { // 条件判断
                let early_exit = flow
                    .native_started_at
                    .is_some_and(|started| started.elapsed() < Duration::from_secs(10));
                if early_exit {
                    logging::warn("原生 mpv 短期内退出且无更低清晰度，自动回退到官方播放器");
                    enter_official_mode(
                        &mut flow,
                        &mut mpv,
                        &webview,
                        ViewContext {
                            auth_window: &window,
                            screen,
                            bridge_visible: config.visible,
                        },
                    );
                } else {
                    fatal_error("所有可用清晰度均无法播放"); // 调用 fatal_error
                    *control_flow = ControlFlow::Exit; // 赋值 *control_flow
                    return; // 返回结果
                }
            } // 结束代码块
        } // 结束代码块

        let quality_timed_out = flow // 绑定变量 quality_timed_out
            .awaiting // 调用方法 awaiting
            .as_ref() // 调用方法 as_ref
            .is_some_and(|awaiting| awaiting.started_at.elapsed() >= QUALITY_REQUEST_TIMEOUT); // 调用方法 is_some_and
        if quality_timed_out { // 条件判断
            let current = flow.index.unwrap_or(0); // 绑定变量 current
            flow.awaiting = None; // 赋值 flow.awaiting
            logging::warn(&format!( // 字段/参数 logging
                "清晰度 {} 请求超时，尝试下一档", // 执行语句
                quality_label(&flow, current) // 调用 quality_label
            )); // 执行语句
            if !request_quality_at(&mut flow, current + 1, "清晰度请求超时", &webview) { // 条件判断
                fatal_error("所有可用清晰度请求均失败"); // 调用 fatal_error
                *control_flow = ControlFlow::Exit; // 赋值 *control_flow
                return; // 返回结果
            } // 结束代码块
        } // 结束代码块

        let official_timed_out = flow.mode == PlaybackMode::Official // 绑定变量 official_timed_out
            && flow.official_pending // 执行语句
            && flow // 执行语句
                .official_started_at // 调用方法 official_started_at
                .is_some_and(|started| started.elapsed() >= Duration::from_secs(14)); // 调用方法 is_some_and
        if official_timed_out { // 条件判断
            flow.official_pending = false; // 赋值 flow.official_pending
            let current = flow.index.unwrap_or(0); // 绑定变量 current
            logging::warn("官方播放器 14 秒未开始播放，尝试下一档"); // 字段/参数 logging
            if !request_quality_at(&mut flow, current + 1, "官方播放器启动超时", &webview) // 条件判断
            { // 开始代码块
                logging::error("官方播放器所有清晰度均无法播放"); // 字段/参数 logging
            } // 结束代码块
        } // 结束代码块

        if !flow.played_any // 条件判断
            && flow.awaiting.is_none() // 执行语句
            && awaiting_live_info_since.elapsed() >= LIVE_INFO_TIMEOUT // 执行语句
        { // 开始代码块
            fatal_error("等待官方播放地址超时。请检查网络、登录状态或官方页面是否变更。"); // 调用 fatal_error
            *control_flow = ControlFlow::Exit; // 赋值 *control_flow
            return; // 返回结果
        } // 结束代码块

        sync_actions( // 调用 sync_actions
            &controls_webview, // 执行语句
            &catalog, // 执行语句
            drawer.current_pid.as_deref(), // 执行语句
            match flow.mode { // 模式匹配分支
                PlaybackMode::Native => mpv.is_fullscreen(), // 匹配分支处理
                PlaybackMode::Official => flow.official_fullscreen, // 匹配分支处理
            }, // 结束代码块
            &mut last_actions_signature, // 执行语句
        ); // 执行语句
        sync_quality(&quality_webview, &flow, &mut last_quality_signature); // 调用 sync_quality

        #[cfg(not(windows))]
        if let Event::WindowEvent {
            window_id,
            event: WindowEvent::CursorEntered { .. } | WindowEvent::CursorLeft { .. },
            ..
        } = &event
        {
            let entered = matches!(
                event,
                Event::WindowEvent {
                    event: WindowEvent::CursorEntered { .. },
                    ..
                }
            );
            if *window_id == drawer_window_id {
                overlay_hover_flags[0] = entered;
            } else if *window_id == controls_window_id {
                overlay_hover_flags[1] = entered;
            } else if *window_id == quality_window_id {
                overlay_hover_flags[2] = entered;
            }
        }

        if let Event::WindowEvent { // 模式匹配条件分支
            window_id, // 传入或列举 window_id
            event: WindowEvent::CloseRequested, // 字段/参数 event
            .. // 链式调用
        } = event // 赋值 }
        { // 开始代码块
            if window_id == drawer_window_id // 条件判断
                || window_id == controls_window_id // 执行语句
                || window_id == quality_window_id // 执行语句
            { // 开始代码块
                hide_overlays( // 调用 hide_overlays
                    &drawer_window, // 执行语句
                    &controls_window, // 执行语句
                    &quality_window, // 执行语句
                    &mut drawer, // 执行语句
                ); // 执行语句
            } else { // 否则分支
                *control_flow = ControlFlow::Exit; // 赋值 *control_flow
            } // 结束代码块
        } // 结束代码块
    }); // 结束代码块
} // 结束代码块

fn handle_live_info( // 定义函数 handle_live_info
    info: LiveInfo, // 字段/参数 info
    catalog: &ChannelCatalog, // 频道目录
    current_pid: Option<&str>, // 字段/参数 current_pid
    flow: &mut QualityFlow, // 字段/参数 flow
    mpv: &mut MpvController, // 字段/参数 mpv
    webview: &WebView, // 字段/参数 webview
    view: ViewContext<'_>, // 字段/参数 view
) -> Result<()> { // 执行语句
    let source = current_pid
        .and_then(|pid| catalog.find_pid(pid))
        .map(|channel| channel.source)
        .unwrap_or(ChannelSource::Yangshipin);
    if let (Some(expected), Some(actual)) = (current_pid, info.live_pid.as_deref()) { // 模式匹配条件分支
        if !actual.is_empty() && expected != actual { // 条件判断
            logging::info(&format!( // 字段/参数 logging
                "忽略旧频道回调：livepid={actual}（当前 {expected}）" // 执行语句
            )); // 执行语句
            return Ok(()); // 返回结果
        } // 结束代码块
    } // 结束代码块
    logging::info(&format!( // 字段/参数 logging
        "鉴权桥取得 HLS：host={}，清晰度={}，格式数={}，encrypt={}", // 执行语句
        info.play_url.host(), // 执行语句
        info.definition.as_deref().unwrap_or("unknown"), // 执行语句
        info.formats.len(), // 执行语句
        info.encryption().unwrap_or(0) // 执行语句
    )); // 执行语句
    if flow.ladder.is_empty() && !info.formats.is_empty() { // 条件判断
        flow.ladder = formats_high_to_low(&info.formats); // 赋值 flow.ladder
        let names = flow // 绑定变量 names
            .ladder // 调用方法 ladder
            .iter() // 调用方法 iter
            .filter_map(|format| format.fn_name.as_deref()) // 调用方法 filter_map
            .collect::<Vec<_>>() // 收集为集合
            .join(" > "); // 调用方法 join
        logging::info(&format!("清晰度阶梯（高 → 低）：{names}")); // 字段/参数 logging
    } // 结束代码块

    if let Some(expected) = flow.awaiting.as_ref().map(|item| item.definition.clone()) { // 模式匹配条件分支
        if let Some(definition) = info.definition.as_deref() { // 模式匹配条件分支
            if definition != expected { // 条件判断
                logging::info(&format!( // 字段/参数 logging
                    "忽略非目标清晰度回调：{definition}（期望 {expected}）" // 执行语句
                )); // 执行语句
                return Ok(()); // 返回结果
            } // 结束代码块
        } // 结束代码块
        flow.awaiting = None; // 赋值 flow.awaiting
        if let Some(index) = flow // 模式匹配条件分支
            .ladder // 调用方法 ladder
            .iter() // 调用方法 iter
            .position(|format| format.fn_name.as_deref() == Some(expected.as_str())) // 调用方法 position
        { // 开始代码块
            flow.index = Some(index); // 赋值 flow.index
        } // 结束代码块
        return play_info(info, source, flow, mpv, webview, view); // 返回结果
    } // 结束代码块

    if !flow.played_any { // 条件判断
        let current_index = info // 绑定变量 current_index
            .definition // 调用方法 definition
            .as_deref() // 调用方法 as_deref
            .and_then(|definition| definition_index(flow, definition)); // 映射转换值
        flow.index = current_index.or(Some(0)); // 赋值 flow.index
        if flow.ladder.len() > 1 // 条件判断
            && current_index != Some(0) // 执行语句
            && request_quality_at(flow, 0, "默认使用最高清晰度", webview) // 执行语句
        { // 开始代码块
            return Ok(()); // 返回结果
        } // 结束代码块
        return play_info(info, source, flow, mpv, webview, view); // 返回结果
    } // 结束代码块

    if let (Some(current), Some(definition)) = ( // 模式匹配条件分支
        flow.index // 执行语句
            .and_then(|index| flow.ladder.get(index)) // 映射转换值
            .and_then(|format| format.fn_name.as_deref()), // 映射转换值
        info.definition.as_deref(), // 执行语句
    ) { // 执行语句
        if current != definition && !flow.ladder.is_empty() { // 条件判断
            logging::info(&format!("忽略旧清晰度回调：{definition}（当前 {current}）")); // 字段/参数 logging
            return Ok(()); // 返回结果
        } // 结束代码块
    } // 结束代码块
    play_info(info, source, flow, mpv, webview, view) // 调用 play_info
} // 结束代码块

fn play_info( // 定义函数 play_info
    info: LiveInfo, // 字段/参数 info
    source: ChannelSource, // 频道来源
    flow: &mut QualityFlow, // 字段/参数 flow
    mpv: &mut MpvController, // 字段/参数 mpv
    webview: &WebView, // 字段/参数 webview
    view: ViewContext<'_>, // 字段/参数 view
) -> Result<()> { // 执行语句
    flow.awaiting = None; // 赋值 flow.awaiting
    flow.played_any = true; // 赋值 flow.played_any
    flow.encrypt = info.encryption(); // 赋值 flow.encrypt
    if let Some(index) = info // 模式匹配条件分支
        .definition // 调用方法 definition
        .as_deref() // 调用方法 as_deref
        .and_then(|definition| definition_index(flow, definition)) // 映射转换值
    { // 开始代码块
        flow.index = Some(index); // 赋值 flow.index
    } // 结束代码块
    if info.encrypted() || info.play_url.is_flv() || mpv.executable().is_none() { // 条件判断
        enter_official_mode(flow, mpv, webview, view); // 调用 enter_official_mode
        return Ok(()); // 返回结果
    } // 结束代码块

    let was_official = flow.mode == PlaybackMode::Official; // 绑定变量 was_official
    if was_official { // 条件判断
        logging::info("保留官方画面作为遮挡，等待新原生播放器窗口"); // 字段/参数 logging
    } // 结束代码块
    if !set_official_mode(flow, webview, false) { // 条件判断
        logging::warn("同步原生模式失败，继续启动 mpv"); // 字段/参数 logging
    } // 结束代码块
    match mpv.play(&info.play_url, source.referer()) { // 模式匹配分支
        Ok(()) => { // 返回成功结果
            if was_official { // 条件判断
                leave_official_mode(flow, view.auth_window, view.bridge_visible); // 调用 leave_official_mode
            } // 结束代码块
            let label = flow // 绑定变量 label
                .index // 调用方法 index
                .map(|index| quality_label(flow, index)) // 映射转换值
                .unwrap_or_else(|| info.definition.clone().unwrap_or_default()); // 调用方法 unwrap_or_else
            logging::info(&format!("开始原生播放：{label}")); // 字段/参数 logging
            flow.native_started_at = Some(Instant::now()); // 赋值 flow.native_started_at
            flow.mpv_expected = true; // 赋值 flow.mpv_expected
            Ok(()) // 返回成功结果
        } // 结束代码块
        Err(error) => { // 返回错误结果
            flow.mpv_expected = false; // 赋值 flow.mpv_expected
            logging::error(&format!("原生播放启动失败: {error:#}")); // 字段/参数 logging
            if was_official { // 条件判断
                if !set_official_mode(flow, webview, true) { // 条件判断
                    logging::error("恢复官方播放器失败"); // 字段/参数 logging
                } // 结束代码块
                logging::info("原生播放器启动失败，继续使用官方播放器"); // 字段/参数 logging
            } // 结束代码块
            let next = flow.index.map(|index| index + 1).unwrap_or(0); // 绑定变量 next
            if request_quality_at(flow, next, "原生播放启动失败", webview) { // 条件判断
                Ok(()) // 返回成功结果
            } else { // 否则分支
                logging::warn("原生播放启动失败且无更低清晰度，自动回退到官方播放器");
                enter_official_mode(flow, mpv, webview, view);
                Ok(())
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

fn enter_official_mode( // 定义函数 enter_official_mode
    flow: &mut QualityFlow, // 字段/参数 flow
    mpv: &mut MpvController, // 字段/参数 mpv
    webview: &WebView, // 字段/参数 webview
    view: ViewContext<'_>, // 字段/参数 view
) { // 执行语句
    flow.mode = PlaybackMode::Official; // 赋值 flow.mode
    flow.official_pending = true; // 赋值 flow.official_pending
    flow.official_playing = false; // 赋值 flow.official_playing
    flow.official_started_at = Some(Instant::now()); // 赋值 flow.official_started_at
    flow.mpv_expected = false; // 赋值 flow.mpv_expected
    show_official_window(view.auth_window, view.screen, flow.official_fullscreen); // 调用 show_official_window
    mpv.stop(); // 执行语句
    if !set_official_mode(flow, webview, true) { // 条件判断
        logging::warn("启动官方播放器失败，保留官方窗口"); // 字段/参数 logging
    } // 结束代码块
    let label = flow // 绑定变量 label
        .index // 调用方法 index
        .map(|index| quality_label(flow, index)) // 映射转换值
        .unwrap_or_default(); // 调用方法 unwrap_or_default
    let reason = if flow.encrypt.is_some_and(|v| v != 0) {
        format!("加密频道 encrypt={}", flow.encrypt.unwrap_or(0))
    } else if mpv.executable().is_none() {
        "未安装 mpv，使用内置官方播放器".to_string()
    } else {
        "官方播放器频道".to_string()
    };
    logging::info(&format!( // 字段/参数 logging
        "使用官方播放器（{reason}，清晰度 {}）", // 执行语句
        label // 执行语句
    )); // 执行语句
} // 结束代码块

fn set_official_mode(flow: &mut QualityFlow, webview: &WebView, official: bool) -> bool { // 定义函数 set_official_mode
    let native = !official; // 绑定变量 native
    if flow.native_mode == Some(native) { // 条件判断
        return true; // 返回结果
    } // 结束代码块
    let script = if official { // 绑定变量 script
        "window.__yspSetNativeMode&&window.__yspSetNativeMode(false);\
         window.__yspUseOfficialPlayer&&window.__yspUseOfficialPlayer();\
         window.__yspFocusOfficialVideo&&window.__yspFocusOfficialVideo();" // 执行语句
    } else { // 否则分支
        "window.__yspSetNativeMode&&window.__yspSetNativeMode(true);\
         window.__yspPauseOfficialVideo&&window.__yspPauseOfficialVideo();" // 执行语句
    }; // 结束代码块
    match webview.evaluate_script(script) { // 模式匹配分支
        Ok(()) => { // 返回成功结果
            flow.native_mode = Some(native); // 赋值 flow.native_mode
            logging::info(if official { // 字段/参数 logging
                "网页播放器切为官方模式" // 执行语句
            } else { // 否则分支
                "网页播放器切为原生模式并静音" // 执行语句
            }); // 结束代码块
            true // 布尔常量值
        } // 结束代码块
        Err(error) => { // 返回错误结果
            logging::warn(&format!( // 字段/参数 logging
                "切换网页播放器模式失败（official={official}）: {error}" // 执行语句
            )); // 执行语句
            false // 布尔常量值
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

fn leave_official_mode(flow: &mut QualityFlow, auth_window: &Window, bridge_visible: bool) { // 定义函数 leave_official_mode
    if flow.mode != PlaybackMode::Official { // 条件判断
        return; // 返回结果
    } // 结束代码块
    auth_window.set_fullscreen(None); // 执行语句
    auth_window.set_decorations(bridge_visible); // 执行语句
    auth_window.set_visible(bridge_visible); // 执行语句
    if bridge_visible { // 条件判断
        auth_window.set_title("YSP Live Auth Bridge"); // 执行语句
        auth_window.set_inner_size(tao::dpi::PhysicalSize::new(960, 540)); // 执行语句
    } // 结束代码块
    flow.mode = PlaybackMode::Native; // 赋值 flow.mode
    flow.official_pending = false; // 赋值 flow.official_pending
    flow.official_playing = false; // 赋值 flow.official_playing
    flow.official_started_at = None; // 赋值 flow.official_started_at
    logging::info("切回原生 mpv 播放"); // 字段/参数 logging
} // 结束代码块

fn show_official_window(auth_window: &Window, screen: ScreenBounds, fullscreen: bool) { // 定义函数 show_official_window
    auth_window.set_title("YSP Live"); // 执行语句
    auth_window.set_decorations(false); // 执行语句
    if fullscreen { // 条件判断
        auth_window.set_fullscreen(Some(Fullscreen::Borderless(None))); // 执行语句
    } else { // 否则分支
        auth_window.set_fullscreen(None); // 执行语句
        let width = ((1280.0 * screen.scale) as u32) // 绑定变量 width
            .min(screen.width) // 调用方法 min
            .max((640u32).min(screen.width)); // 调用方法 max
        let height = ((720.0 * screen.scale) as u32) // 绑定变量 height
            .min(screen.height) // 调用方法 min
            .max((360u32).min(screen.height)); // 调用方法 max
        auth_window.set_inner_size(tao::dpi::PhysicalSize::new(width, height)); // 执行语句
        auth_window.set_outer_position(tao::dpi::PhysicalPosition::new( // 执行语句
            screen.x + (screen.width.saturating_sub(width) / 2) as i32, // 执行语句
            screen.y + (screen.height.saturating_sub(height) / 2) as i32, // 执行语句
        )); // 执行语句
    } // 结束代码块
    auth_window.set_visible(true); // 执行语句
    auth_window.set_focus(); // 执行语句
} // 结束代码块

fn show_transition( // 定义函数 show_transition
    transition_window: &Window, // 字段/参数 transition_window
    transition_webview: &WebView, // 字段/参数 transition_webview
    channel_name: &str, // 字段/参数 channel_name
    screen: ScreenBounds, // 字段/参数 screen
    transition: &mut TransitionState, // 字段/参数 transition
) { // 执行语句
    transition_window.set_outer_position(PhysicalPosition::new(screen.x, screen.y)); // 执行语句
    transition_window.set_inner_size(PhysicalSize::new(screen.width, screen.height)); // 执行语句
    transition_window.set_always_on_top(true); // 执行语句
    let script = transition::channel_script(channel_name); // 绑定变量 script
    if let Err(error) = transition_webview.evaluate_script(&script) { // 模式匹配条件分支
        logging::warn(&format!("更新切台过渡频道名失败: {error}")); // 字段/参数 logging
    } // 结束代码块
    transition_window.set_visible(true); // 执行语句
    raise_topmost(transition_window); // 调用 raise_topmost
    transition.active = true; // 赋值 transition.active
    transition.started_at = Some(Instant::now()); // 赋值 transition.started_at
    transition.last_raised_at = Some(Instant::now()); // 赋值 transition.last_raise...
    logging::info(&format!("显示切台过渡页：{channel_name}")); // 字段/参数 logging
} // 结束代码块

fn hide_transition(transition_window: &Window, transition: &mut TransitionState) { // 定义函数 hide_transition
    if !transition.active { // 条件判断
        return; // 返回结果
    } // 结束代码块
    transition_window.set_visible(false); // 执行语句
    transition.active = false; // 赋值 transition.active
    transition.started_at = None; // 赋值 transition.started_at
    transition.last_raised_at = None; // 赋值 transition.last_raise...
    logging::info("隐藏切台过渡页：新播放器已就绪"); // 字段/参数 logging
} // 结束代码块

fn request_quality_at( // 定义函数 request_quality_at
    flow: &mut QualityFlow, // 字段/参数 flow
    index: usize, // 字段/参数 index
    reason: &str, // 字段/参数 reason
    webview: &WebView, // 字段/参数 webview
) -> bool { // 执行语句
    let Some(format) = flow.ladder.get(index).cloned() else { // 绑定变量 Some
        return false; // 返回结果
    }; // 结束代码块
    let Some(definition) = format.fn_name.clone() else { // 绑定变量 Some
        return false; // 返回结果
    }; // 结束代码块
    let quoted = match serde_json::to_string(&definition) { // 绑定变量 quoted
        Ok(value) => value, // 返回成功结果
        Err(error) => { // 返回错误结果
            logging::error(&format!("清晰度参数编码失败: {error}")); // 字段/参数 logging
            return false; // 返回结果
        } // 结束代码块
    }; // 结束代码块
    let script = format!( // 绑定变量 script
        "(function(){{try{{return !!(window.__yspApplyLiveQuality&&\
         window.__yspApplyLiveQuality({quoted}));}}catch(e){{return false;}}}})()" // 执行语句
    ); // 执行语句
    if let Err(error) = webview.evaluate_script(&script) { // 模式匹配条件分支
        logging::error(&format!("请求清晰度 {definition} 失败: {error}")); // 字段/参数 logging
        return false; // 返回结果
    } // 结束代码块
    flow.index = Some(index); // 赋值 flow.index
    flow.awaiting = Some(AwaitingQuality { // 赋值 flow.awaiting
        definition: definition.clone(), // 字段/参数 definition
        started_at: Instant::now(), // 字段/参数 started_at
    }); // 结束代码块
    logging::info(&format!( // 字段/参数 logging
        "{reason}：切换至 {}（{}）", // 执行语句
        format.label(), // 执行语句
        definition // 执行语句
    )); // 执行语句
    true // 布尔常量值
} // 结束代码块

fn definition_index(flow: &QualityFlow, definition: &str) -> Option<usize> { // 定义函数 definition_index
    flow.ladder // 执行语句
        .iter() // 调用方法 iter
        .position(|format| format.fn_name.as_deref() == Some(definition)) // 调用方法 position
} // 结束代码块

fn quality_label(flow: &QualityFlow, index: usize) -> String { // 定义函数 quality_label
    flow.ladder // 执行语句
        .get(index) // 调用方法 get
        .map(StreamFormat::label) // 映射转换值
        .or_else(|| { // 调用方法 or_else
            flow.ladder // 执行语句
                .get(index) // 调用方法 get
                .and_then(|format| format.fn_name.clone()) // 映射转换值
        }) // 结束代码块
        .unwrap_or_else(|| format!("清晰度 #{index}")) // 调用方法 unwrap_or_else
} // 结束代码块

fn screen_bounds(event_loop: &EventLoop<()>) -> ScreenBounds { // 定义函数 screen_bounds
    let monitor = event_loop // 绑定变量 monitor
        .primary_monitor() // 调用方法 primary_monitor
        .or_else(|| event_loop.available_monitors().next()); // 调用方法 or_else
    if let Some(monitor) = monitor { // 模式匹配条件分支
        let size = monitor.size(); // 绑定变量 size
        let position = monitor.position(); // 绑定变量 position
        ScreenBounds { // 构造或分支 ScreenBounds
            x: position.x, // 字段/参数 x
            y: position.y, // 字段/参数 y
            width: size.width, // 字段/参数 width
            height: size.height, // 字段/参数 height
            scale: monitor.scale_factor(), // 字段/参数 scale
        } // 结束代码块
    } else { // 否则分支
        ScreenBounds { // 构造或分支 ScreenBounds
            x: 0, // 字段/参数 x
            y: 0, // 字段/参数 y
            width: 1920, // 字段/参数 width
            height: 1080, // 字段/参数 height
            scale: 1.0, // 字段/参数 scale
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

fn drawer_geometry(screen: ScreenBounds) -> (PhysicalPosition<i32>, PhysicalSize<u32>) { // 定义函数 drawer_geometry
    let width = ((760.0 * screen.scale) as u32) // 绑定变量 width
        .min((screen.width as f64 * 0.56) as u32) // 调用方法 min
        .max(360) // 调用方法 max
        .min(screen.width); // 调用方法 min
    ( // 开始代码块
        PhysicalPosition::new(screen.x, screen.y), // 执行语句
        PhysicalSize::new(width, screen.height), // 执行语句
    ) // 结束代码块
} // 结束代码块

fn controls_geometry(screen: ScreenBounds) -> (PhysicalPosition<i32>, PhysicalSize<u32>) { // 定义函数 controls_geometry
    let margin = (16.0 * screen.scale) as u32; // 绑定变量 margin
    let width = ((480.0 * screen.scale) as u32) // 绑定变量 width
        .min(screen.width.saturating_sub(margin * 2).max(320)) // 调用方法 min
        .max(320) // 调用方法 max
        .min(screen.width); // 调用方法 min
    let height = ((66.0 * screen.scale) as u32).min(screen.height); // 绑定变量 height
    ( // 开始代码块
        PhysicalPosition::new( // 执行语句
            screen.x + screen.width as i32 - width as i32 - margin as i32, // 执行语句
            screen.y + margin as i32, // 执行语句
        ), // 结束代码块
        PhysicalSize::new(width, height), // 执行语句
    ) // 结束代码块
} // 结束代码块

fn quality_geometry(screen: ScreenBounds) -> (PhysicalPosition<i32>, PhysicalSize<u32>) { // 定义函数 quality_geometry
    let margin = (20.0 * screen.scale) as u32; // 绑定变量 margin
    let width = ((620.0 * screen.scale) as u32) // 绑定变量 width
        .min(screen.width.saturating_sub(margin * 2).max(320)) // 调用方法 min
        .max(320) // 调用方法 max
        .min(screen.width); // 调用方法 min
    let height = ((66.0 * screen.scale) as u32).min(screen.height); // 绑定变量 height
    ( // 开始代码块
        PhysicalPosition::new( // 执行语句
            screen.x + screen.width as i32 - width as i32 - margin as i32, // 执行语句
            screen.y + screen.height.saturating_sub(height + margin) as i32, // 执行语句
        ), // 结束代码块
        PhysicalSize::new(width, height), // 执行语句
    ) // 结束代码块
} // 结束代码块

#[derive(serde::Serialize)] // 派生常用特征实现
struct ControlQuality { // 定义结构体 ControlQuality
    label: String, // 字段/参数 label
    definition: String, // 字段/参数 definition
} // 结束代码块

fn sync_actions( // 定义函数 sync_actions
    webview: &WebView, // 字段/参数 webview
    catalog: &ChannelCatalog, // 字段/参数 catalog
    current_pid: Option<&str>, // 字段/参数 current_pid
    fullscreen: bool, // 字段/参数 fullscreen
    last_signature: &mut String, // 字段/参数 last_signature
) { // 执行语句
    let channel_name = current_pid // 绑定变量 channel_name
        .and_then(|pid| catalog.find_pid(pid)) // 映射转换值
        .map(|channel| channel.name.clone()) // 映射转换值
        .unwrap_or_else(|| "直播".to_string()); // 调用方法 unwrap_or_else
    let signature = format!("{channel_name}|{fullscreen}"); // 绑定变量 signature
    if signature == *last_signature { // 条件判断
        return; // 返回结果
    } // 结束代码块
    let Ok(channel_name_json) = serde_json::to_string(&channel_name) else { // 绑定变量 Ok
        return; // 返回结果
    }; // 结束代码块
    let script = // 绑定变量 script
        format!("window.yspSetActions&&window.yspSetActions({fullscreen},{channel_name_json});"); // 格式化字符串
    if let Err(error) = webview.evaluate_script(&script) { // 模式匹配条件分支
        logging::warn(&format!("更新右上角控制条失败: {error}")); // 字段/参数 logging
        return; // 返回结果
    } // 结束代码块
    *last_signature = signature; // 赋值 *last_signature
} // 结束代码块

fn sync_quality(webview: &WebView, flow: &QualityFlow, last_signature: &mut String) { // 定义函数 sync_quality
    let options = flow // 绑定变量 options
        .ladder // 调用方法 ladder
        .iter() // 调用方法 iter
        .filter_map(|format| { // 调用方法 filter_map
            Some(ControlQuality { // 构造有值选项
                label: format.label(), // 字段/参数 label
                definition: format.fn_name.clone()?, // 字段/参数 definition
            }) // 结束代码块
        }) // 结束代码块
        .collect::<Vec<_>>(); // 收集为集合
    let current_definition = flow // 绑定变量 current_definition
        .index // 调用方法 index
        .and_then(|index| flow.ladder.get(index)) // 映射转换值
        .and_then(|format| format.fn_name.as_deref()); // 映射转换值
    let current = current_definition // 绑定变量 current
        .and_then(|definition| { // 映射转换值
            options // 执行语句
                .iter() // 调用方法 iter
                .position(|item| item.definition == definition) // 调用方法 position
        }) // 结束代码块
        .map(|index| index as i32) // 映射转换值
        .unwrap_or(-1); // 调用方法 unwrap_or
    let busy = flow.awaiting.is_some(); // 绑定变量 busy

    let quality_signature = format!( // 绑定变量 quality_signature
        "{current}|{busy}|{}", // 执行语句
        options // 执行语句
            .iter() // 调用方法 iter
            .map(|item| format!("{}={}", item.definition, item.label)) // 映射转换值
            .collect::<Vec<_>>() // 收集为集合
            .join(",") // 调用方法 join
    ); // 执行语句
    if quality_signature == *last_signature { // 条件判断
        return; // 返回结果
    } // 结束代码块
    let Ok(options) = serde_json::to_string(&options) else { // 绑定变量 Ok
        return; // 返回结果
    }; // 结束代码块
    let script = format!("window.yspSetQuality&&window.yspSetQuality({options},{current},{busy});"); // 绑定变量 script
    if let Err(error) = webview.evaluate_script(&script) { // 模式匹配条件分支
        logging::warn(&format!("更新右下角清晰度控制失败: {error}")); // 字段/参数 logging
        return; // 返回结果
    } // 结束代码块
    *last_signature = quality_signature; // 赋值 *last_signature
} // 结束代码块

fn pid_from_url(raw: &str) -> Option<String> { // 定义函数 pid_from_url
    let url = Url::parse(raw).ok()?;
    let host = url.host_str()?.to_ascii_lowercase();
    if host == "gdtv.cn" || host.ends_with(".gdtv.cn") {
        let mut segments = url.path_segments()?;
        while let Some(seg) = segments.next() {
            if seg.eq_ignore_ascii_case("tvChannelDetail") {
                if let Some(id) = segments.next().filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())) {
                    return Some(format!("gdtv-{id}"));
                }
            }
        }
        return None;
    }
    if host == "fengshows.com" || host.ends_with(".fengshows.com") {
        let mut segments = url.path_segments()?;
        while let Some(seg) = segments.next() {
            if seg.eq_ignore_ascii_case("live") {
                if let Some(id) = segments.next().filter(|s| {
                    (8..=64).contains(&s.len())
                        && s.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')
                }) {
                    return Some(format!("fengshows-{}", id.to_ascii_lowercase()));
                }
            }
        }
        return None;
    }
    url.query_pairs() // 调用方法 query_pairs
        .find(|(key, _)| key == "pid") // 调用方法 find
        .map(|(_, value)| value.into_owned()) // 映射转换值
} // 结束代码块

fn playback_bounds( // 定义函数 playback_bounds
    mpv: &MpvController, // 字段/参数 mpv
    flow: &QualityFlow, // 字段/参数 flow
    auth_window: &Window, // 字段/参数 auth_window
    screen: ScreenBounds, // 字段/参数 screen
) -> ScreenBounds { // 执行语句
    if flow.mode == PlaybackMode::Official { // 条件判断
        if let Ok(position) = auth_window.outer_position() { // 模式匹配条件分支
            let size = auth_window.inner_size(); // 绑定变量 size
            if size.width > 0 && size.height > 0 { // 条件判断
                return ScreenBounds { // 返回结果
                    x: position.x, // 字段/参数 x
                    y: position.y, // 字段/参数 y
                    width: size.width, // 字段/参数 width
                    height: size.height, // 字段/参数 height
                    scale: screen.scale, // 字段/参数 scale
                }; // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    mpv.window_rect() // 执行语句
        .map(|rect| ScreenBounds { // 映射转换值
            x: rect.left, // 字段/参数 x
            y: rect.top, // 字段/参数 y
            width: rect.width.max(320) as u32, // 字段/参数 width
            height: rect.height.max(180) as u32, // 字段/参数 height
            scale: screen.scale, // 字段/参数 scale
        }) // 结束代码块
        .unwrap_or(screen) // 调用方法 unwrap_or
} // 结束代码块

fn show_overlays( // 定义函数 show_overlays
    drawer_window: &Window, // 字段/参数 drawer_window
    controls_window: &Window, // 字段/参数 controls_window
    quality_window: &Window, // 字段/参数 quality_window
    bounds: ScreenBounds, // 字段/参数 bounds
    drawer: &mut DrawerState, // 字段/参数 drawer
) { // 执行语句
    layout_overlays(drawer_window, controls_window, quality_window, bounds); // 调用 layout_overlays
    if !drawer.visible { // 条件判断
        drawer.visible = true; // 赋值 drawer.visible
        drawer.shown_at = Some(Instant::now()); // 赋值 drawer.shown_at
        drawer_window.set_visible(true); // 执行语句
        controls_window.set_visible(true); // 执行语句
        quality_window.set_visible(true); // 执行语句
        drawer_window.set_always_on_top(true); // 执行语句
        controls_window.set_always_on_top(true); // 执行语句
        quality_window.set_always_on_top(true); // 执行语句
        raise_topmost(drawer_window); // 调用 raise_topmost
        raise_topmost(controls_window); // 调用 raise_topmost
        raise_topmost(quality_window); // 调用 raise_topmost
        logging::info("显示频道、桌面按钮与清晰度"); // 字段/参数 logging
    } // 结束代码块
    drawer.hide_at = Some(Instant::now() + OVERLAY_AUTO_HIDE); // 赋值 drawer.hide_at
    drawer.scroll_at = Some(Instant::now() + Duration::from_millis(350)); // 赋值 drawer.scroll_at
} // 结束代码块

fn layout_overlays( // 定义函数 layout_overlays
    drawer_window: &Window, // 字段/参数 drawer_window
    controls_window: &Window, // 字段/参数 controls_window
    quality_window: &Window, // 字段/参数 quality_window
    bounds: ScreenBounds, // 字段/参数 bounds
) { // 执行语句
    let margin = ((16.0 * bounds.scale) as u32).min(bounds.width / 6); // 绑定变量 margin
    let drawer_width = ((760.0 * bounds.scale) as u32) // 绑定变量 drawer_width
        .min((bounds.width as f64 * 0.56) as u32) // 调用方法 min
        .max((320u32).min(bounds.width)) // 调用方法 max
        .min(bounds.width); // 调用方法 min
    drawer_window.set_outer_position(PhysicalPosition::new(bounds.x, bounds.y)); // 执行语句
    drawer_window.set_inner_size(PhysicalSize::new(drawer_width, bounds.height)); // 执行语句

    let controls_width = ((480.0 * bounds.scale) as u32) // 绑定变量 controls_width
        .min(bounds.width.saturating_sub(margin * 2).max(320)) // 调用方法 min
        .max(320) // 调用方法 max
        .min(bounds.width); // 调用方法 min
    let controls_height = ((66.0 * bounds.scale) as u32).min(bounds.height); // 绑定变量 controls_height
    controls_window.set_outer_position(PhysicalPosition::new( // 执行语句
        bounds.x + bounds.width as i32 - controls_width as i32 - margin as i32, // 执行语句
        bounds.y + margin as i32, // 执行语句
    )); // 执行语句
    controls_window.set_inner_size(PhysicalSize::new(controls_width, controls_height)); // 执行语句

    let quality_margin = ((20.0 * bounds.scale) as u32).min(bounds.height / 6); // 绑定变量 quality_margin
    let quality_width = ((620.0 * bounds.scale) as u32) // 绑定变量 quality_width
        .min(bounds.width.saturating_sub(quality_margin * 2).max(320)) // 调用方法 min
        .max(320) // 调用方法 max
        .min(bounds.width); // 调用方法 min
    let quality_height = ((66.0 * bounds.scale) as u32).min(bounds.height); // 绑定变量 quality_height
    quality_window.set_outer_position(PhysicalPosition::new( // 执行语句
        bounds.x + bounds.width as i32 - quality_width as i32 - quality_margin as i32, // 执行语句
        bounds.y // 执行语句
            + bounds // 执行语句
                .height // 调用方法 height
                .saturating_sub(quality_height + quality_margin) as i32, // 调用方法 saturating_sub
    )); // 执行语句
    quality_window.set_inner_size(PhysicalSize::new(quality_width, quality_height)); // 执行语句
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn raise_topmost(window: &Window) { // 定义函数 raise_topmost
    use windows_sys::Win32::UI::WindowsAndMessaging::{ // 引入模块 windows_sys::Win32::UI::WindowsAndMes...
        SetWindowPos, HWND_TOPMOST, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW, // 构造或分支 SetWindowPos
    }; // 结束代码块
    unsafe { // 不安全代码块
        SetWindowPos( // 调用 SetWindowPos
            window.hwnd() as *mut core::ffi::c_void, // 执行语句
            HWND_TOPMOST, // 构造或分支 HWND_TOPMOST
            0, // 执行语句
            0, // 执行语句
            0, // 执行语句
            0, // 执行语句
            SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW, // 执行语句
        ); // 执行语句
    } // 结束代码块
} // 结束代码块

#[cfg(not(windows))] // 条件编译属性
fn raise_topmost(_window: &Window) {} // 定义函数 raise_topmost

fn hide_overlays( // 定义函数 hide_overlays
    drawer_window: &Window, // 字段/参数 drawer_window
    controls_window: &Window, // 字段/参数 controls_window
    quality_window: &Window, // 字段/参数 quality_window
    drawer: &mut DrawerState, // 字段/参数 drawer
) { // 执行语句
    if drawer.visible { // 条件判断
        drawer_window.set_visible(false); // 执行语句
        controls_window.set_visible(false); // 执行语句
        quality_window.set_visible(false); // 执行语句
        drawer.visible = false; // 赋值 drawer.visible
        logging::info("收起频道、桌面按钮与清晰度"); // 字段/参数 logging
    } // 结束代码块
    drawer.hide_at = None; // 赋值 drawer.hide_at
    drawer.shown_at = None; // 赋值 drawer.shown_at
} // 结束代码块

fn set_current(webview: &WebView, pid: Option<&str>) { // 定义函数 set_current
    let quoted = serde_json::to_string(pid.unwrap_or("")).unwrap_or_else(|_| "\"\"".to_string()); // 绑定变量 quoted
    let script = format!("window.yspSetCurrent&&window.yspSetCurrent({quoted});"); // 绑定变量 script
    if let Err(error) = webview.evaluate_script(&script) { // 模式匹配条件分支
        logging::warn(&format!("更新频道高亮失败: {error}")); // 字段/参数 logging
    } // 结束代码块
} // 结束代码块

fn set_guide(webview: &WebView, pid: &str, programs: &[EpgProgram], status: &str, message: &str) { // 定义函数 set_guide
    let pid = serde_json::to_string(pid).unwrap_or_else(|_| "\"\"".to_string()); // 绑定变量 pid
    let programs = serde_json::to_string(programs).unwrap_or_else(|_| "[]".to_string()); // 绑定变量 programs
    let status = serde_json::to_string(status).unwrap_or_else(|_| "\"error\"".to_string()); // 绑定变量 status
    let message = serde_json::to_string(message).unwrap_or_else(|_| "\"\"".to_string()); // 绑定变量 message
    let script = // 绑定变量 script
        format!("window.yspSetGuide&&window.yspSetGuide({pid},{programs},{status},{message});"); // 格式化字符串
    if let Err(error) = webview.evaluate_script(&script) { // 模式匹配条件分支
        logging::warn(&format!("更新节目单失败: {error}")); // 字段/参数 logging
    } // 结束代码块
} // 结束代码块

fn request_guide( // 定义函数 request_guide
    webview: &WebView, // 字段/参数 webview
    drawer: &mut DrawerState, // 字段/参数 drawer
    cache: &mut HashMap<String, (String, Vec<EpgProgram>)>, // 字段/参数 cache
    tx: &Sender<EpgResult>, // 字段/参数 tx
) { // 执行语句
    let Some(pid) = drawer.current_pid.clone() else { // 绑定变量 Some
        set_guide(webview, "", &[], "idle", ""); // 调用 set_guide
        return; // 返回结果
    }; // 结束代码块
    let date = guide::today_key(); // 绑定变量 date
    if let Some((cached_date, programs)) = cache.get(&pid) { // 模式匹配条件分支
        if cached_date == &date { // 条件判断
            let status = if programs.is_empty() { // 绑定变量 status
                "empty" // 执行语句
            } else { // 否则分支
                "ready" // 执行语句
            }; // 结束代码块
            set_guide(webview, &pid, programs, status, ""); // 调用 set_guide
            return; // 返回结果
        } // 结束代码块
    } // 结束代码块

    drawer.generation += 1; // 执行语句
    let generation = drawer.generation; // 绑定变量 generation
    set_guide(webview, &pid, &[], "loading", ""); // 调用 set_guide
    let pid_for_thread = pid.clone(); // 绑定变量 pid_for_thread
    let tx = tx.clone(); // 绑定变量 tx
    thread::spawn(move || { // 字段/参数 thread
        let result = guide::fetch_today(&pid_for_thread).map_err(|error| format!("{error:#}")); // 绑定变量 result
        let _ = tx.send(EpgResult { // 绑定变量 _
            generation, // 传入或列举 generation
            pid: pid_for_thread, // 字段/参数 pid
            result, // 传入或列举 result
        }); // 结束代码块
    }); // 结束代码块
    logging::info(&format!("加载节目单：PID {pid}，日期 {date}")); // 字段/参数 logging
} // 结束代码块

fn switch_channel(flow: &mut QualityFlow, webview: &WebView, channel: &Channel) -> Result<()> { // 定义函数 switch_channel
    logging::info(&format!( // 字段/参数 logging
        "切换频道：{}（PID {}）", // 执行语句
        channel.name, channel.pid // 执行语句
    )); // 执行语句
    let page_url = channel.page_url()?; // 绑定变量 page_url
    webview.load_url(&page_url).context("切换频道页面失败")?; // 错误向上传播
    flow.reset(); // 执行语句
    Ok(()) // 返回成功结果
} // 结束代码块

fn fatal_error(message: &str) { // 定义函数 fatal_error
    logging::error(message); // 字段/参数 logging
    dialog_error("YSP Live 播放失败", message); // 调用 dialog_error
} // 结束代码块

fn show_switch_error(message: &str) { // 定义函数 show_switch_error
    dialog_error("YSP Live 切换频道失败", message); // 调用 dialog_error
} // 结束代码块

fn dialog_error(title: &str, message: &str) { // 定义函数 dialog_error
    ysp_desktop_ui::dialog::show_error( // 字段/参数 ysp_desktop_ui
        title, // 传入或列举 title
        message, // 传入或列举 message
        logging::log_path().map(|path| path.as_path()), // 字段/参数 logging
    ); // 执行语句
} // 结束代码块

impl Config { // 实现方法或特征
    fn parse() -> Result<Self> { // 定义函数 parse
        let mut start_url = DEFAULT_START_URL.to_string(); // 声明可变变量 start_url
        let mut visible = std::env::var_os("YSP_BRIDGE_VISIBLE").is_some(); // 声明可变变量 visible
        let mut run_seconds = None; // 声明可变变量 run_seconds

        let mut args = std::env::args().skip(1); // 声明可变变量 args
        while let Some(argument) = args.next() { // 模式匹配循环
            match argument.as_str() { // 模式匹配分支
                "--help" | "-h" => { // 匹配分支处理
                    print_help(); // 调用 print_help
                    std::process::exit(0); // 字段/参数 std
                } // 结束代码块
                "--list-channels" => { // 匹配分支处理
                    let catalog = ChannelCatalog::bundled()?; // 绑定变量 catalog
                    for channel in &catalog.channels { // 遍历循环
                        println!( // 输出控制台信息
                            "{}\t{}\t{}\t{}", // 执行语句
                            channel.kind.label(), // 执行语句
                            channel.name, // 执行语句
                            channel.pid, // 执行语句
                            channel.badge().unwrap_or("-") // 执行语句
                        ); // 执行语句
                    } // 结束代码块
                    std::process::exit(0); // 字段/参数 std
                } // 结束代码块
                "--debug-visible" | "--visible" => visible = true, // 匹配分支处理
                "--channel" => { // 匹配分支处理
                    let name = args.next().context("--channel 需要频道名称，例如 CCTV1")?; // 绑定变量 name
                    let catalog = ChannelCatalog::bundled()?; // 绑定变量 catalog
                    let channel = catalog // 绑定变量 channel
                        .find_name(&name) // 调用方法 find_name
                        .with_context(|| format!("找不到频道: {name}"))?; // 错误处理与转换
                    start_url = channel.page_url()?; // 赋值 start_url
                } // 结束代码块
                "--pid" => { // 匹配分支处理
                    let pid = args.next().context("--pid 需要频道 PID")?; // 绑定变量 pid
                    let catalog = ChannelCatalog::bundled()?;
                    if let Some(channel) = catalog.find_pid(&pid) {
                        start_url = channel.page_url()?;
                    } else if is_yangshipin_pid(&pid) {
                        start_url = format!("https://yangshipin.cn/tv/home?pid={pid}"); // 赋值 start_url
                    } else {
                        bail!("找不到 PID 对应的频道: {pid}");
                    }
                } // 结束代码块
                "--url" => { // 匹配分支处理
                    start_url = args.next().context("--url 需要完整地址")?; // 赋值 start_url
                } // 结束代码块
                "--run-seconds" => { // 匹配分支处理
                    let value = args.next().context("--run-seconds 需要秒数")?; // 绑定变量 value
                    run_seconds = Some(value.parse().context("--run-seconds 必须是整数")?); // 赋值 run_seconds
                } // 结束代码块
                other if !other.starts_with('-') => { // 匹配分支处理
                    start_url = other.to_string(); // 赋值 start_url
                } // 结束代码块
                other => bail!("未知参数: {other}"), // 匹配分支处理
            } // 结束代码块
        } // 结束代码块

        if run_seconds.is_none() { // 条件判断
            run_seconds = match std::env::var("YSP_RUN_SECONDS") { // 赋值 run_seconds
                Ok(value) => Some(value.parse().context("YSP_RUN_SECONDS 必须是整数")?), // 返回成功结果
                Err(std::env::VarError::NotPresent) => None, // 返回错误结果
                Err(std::env::VarError::NotUnicode(_)) => { // 返回错误结果
                    bail!("YSP_RUN_SECONDS 不是有效的 Unicode 文本") // 立即返回错误
                } // 结束代码块
            }; // 结束代码块
        } // 结束代码块

        validate_start_url(&start_url)?; // 调用 validate_start_url

        Ok(Self { // 返回成功结果
            start_url, // 传入或列举 start_url
            visible, // 传入或列举 visible
            run_seconds, // 传入或列举 run_seconds
        }) // 结束代码块
    } // 结束代码块
} // 结束代码块

fn validate_start_url(raw: &str) -> Result<()> { // 定义函数 validate_start_url
    let url = Url::parse(raw).context("启动 URL 无效")?; // 绑定变量 url
    if url.scheme() != "https" { // 条件判断
        bail!("启动 URL 必须使用 HTTPS"); // 立即返回错误
    } // 结束代码块
    if !url.username().is_empty() || url.password().is_some() { // 条件判断
        bail!("启动 URL 不能包含用户凭据"); // 立即返回错误
    } // 结束代码块
    let host = url.host_str().context("启动 URL 缺少主机名")?; // 绑定变量 host
    if !is_allowed_official_host(host) { // 条件判断
        bail!("启动 URL 必须位于受支持的官方直播域名"); // 立即返回错误
    } // 结束代码块
    Ok(()) // 返回成功结果
} // 结束代码块

fn is_allowed_auth_navigation(raw: &str) -> bool { // 定义函数 is_allowed_auth_navigation
    if raw == "about:blank" { // 条件判断
        return true; // 返回结果
    } // 结束代码块
    Url::parse(raw).is_ok_and(|url| { // 执行语句
        url.scheme() == "https" // 执行语句
            && url.username().is_empty() // 执行语句
            && url.password().is_none() // 执行语句
            && url.host_str().is_some_and(is_allowed_bridge_host) // 执行语句
    }) // 结束代码块
} // 结束代码块

fn is_allowed_bridge_source(raw: &str) -> bool { // 定义函数 is_allowed_bridge_source
    Url::parse(raw).is_ok_and(|url| { // 执行语句
        url.scheme() == "https" // 执行语句
            && url.username().is_empty() // 执行语句
            && url.password().is_none() // 执行语句
            && url.host_str().is_some_and(is_allowed_bridge_host) // 执行语句
    }) // 结束代码块
} // 结束代码块

fn is_allowed_bridge_host(host: &str) -> bool { // 定义函数 is_allowed_bridge_host
    is_allowed_official_host(host) // 执行语句
} // 结束代码块

fn print_help() { // 定义函数 print_help
    println!( // 输出控制台信息
        "YSP Live 桌面客户端（WebView 鉴权桥 + 可选原生 mpv 播放）\n\
         \n\
         默认加载: {DEFAULT_START_URL}\n\
         \n\
         参数:\n\
           --channel <名称>     按频道名称启动，例如 CCTV1\n\
           --pid <PID>          按频道 PID 启动\n\
           --url <HTTPS URL>    指定受支持的官方直播页面\n\
           --debug-visible      显示 1:1 调试窗口\n\
           --run-seconds <秒>   自动退出，用于自动化验证\n\
           --list-channels      列出内置频道并退出\n\
         \n\
         交互:\n\
           鼠标移动显示左侧频道与右上角控制，静止 5 秒后收起\n\
           右上角可切换清晰度、缩回窗口、进入全屏或退出\n\
           Esc 收起控制层；Ctrl+Q / Cmd+Q 直接退出\n\
         \n\
         环境变量:\n\
           YSP_MPV              mpv 可执行文件路径（未设置且未安装时自动回退内置官方播放器）\n\
           YSP_BRIDGE_VISIBLE   非空时显示鉴权 WebView\n\
           YSP_RUN_SECONDS      自动退出秒数\n" // 执行语句
    ); // 执行语句
} // 结束代码块
