use anyhow::{bail, Context, Result};
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use tao::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop};
#[cfg(windows)]
use tao::platform::windows::{WindowBuilderExtWindows, WindowExtWindows};
use tao::window::{Fullscreen, Window, WindowBuilder};
use url::Url;
use wry::{NewWindowResponse, PermissionResponse, WebView, WebViewBuilder};
use ysp_core::{formats_high_to_low, BridgeEvent, Channel, ChannelCatalog, LiveInfo, StreamFormat};

use ysp_core::domain::transition;
use ysp_desktop_mpv::logging;
use ysp_desktop_mpv::mpv::MpvController;
use ysp_desktop_ui::click::{
    cursor_inside_window, cursor_over_process, foreground_belongs_to, ClickWatcher,
};
use ysp_desktop_ui::controls::{self, ControlsMessage};
use ysp_desktop_ui::drawer::{self, DrawerMessage, DrawerState};
use ysp_desktop_ui::guide::{self, EpgProgram};

const DEFAULT_START_URL: &str = "https://yangshipin.cn/tv/home?pid=600152137";
const QUALITY_REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
const EVENT_POLL_INTERVAL: Duration = Duration::from_millis(16);
const OVERLAY_TRACK_INTERVAL: Duration = Duration::from_millis(50);
const OVERLAY_AUTO_HIDE: Duration = Duration::from_secs(5);
const LIVE_INFO_TIMEOUT: Duration = Duration::from_secs(60);
const TRANSITION_TIMEOUT: Duration = Duration::from_secs(20);
const TRANSITION_NATIVE_SETTLE: Duration = Duration::from_millis(900);
const TRANSITION_RAISE_INTERVAL: Duration = Duration::from_millis(250);
const MAX_BRIDGE_MESSAGE_LEN: usize = 256 * 1024;

static GUI_STARTED: AtomicBool = AtomicBool::new(false);

pub fn gui_started() -> bool {
    GUI_STARTED.load(Ordering::Relaxed)
}

#[derive(Debug)]
struct Config {
    start_url: String,
    visible: bool,
    run_seconds: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct ScreenBounds {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    scale: f64,
}

#[derive(Clone, Copy)]
struct ViewContext<'a> {
    auth_window: &'a Window,
    screen: ScreenBounds,
    bridge_visible: bool,
}

struct Inbox<T> {
    events: Mutex<VecDeque<T>>,
}

impl<T> Inbox<T> {
    fn new() -> Self {
        Self {
            events: Mutex::new(VecDeque::new()),
        }
    }

    fn push(&self, event: T) {
        if let Ok(mut events) = self.events.lock() {
            events.push_back(event);
        }
    }

    fn pop(&self) -> Option<T> {
        self.events.lock().ok()?.pop_front()
    }

    fn clear(&self) {
        if let Ok(mut events) = self.events.lock() {
            events.clear();
        }
    }
}

struct EpgResult {
    generation: u64,
    pid: String,
    result: std::result::Result<Vec<EpgProgram>, String>,
}

struct AwaitingQuality {
    definition: String,
    started_at: Instant,
}

#[derive(Default)]
struct TransitionState {
    active: bool,
    started_at: Option<Instant>,
    last_raised_at: Option<Instant>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum PlaybackMode {
    #[default]
    Native,
    Official,
}

#[derive(Default)]
struct QualityFlow {
    ladder: Vec<StreamFormat>,
    index: Option<usize>,
    awaiting: Option<AwaitingQuality>,
    mpv_expected: bool,
    played_any: bool,
    native_mode: Option<bool>,
    mode: PlaybackMode,
    official_fullscreen: bool,
    official_pending: bool,
    official_playing: bool,
    official_started_at: Option<Instant>,
    native_started_at: Option<Instant>,
    encrypt: Option<i64>,
}

impl QualityFlow {
    fn reset(&mut self) {
        let mode = self.mode;
        let official_fullscreen = self.official_fullscreen;
        *self = Self {
            mode,
            official_fullscreen,
            ..Self::default()
        };
    }
}

pub fn run() -> Result<()> {
    logging::init();
    if let Some(path) = logging::log_path() {
        logging::info(&format!("日志文件：{}", path.display()));
    }
    let config = Config::parse()?;
    GUI_STARTED.store(true, Ordering::Relaxed);
    let catalog = ChannelCatalog::bundled().context("读取内置频道失败")?;
    let initial_pid = pid_from_url(&config.start_url);
    let drawer_html = drawer::build_html(&catalog, &guide::today_label(), initial_pid.as_deref())?;
    logging::info(&format!(
        "YSP Live 原型启动；WebView={}；mpv={}",
        if config.visible { "可见" } else { "隐藏" },
        ysp_desktop_mpv::mpv::locate_mpv()
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| "未找到".to_string())
    ));

    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("YSP Live Auth Bridge")
        .with_inner_size(LogicalSize::new(
            if config.visible { 960.0 } else { 2.0 },
            if config.visible { 540.0 } else { 2.0 },
        ))
        .with_visible(config.visible)
        .with_decorations(config.visible)
        .build(&event_loop)
        .context("创建窗口失败")?;

    if !config.visible {
        window.set_visible(false);
    }

    let mut mpv = MpvController::new();
    ysp_desktop_mpv::mpv::assert_mpv_available(&mpv)?;
    if mpv.executable().is_none() {
        bail!("mpv unavailable");
    }

    let screen = screen_bounds(&event_loop);
    let (drawer_position, drawer_size) = drawer_geometry(screen);
    let mut drawer_builder = WindowBuilder::new()
        .with_title("YSP Live 频道")
        .with_inner_size(drawer_size)
        .with_position(drawer_position)
        .with_visible(false)
        .with_focused(false)
        .with_decorations(false)
        .with_resizable(false)
        .with_always_on_top(true);
    #[cfg(windows)]
    {
        drawer_builder = drawer_builder.with_skip_taskbar(true);
    }
    let drawer_window = drawer_builder
        .build(&event_loop)
        .context("创建频道抽屉窗口失败")?;
    drawer_window.set_visible(false);
    let drawer_window_id = drawer_window.id();

    let (controls_position, controls_size) = controls_geometry(screen);
    let mut controls_builder = WindowBuilder::new()
        .with_title("YSP Live 控制")
        .with_inner_size(controls_size)
        .with_position(controls_position)
        .with_visible(false)
        .with_focused(false)
        .with_decorations(false)
        .with_resizable(false)
        .with_always_on_top(true);
    #[cfg(windows)]
    {
        controls_builder = controls_builder.with_skip_taskbar(true);
    }
    let controls_window = controls_builder
        .build(&event_loop)
        .context("创建右上角控制条窗口失败")?;
    controls_window.set_visible(false);
    let controls_window_id = controls_window.id();

    let (quality_position, quality_size) = quality_geometry(screen);
    let mut quality_builder = WindowBuilder::new()
        .with_title("YSP Live 清晰度")
        .with_inner_size(quality_size)
        .with_position(quality_position)
        .with_visible(false)
        .with_focused(false)
        .with_decorations(false)
        .with_resizable(false)
        .with_always_on_top(true);
    #[cfg(windows)]
    {
        quality_builder = quality_builder.with_skip_taskbar(true);
    }
    let quality_window = quality_builder
        .build(&event_loop)
        .context("创建右下角清晰度窗口失败")?;
    quality_window.set_visible(false);
    let quality_window_id = quality_window.id();

    let mut transition_builder = WindowBuilder::new()
        .with_title("YSP Live 切换")
        .with_inner_size(PhysicalSize::new(screen.width, screen.height))
        .with_position(PhysicalPosition::new(screen.x, screen.y))
        .with_visible(false)
        .with_focused(false)
        .with_focusable(false)
        .with_decorations(false)
        .with_resizable(false)
        .with_always_on_top(true);
    #[cfg(windows)]
    {
        transition_builder = transition_builder.with_skip_taskbar(true);
    }
    let transition_window = transition_builder
        .build(&event_loop)
        .context("创建切台过渡窗口失败")?;
    transition_window.set_visible(false);

    let inbox = Arc::new(Inbox::new());
    let handler_inbox = Arc::clone(&inbox);
    let ipc = move |request: wry::http::Request<String>| {
        let raw = request.body();
        if raw.len() > MAX_BRIDGE_MESSAGE_LEN {
            logging::warn("拒绝过大的鉴权桥消息");
            return;
        }
        if !is_allowed_bridge_source(request.uri().to_string().as_str()) {
            logging::warn("拒绝来源不在白名单内的鉴权桥消息");
            return;
        }
        match BridgeEvent::from_ipc(raw) {
            Ok(event) => handler_inbox.push(event),
            Err(error) => {
                logging::error(&format!("拒绝桥消息: {error}"));
            }
        }
    };

    let builder = WebViewBuilder::new()
        .with_url(&config.start_url)
        .with_autoplay(true)
        .with_initialization_script(include_str!("../../../../assets/auth_bridge.js"))
        .with_ipc_handler(ipc)
        .with_navigation_handler(|url| is_allowed_auth_navigation(&url))
        .with_permission_handler(|_| PermissionResponse::Deny)
        .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
        .with_download_started_handler(|_, _| false);

    let webview = builder.build(&window).context("创建 WebView2 失败")?;
    logging::info("WebView2 已创建，等待官方播放器鉴权");

    let drawer_inbox = Arc::new(Inbox::new());
    let drawer_handler_inbox = Arc::clone(&drawer_inbox);
    let drawer_ipc = move |request: wry::http::Request<String>| {
        drawer_handler_inbox.push(request.body().clone());
    };
    let drawer_webview = WebViewBuilder::new()
        .with_html(drawer_html)
        .with_ipc_handler(drawer_ipc)
        .build(&drawer_window)
        .context("创建频道抽屉 WebView2 失败")?;

    let controls_inbox = Arc::new(Inbox::new());
    let controls_handler_inbox = Arc::clone(&controls_inbox);
    let controls_ipc = move |request: wry::http::Request<String>| {
        controls_handler_inbox.push(request.body().clone());
    };
    let controls_webview = WebViewBuilder::new()
        .with_html(controls::build_actions_html())
        .with_ipc_handler(controls_ipc)
        .build(&controls_window)
        .context("创建右上角控制条 WebView2 失败")?;
    let quality_handler_inbox = Arc::clone(&controls_inbox);
    let quality_ipc = move |request: wry::http::Request<String>| {
        quality_handler_inbox.push(request.body().clone());
    };
    let quality_webview = WebViewBuilder::new()
        .with_html(controls::build_quality_html())
        .with_ipc_handler(quality_ipc)
        .build(&quality_window)
        .context("创建右下角清晰度 WebView2 失败")?;
    let transition_webview = WebViewBuilder::new()
        .with_html(transition::build_html())
        .build(&transition_window)
        .context("创建切台过渡页面失败")?;
    logging::info("桌面交互已就绪：移动鼠标显示左侧频道、右上角按钮与右下角清晰度");

    let deadline = config
        .run_seconds
        .map(|seconds| Instant::now() + Duration::from_secs(seconds));
    let mut flow = QualityFlow {
        official_fullscreen: true,
        ..QualityFlow::default()
    };
    let mut drawer = DrawerState::new(initial_pid);
    let mut mouse = ClickWatcher::new();
    if !mouse.hook_installed() {
        logging::warn("安装鼠标钩子失败，回退到轮询检测单击");
    }
    let mut epg_cache: HashMap<String, (String, Vec<EpgProgram>)> = HashMap::new();
    let (epg_tx, epg_rx) = mpsc::channel::<EpgResult>();
    let mut awaiting_live_info_since = Instant::now();
    let mut last_actions_signature = String::new();
    let mut last_quality_signature = String::new();
    let mut transition = TransitionState::default();
    let mut last_overlay_bounds = None;
    let mut last_overlay_track_at = Instant::now();
    let mut exiting = false;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::WaitUntil(Instant::now() + EVENT_POLL_INTERVAL);

        if deadline.is_some_and(|deadline| Instant::now() >= deadline) {
            if !exiting {
                exiting = true;
                logging::info("达到运行时间限制，退出");
            }
            *control_flow = ControlFlow::Exit;
            return;
        }

        while let Some(bridge_event) = inbox.pop() {
            match bridge_event {
                BridgeEvent::LiveInfo(info) => {
                    if let Err(error) = handle_live_info(
                        info,
                        drawer.current_pid.as_deref(),
                        &mut flow,
                        &mut mpv,
                        &webview,
                        ViewContext {
                            auth_window: &window,
                            screen,
                            bridge_visible: config.visible,
                        },
                    ) {
                        fatal_error(&format!("{error:#}"));
                        *control_flow = ControlFlow::Exit;
                        return;
                    }
                }
                BridgeEvent::Playback(status) => match status.kind.as_str() {
                    "playing" => {
                        if flow.mode == PlaybackMode::Official {
                            flow.official_pending = false;
                            flow.official_playing = true;
                            flow.official_started_at = None;
                            logging::info(&format!(
                                "官方播放器开始播放：{}x{} backup={}",
                                status.width, status.height, status.backup
                            ));
                        }
                    }
                    "video_size" => {
                        logging::info(&format!(
                            "官方播放器画面尺寸：{}x{} backup={}",
                            status.width, status.height, status.backup
                        ));
                    }
                    "video_progress" => {
                        if let Some(current) = status.current_time {
                            logging::info(&format!(
                                "官方播放器进度：{current:.2}s {}x{}",
                                status.width, status.height
                            ));
                        }
                    }
                    "buffering" => {
                        if flow.mode == PlaybackMode::Official {
                            logging::warn("官方播放器缓冲中");
                        }
                    }
                    "playback_error" => {
                        logging::error(&format!(
                            "官方播放器错误：{}",
                            status.message.as_deref().unwrap_or("未知错误")
                        ));
                        if flow.mode == PlaybackMode::Official {
                            flow.official_pending = false;
                            let current = flow.index.unwrap_or(0);
                            if !request_quality_at(
                                &mut flow,
                                current + 1,
                                "官方播放器播放失败",
                                &webview,
                            ) {
                                logging::error("官方播放器所有清晰度均无法播放");
                            }
                        }
                    }
                    _ => {}
                },
                BridgeEvent::Ready { url } => {
                    let host = url
                        .as_deref()
                        .and_then(|raw| Url::parse(raw).ok())
                        .and_then(|url| url.host_str().map(str::to_owned))
                        .unwrap_or_else(|| "unknown".to_string());
                    logging::info(&format!("鉴权桥页面就绪：host={host}"));
                }
                BridgeEvent::Error { code, message } => {
                    logging::error(&format!(
                        "鉴权桥页面错误：{} {}",
                        code.as_deref().unwrap_or("-"),
                        message
                    ));
                }
                BridgeEvent::Ignored { .. } => {}
            }
        }

        while let Some(raw) = drawer_inbox.pop() {
            match DrawerMessage::parse(&raw) {
                Some(DrawerMessage::SelectChannel(pid)) => {
                    let Some(channel) = catalog.find_pid(&pid).cloned() else {
                        logging::warn(&format!("忽略未知频道 PID: {pid}"));
                        continue;
                    };
                    let changed = drawer.current_pid.as_deref() != Some(channel.pid.as_str());
                    drawer.hide_at = Some(Instant::now() + OVERLAY_AUTO_HIDE);
                    drawer.scroll_at = Some(Instant::now() + Duration::from_millis(120));
                    if changed {
                        show_transition(
                            &transition_window,
                            &transition_webview,
                            &channel.name,
                            screen,
                            &mut transition,
                        );
                        inbox.clear();
                        match switch_channel(&mut flow, &webview, &channel) {
                            Ok(()) => {
                                drawer.current_pid = Some(channel.pid.clone());
                                awaiting_live_info_since = Instant::now();
                            }
                            Err(error) => {
                                hide_transition(&transition_window, &mut transition);
                                let message = format!("切换频道失败：{error:#}");
                                logging::error(&message);
                                show_switch_error(&message);
                                set_current(&drawer_webview, drawer.current_pid.as_deref());
                                request_guide(
                                    &drawer_webview,
                                    &mut drawer,
                                    &mut epg_cache,
                                    &epg_tx,
                                );
                                continue;
                            }
                        }
                    }
                    set_current(&drawer_webview, Some(&channel.pid));
                    request_guide(&drawer_webview, &mut drawer, &mut epg_cache, &epg_tx);
                }
                Some(DrawerMessage::Activity) => {
                    if drawer.visible {
                        drawer.hide_at = Some(Instant::now() + OVERLAY_AUTO_HIDE);
                    }
                }
                Some(DrawerMessage::Close) => hide_overlays(
                    &drawer_window,
                    &controls_window,
                    &quality_window,
                    &mut drawer,
                ),
                Some(DrawerMessage::Quit) => {
                    logging::info("用户退出");
                    exiting = true;
                    *control_flow = ControlFlow::Exit;
                    return;
                }
                None => logging::warn("忽略无效的频道抽屉消息"),
            }
        }

        while let Some(raw) = controls_inbox.pop() {
            match ControlsMessage::parse(&raw) {
                Some(ControlsMessage::Quality(definition)) => {
                    let index = flow
                        .ladder
                        .iter()
                        .position(|format| format.fn_name.as_deref() == Some(definition.as_str()));
                    if let Some(index) = index {
                        if !request_quality_at(&mut flow, index, "用户切换清晰度", &webview)
                        {
                            logging::warn(&format!("用户请求清晰度 {definition} 失败"));
                        }
                        drawer.hide_at = Some(Instant::now() + OVERLAY_AUTO_HIDE);
                    } else {
                        logging::warn(&format!("忽略未知清晰度: {definition}"));
                    }
                }
                Some(ControlsMessage::Windowed) => {
                    match flow.mode {
                        PlaybackMode::Native => {
                            if let Err(error) = mpv.set_fullscreen(false) {
                                logging::error(&format!("切回窗口模式失败: {error:#}"));
                            }
                        }
                        PlaybackMode::Official => {
                            flow.official_fullscreen = false;
                            show_official_window(&window, screen, false);
                        }
                    }
                    hide_overlays(
                        &drawer_window,
                        &controls_window,
                        &quality_window,
                        &mut drawer,
                    );
                }
                Some(ControlsMessage::Fullscreen) => {
                    match flow.mode {
                        PlaybackMode::Native => {
                            if let Err(error) = mpv.set_fullscreen(true) {
                                logging::error(&format!("切换全屏失败: {error:#}"));
                            }
                        }
                        PlaybackMode::Official => {
                            flow.official_fullscreen = true;
                            show_official_window(&window, screen, true);
                        }
                    }
                    hide_overlays(
                        &drawer_window,
                        &controls_window,
                        &quality_window,
                        &mut drawer,
                    );
                }
                Some(ControlsMessage::Exit) => {
                    logging::info("用户退出");
                    exiting = true;
                    *control_flow = ControlFlow::Exit;
                    return;
                }
                Some(ControlsMessage::Activity) => {
                    if drawer.visible {
                        drawer.hide_at = Some(Instant::now() + OVERLAY_AUTO_HIDE);
                    }
                }
                Some(ControlsMessage::Close) => hide_overlays(
                    &drawer_window,
                    &controls_window,
                    &quality_window,
                    &mut drawer,
                ),
                None => logging::warn("忽略无效的控制条消息"),
            }
        }

        while let Ok(result) = epg_rx.try_recv() {
            if result.generation != drawer.generation
                || drawer.current_pid.as_deref() != Some(result.pid.as_str())
            {
                continue;
            }
            match result.result {
                Ok(programs) => {
                    let status = if programs.is_empty() {
                        "empty"
                    } else {
                        "ready"
                    };
                    logging::info(&format!(
                        "节目单已加载：{} 条（PID {}）",
                        programs.len(),
                        result.pid
                    ));
                    epg_cache.insert(result.pid.clone(), (guide::today_key(), programs.clone()));
                    set_guide(&drawer_webview, &result.pid, &programs, status, "");
                }
                Err(error) => {
                    logging::warn(&format!("节目单加载失败：{error}"));
                    set_guide(&drawer_webview, &result.pid, &[], "error", &error);
                }
            }
        }

        if drawer
            .scroll_at
            .is_some_and(|deadline| Instant::now() >= deadline)
        {
            drawer.scroll_at = None;
            set_current(&drawer_webview, drawer.current_pid.as_deref());
        }

        let mpv_pid = mpv.process_id();
        let playback_bounds_now = playback_bounds(&mpv, &flow, &window, screen);
        if transition.active {
            let should_raise = transition
                .last_raised_at
                .is_none_or(|raised| raised.elapsed() >= TRANSITION_RAISE_INTERVAL);
            if should_raise {
                raise_topmost(&transition_window);
                transition.last_raised_at = Some(Instant::now());
            }
            let native_settled = flow.mode == PlaybackMode::Native
                && flow
                    .native_started_at
                    .is_some_and(|started| started.elapsed() >= TRANSITION_NATIVE_SETTLE)
                && mpv.is_running();
            let official_settled = flow.mode == PlaybackMode::Official
                && flow.official_playing
                && !flow.official_pending;
            let timed_out = transition
                .started_at
                .is_some_and(|started| started.elapsed() >= TRANSITION_TIMEOUT);
            if native_settled || official_settled || timed_out {
                if timed_out && !native_settled && !official_settled {
                    logging::warn("切台过渡页等待超时，恢复播放界面");
                }
                hide_transition(&transition_window, &mut transition);
            }
        }

        if drawer.visible
            && !transition.active
            && last_overlay_track_at.elapsed() >= OVERLAY_TRACK_INTERVAL
        {
            last_overlay_track_at = Instant::now();
            if last_overlay_bounds != Some(playback_bounds_now) {
                layout_overlays(
                    &drawer_window,
                    &controls_window,
                    &quality_window,
                    playback_bounds_now,
                );
                last_overlay_bounds = Some(playback_bounds_now);
            }
        }

        let overlay_hovered = drawer.visible
            && (cursor_inside_window(drawer_window.hwnd())
                || cursor_inside_window(controls_window.hwnd())
                || cursor_inside_window(quality_window.hwnd()));
        let foreground_ok =
            foreground_belongs_to(&[std::process::id(), mpv_pid.unwrap_or_default()]);
        let cursor_moved = mouse.moved();
        let cursor_on_video = if flow.mode == PlaybackMode::Official {
            ysp_desktop_ui::click::cursor_over_any_process(&[std::process::id()])
        } else {
            cursor_over_process(mpv_pid)
        };

        if overlay_hovered {
            drawer.hide_at = Some(Instant::now() + OVERLAY_AUTO_HIDE);
        }
        if cursor_moved
            && foreground_ok
            && !transition.active
            && (overlay_hovered || cursor_on_video)
        {
            if drawer.visible {
                drawer.hide_at = Some(Instant::now() + OVERLAY_AUTO_HIDE);
            } else {
                show_overlays(
                    &drawer_window,
                    &controls_window,
                    &quality_window,
                    playback_bounds_now,
                    &mut drawer,
                );
                last_overlay_bounds = Some(playback_bounds_now);
                set_current(&drawer_webview, drawer.current_pid.as_deref());
                request_guide(&drawer_webview, &mut drawer, &mut epg_cache, &epg_tx);
            }
        }
        if drawer.visible && !foreground_ok {
            hide_overlays(
                &drawer_window,
                &controls_window,
                &quality_window,
                &mut drawer,
            );
        }
        if drawer.visible
            && drawer
                .hide_at
                .is_some_and(|deadline| Instant::now() >= deadline)
        {
            hide_overlays(
                &drawer_window,
                &controls_window,
                &quality_window,
                &mut drawer,
            );
        }

        let clicked_video = !transition.active
            && match flow.mode {
                PlaybackMode::Native => mouse.poll(mpv_pid),
                PlaybackMode::Official => !overlay_hovered && mouse.poll_any(&[std::process::id()]),
            };
        if clicked_video {
            if drawer.visible {
                let just_shown = drawer
                    .shown_at
                    .is_some_and(|shown| shown.elapsed() < Duration::from_millis(350));
                if !just_shown {
                    hide_overlays(
                        &drawer_window,
                        &controls_window,
                        &quality_window,
                        &mut drawer,
                    );
                }
            } else {
                show_overlays(
                    &drawer_window,
                    &controls_window,
                    &quality_window,
                    playback_bounds_now,
                    &mut drawer,
                );
                last_overlay_bounds = Some(playback_bounds_now);
                set_current(&drawer_webview, drawer.current_pid.as_deref());
                request_guide(&drawer_webview, &mut drawer, &mut epg_cache, &epg_tx);
            }
        }

        if flow.mpv_expected && !mpv.is_running() {
            flow.mpv_expected = false;
            let current = flow.index.unwrap_or(0);
            logging::warn(&format!(
                "清晰度 {} 播放失败，尝试下一档",
                quality_label(&flow, current)
            ));
            if !request_quality_at(&mut flow, current + 1, "mpv 播放失败", &webview) {
                fatal_error("所有可用清晰度均无法播放");
                *control_flow = ControlFlow::Exit;
                return;
            }
        }

        let quality_timed_out = flow
            .awaiting
            .as_ref()
            .is_some_and(|awaiting| awaiting.started_at.elapsed() >= QUALITY_REQUEST_TIMEOUT);
        if quality_timed_out {
            let current = flow.index.unwrap_or(0);
            flow.awaiting = None;
            logging::warn(&format!(
                "清晰度 {} 请求超时，尝试下一档",
                quality_label(&flow, current)
            ));
            if !request_quality_at(&mut flow, current + 1, "清晰度请求超时", &webview) {
                fatal_error("所有可用清晰度请求均失败");
                *control_flow = ControlFlow::Exit;
                return;
            }
        }

        let official_timed_out = flow.mode == PlaybackMode::Official
            && flow.official_pending
            && flow
                .official_started_at
                .is_some_and(|started| started.elapsed() >= Duration::from_secs(14));
        if official_timed_out {
            flow.official_pending = false;
            let current = flow.index.unwrap_or(0);
            logging::warn("官方播放器 14 秒未开始播放，尝试下一档");
            if !request_quality_at(&mut flow, current + 1, "官方播放器启动超时", &webview)
            {
                logging::error("官方播放器所有清晰度均无法播放");
            }
        }

        if !flow.played_any
            && flow.awaiting.is_none()
            && awaiting_live_info_since.elapsed() >= LIVE_INFO_TIMEOUT
        {
            fatal_error("等待官方播放地址超时。请检查网络、登录状态或官方页面是否变更。");
            *control_flow = ControlFlow::Exit;
            return;
        }

        sync_actions(
            &controls_webview,
            &catalog,
            drawer.current_pid.as_deref(),
            match flow.mode {
                PlaybackMode::Native => mpv.is_fullscreen(),
                PlaybackMode::Official => flow.official_fullscreen,
            },
            &mut last_actions_signature,
        );
        sync_quality(&quality_webview, &flow, &mut last_quality_signature);

        if let Event::WindowEvent {
            window_id,
            event: WindowEvent::CloseRequested,
            ..
        } = event
        {
            if window_id == drawer_window_id
                || window_id == controls_window_id
                || window_id == quality_window_id
            {
                hide_overlays(
                    &drawer_window,
                    &controls_window,
                    &quality_window,
                    &mut drawer,
                );
            } else {
                *control_flow = ControlFlow::Exit;
            }
        }
    });
}

fn handle_live_info(
    info: LiveInfo,
    current_pid: Option<&str>,
    flow: &mut QualityFlow,
    mpv: &mut MpvController,
    webview: &WebView,
    view: ViewContext<'_>,
) -> Result<()> {
    if let (Some(expected), Some(actual)) = (current_pid, info.live_pid.as_deref()) {
        if !actual.is_empty() && expected != actual {
            logging::info(&format!(
                "忽略旧频道回调：livepid={actual}（当前 {expected}）"
            ));
            return Ok(());
        }
    }
    logging::info(&format!(
        "鉴权桥取得 HLS：host={}，清晰度={}，格式数={}，encrypt={}",
        info.play_url.host(),
        info.definition.as_deref().unwrap_or("unknown"),
        info.formats.len(),
        info.encryption().unwrap_or(0)
    ));
    if flow.ladder.is_empty() && !info.formats.is_empty() {
        flow.ladder = formats_high_to_low(&info.formats);
        let names = flow
            .ladder
            .iter()
            .filter_map(|format| format.fn_name.as_deref())
            .collect::<Vec<_>>()
            .join(" > ");
        logging::info(&format!("清晰度阶梯（高 → 低）：{names}"));
    }

    if let Some(expected) = flow.awaiting.as_ref().map(|item| item.definition.clone()) {
        if let Some(definition) = info.definition.as_deref() {
            if definition != expected {
                logging::info(&format!(
                    "忽略非目标清晰度回调：{definition}（期望 {expected}）"
                ));
                return Ok(());
            }
        }
        flow.awaiting = None;
        if let Some(index) = flow
            .ladder
            .iter()
            .position(|format| format.fn_name.as_deref() == Some(expected.as_str()))
        {
            flow.index = Some(index);
        }
        return play_info(info, flow, mpv, webview, view);
    }

    if !flow.played_any {
        let current_index = info
            .definition
            .as_deref()
            .and_then(|definition| definition_index(flow, definition));
        flow.index = current_index.or(Some(0));
        if flow.ladder.len() > 1
            && current_index != Some(0)
            && request_quality_at(flow, 0, "默认使用最高清晰度", webview)
        {
            return Ok(());
        }
        return play_info(info, flow, mpv, webview, view);
    }

    if let (Some(current), Some(definition)) = (
        flow.index
            .and_then(|index| flow.ladder.get(index))
            .and_then(|format| format.fn_name.as_deref()),
        info.definition.as_deref(),
    ) {
        if current != definition && !flow.ladder.is_empty() {
            logging::info(&format!("忽略旧清晰度回调：{definition}（当前 {current}）"));
            return Ok(());
        }
    }
    play_info(info, flow, mpv, webview, view)
}

fn play_info(
    info: LiveInfo,
    flow: &mut QualityFlow,
    mpv: &mut MpvController,
    webview: &WebView,
    view: ViewContext<'_>,
) -> Result<()> {
    flow.awaiting = None;
    flow.played_any = true;
    flow.encrypt = info.encryption();
    if let Some(index) = info
        .definition
        .as_deref()
        .and_then(|definition| definition_index(flow, definition))
    {
        flow.index = Some(index);
    }
    if info.encrypted() {
        enter_official_mode(flow, mpv, webview, view);
        return Ok(());
    }

    let was_official = flow.mode == PlaybackMode::Official;
    if was_official {
        logging::info("保留官方画面作为遮挡，等待新原生播放器窗口");
    }
    if !set_official_mode(flow, webview, false) {
        logging::warn("同步原生模式失败，继续启动 mpv");
    }
    match mpv.play(&info.play_url) {
        Ok(()) => {
            if was_official {
                leave_official_mode(flow, view.auth_window, view.bridge_visible);
            }
            let label = flow
                .index
                .map(|index| quality_label(flow, index))
                .unwrap_or_else(|| info.definition.clone().unwrap_or_default());
            logging::info(&format!("开始原生播放：{label}"));
            flow.native_started_at = Some(Instant::now());
            flow.mpv_expected = true;
            Ok(())
        }
        Err(error) => {
            flow.mpv_expected = false;
            logging::error(&format!("原生播放启动失败: {error:#}"));
            if was_official {
                if !set_official_mode(flow, webview, true) {
                    logging::error("恢复官方播放器失败");
                }
                logging::info("原生播放器启动失败，继续使用官方播放器");
            }
            let next = flow.index.map(|index| index + 1).unwrap_or(0);
            if request_quality_at(flow, next, "原生播放启动失败", webview) {
                Ok(())
            } else {
                Err(anyhow::anyhow!(
                    "原生播放启动失败且没有更低清晰度：{error:#}"
                ))
            }
        }
    }
}

fn enter_official_mode(
    flow: &mut QualityFlow,
    mpv: &mut MpvController,
    webview: &WebView,
    view: ViewContext<'_>,
) {
    flow.mode = PlaybackMode::Official;
    flow.official_pending = true;
    flow.official_playing = false;
    flow.official_started_at = Some(Instant::now());
    flow.mpv_expected = false;
    show_official_window(view.auth_window, view.screen, flow.official_fullscreen);
    mpv.stop();
    if !set_official_mode(flow, webview, true) {
        logging::warn("启动官方播放器失败，保留官方窗口");
    }
    let label = flow
        .index
        .map(|index| quality_label(flow, index))
        .unwrap_or_default();
    logging::info(&format!(
        "使用官方播放器（加密频道 encrypt={}，清晰度 {}）",
        flow.encrypt.unwrap_or(0),
        label
    ));
}

fn set_official_mode(flow: &mut QualityFlow, webview: &WebView, official: bool) -> bool {
    let native = !official;
    if flow.native_mode == Some(native) {
        return true;
    }
    let script = if official {
        "window.__yspSetNativeMode&&window.__yspSetNativeMode(false);\
         window.__yspUseOfficialPlayer&&window.__yspUseOfficialPlayer();\
         window.__yspFocusOfficialVideo&&window.__yspFocusOfficialVideo();"
    } else {
        "window.__yspSetNativeMode&&window.__yspSetNativeMode(true);\
         window.__yspPauseOfficialVideo&&window.__yspPauseOfficialVideo();"
    };
    match webview.evaluate_script(script) {
        Ok(()) => {
            flow.native_mode = Some(native);
            logging::info(if official {
                "网页播放器切为官方模式"
            } else {
                "网页播放器切为原生模式并静音"
            });
            true
        }
        Err(error) => {
            logging::warn(&format!(
                "切换网页播放器模式失败（official={official}）: {error}"
            ));
            false
        }
    }
}

fn leave_official_mode(flow: &mut QualityFlow, auth_window: &Window, bridge_visible: bool) {
    if flow.mode != PlaybackMode::Official {
        return;
    }
    auth_window.set_fullscreen(None);
    auth_window.set_decorations(bridge_visible);
    auth_window.set_visible(bridge_visible);
    if bridge_visible {
        auth_window.set_title("YSP Live Auth Bridge");
        auth_window.set_inner_size(tao::dpi::PhysicalSize::new(960, 540));
    }
    flow.mode = PlaybackMode::Native;
    flow.official_pending = false;
    flow.official_playing = false;
    flow.official_started_at = None;
    logging::info("切回原生 mpv 播放");
}

fn show_official_window(auth_window: &Window, screen: ScreenBounds, fullscreen: bool) {
    auth_window.set_title("YSP Live");
    auth_window.set_decorations(false);
    if fullscreen {
        auth_window.set_fullscreen(Some(Fullscreen::Borderless(None)));
    } else {
        auth_window.set_fullscreen(None);
        let width = ((1280.0 * screen.scale) as u32)
            .min(screen.width)
            .max((640u32).min(screen.width));
        let height = ((720.0 * screen.scale) as u32)
            .min(screen.height)
            .max((360u32).min(screen.height));
        auth_window.set_inner_size(tao::dpi::PhysicalSize::new(width, height));
        auth_window.set_outer_position(tao::dpi::PhysicalPosition::new(
            screen.x + (screen.width.saturating_sub(width) / 2) as i32,
            screen.y + (screen.height.saturating_sub(height) / 2) as i32,
        ));
    }
    auth_window.set_visible(true);
    auth_window.set_focus();
}

fn show_transition(
    transition_window: &Window,
    transition_webview: &WebView,
    channel_name: &str,
    screen: ScreenBounds,
    transition: &mut TransitionState,
) {
    transition_window.set_outer_position(PhysicalPosition::new(screen.x, screen.y));
    transition_window.set_inner_size(PhysicalSize::new(screen.width, screen.height));
    transition_window.set_always_on_top(true);
    let script = transition::channel_script(channel_name);
    if let Err(error) = transition_webview.evaluate_script(&script) {
        logging::warn(&format!("更新切台过渡频道名失败: {error}"));
    }
    transition_window.set_visible(true);
    raise_topmost(transition_window);
    transition.active = true;
    transition.started_at = Some(Instant::now());
    transition.last_raised_at = Some(Instant::now());
    logging::info(&format!("显示切台过渡页：{channel_name}"));
}

fn hide_transition(transition_window: &Window, transition: &mut TransitionState) {
    if !transition.active {
        return;
    }
    transition_window.set_visible(false);
    transition.active = false;
    transition.started_at = None;
    transition.last_raised_at = None;
    logging::info("隐藏切台过渡页：新播放器已就绪");
}

fn request_quality_at(
    flow: &mut QualityFlow,
    index: usize,
    reason: &str,
    webview: &WebView,
) -> bool {
    let Some(format) = flow.ladder.get(index).cloned() else {
        return false;
    };
    let Some(definition) = format.fn_name.clone() else {
        return false;
    };
    let quoted = match serde_json::to_string(&definition) {
        Ok(value) => value,
        Err(error) => {
            logging::error(&format!("清晰度参数编码失败: {error}"));
            return false;
        }
    };
    let script = format!(
        "(function(){{try{{return !!(window.__yspApplyLiveQuality&&\
         window.__yspApplyLiveQuality({quoted}));}}catch(e){{return false;}}}})()"
    );
    if let Err(error) = webview.evaluate_script(&script) {
        logging::error(&format!("请求清晰度 {definition} 失败: {error}"));
        return false;
    }
    flow.index = Some(index);
    flow.awaiting = Some(AwaitingQuality {
        definition: definition.clone(),
        started_at: Instant::now(),
    });
    logging::info(&format!(
        "{reason}：切换至 {}（{}）",
        format.label(),
        definition
    ));
    true
}

fn definition_index(flow: &QualityFlow, definition: &str) -> Option<usize> {
    flow.ladder
        .iter()
        .position(|format| format.fn_name.as_deref() == Some(definition))
}

fn quality_label(flow: &QualityFlow, index: usize) -> String {
    flow.ladder
        .get(index)
        .map(StreamFormat::label)
        .or_else(|| {
            flow.ladder
                .get(index)
                .and_then(|format| format.fn_name.clone())
        })
        .unwrap_or_else(|| format!("清晰度 #{index}"))
}

fn screen_bounds(event_loop: &EventLoop<()>) -> ScreenBounds {
    let monitor = event_loop
        .primary_monitor()
        .or_else(|| event_loop.available_monitors().next());
    if let Some(monitor) = monitor {
        let size = monitor.size();
        let position = monitor.position();
        ScreenBounds {
            x: position.x,
            y: position.y,
            width: size.width,
            height: size.height,
            scale: monitor.scale_factor(),
        }
    } else {
        ScreenBounds {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
            scale: 1.0,
        }
    }
}

fn drawer_geometry(screen: ScreenBounds) -> (PhysicalPosition<i32>, PhysicalSize<u32>) {
    let width = ((760.0 * screen.scale) as u32)
        .min((screen.width as f64 * 0.56) as u32)
        .max(360)
        .min(screen.width);
    (
        PhysicalPosition::new(screen.x, screen.y),
        PhysicalSize::new(width, screen.height),
    )
}

fn controls_geometry(screen: ScreenBounds) -> (PhysicalPosition<i32>, PhysicalSize<u32>) {
    let margin = (16.0 * screen.scale) as u32;
    let width = ((480.0 * screen.scale) as u32)
        .min(screen.width.saturating_sub(margin * 2).max(320))
        .max(320)
        .min(screen.width);
    let height = ((66.0 * screen.scale) as u32).min(screen.height);
    (
        PhysicalPosition::new(
            screen.x + screen.width as i32 - width as i32 - margin as i32,
            screen.y + margin as i32,
        ),
        PhysicalSize::new(width, height),
    )
}

fn quality_geometry(screen: ScreenBounds) -> (PhysicalPosition<i32>, PhysicalSize<u32>) {
    let margin = (20.0 * screen.scale) as u32;
    let width = ((620.0 * screen.scale) as u32)
        .min(screen.width.saturating_sub(margin * 2).max(320))
        .max(320)
        .min(screen.width);
    let height = ((66.0 * screen.scale) as u32).min(screen.height);
    (
        PhysicalPosition::new(
            screen.x + screen.width as i32 - width as i32 - margin as i32,
            screen.y + screen.height.saturating_sub(height + margin) as i32,
        ),
        PhysicalSize::new(width, height),
    )
}

#[derive(serde::Serialize)]
struct ControlQuality {
    label: String,
    definition: String,
}

fn sync_actions(
    webview: &WebView,
    catalog: &ChannelCatalog,
    current_pid: Option<&str>,
    fullscreen: bool,
    last_signature: &mut String,
) {
    let channel_name = current_pid
        .and_then(|pid| catalog.find_pid(pid))
        .map(|channel| channel.name.clone())
        .unwrap_or_else(|| "直播".to_string());
    let signature = format!("{channel_name}|{fullscreen}");
    if signature == *last_signature {
        return;
    }
    let Ok(channel_name_json) = serde_json::to_string(&channel_name) else {
        return;
    };
    let script =
        format!("window.yspSetActions&&window.yspSetActions({fullscreen},{channel_name_json});");
    if let Err(error) = webview.evaluate_script(&script) {
        logging::warn(&format!("更新右上角控制条失败: {error}"));
        return;
    }
    *last_signature = signature;
}

fn sync_quality(webview: &WebView, flow: &QualityFlow, last_signature: &mut String) {
    let options = flow
        .ladder
        .iter()
        .filter_map(|format| {
            Some(ControlQuality {
                label: format.label(),
                definition: format.fn_name.clone()?,
            })
        })
        .collect::<Vec<_>>();
    let current_definition = flow
        .index
        .and_then(|index| flow.ladder.get(index))
        .and_then(|format| format.fn_name.as_deref());
    let current = current_definition
        .and_then(|definition| {
            options
                .iter()
                .position(|item| item.definition == definition)
        })
        .map(|index| index as i32)
        .unwrap_or(-1);
    let busy = flow.awaiting.is_some();

    let quality_signature = format!(
        "{current}|{busy}|{}",
        options
            .iter()
            .map(|item| format!("{}={}", item.definition, item.label))
            .collect::<Vec<_>>()
            .join(",")
    );
    if quality_signature == *last_signature {
        return;
    }
    let Ok(options) = serde_json::to_string(&options) else {
        return;
    };
    let script = format!("window.yspSetQuality&&window.yspSetQuality({options},{current},{busy});");
    if let Err(error) = webview.evaluate_script(&script) {
        logging::warn(&format!("更新右下角清晰度控制失败: {error}"));
        return;
    }
    *last_signature = quality_signature;
}

fn pid_from_url(raw: &str) -> Option<String> {
    Url::parse(raw)
        .ok()?
        .query_pairs()
        .find(|(key, _)| key == "pid")
        .map(|(_, value)| value.into_owned())
}

fn playback_bounds(
    mpv: &MpvController,
    flow: &QualityFlow,
    auth_window: &Window,
    screen: ScreenBounds,
) -> ScreenBounds {
    if flow.mode == PlaybackMode::Official {
        if let Ok(position) = auth_window.outer_position() {
            let size = auth_window.inner_size();
            if size.width > 0 && size.height > 0 {
                return ScreenBounds {
                    x: position.x,
                    y: position.y,
                    width: size.width,
                    height: size.height,
                    scale: screen.scale,
                };
            }
        }
    }
    mpv.window_rect()
        .map(|rect| ScreenBounds {
            x: rect.left,
            y: rect.top,
            width: rect.width.max(320) as u32,
            height: rect.height.max(180) as u32,
            scale: screen.scale,
        })
        .unwrap_or(screen)
}

fn show_overlays(
    drawer_window: &Window,
    controls_window: &Window,
    quality_window: &Window,
    bounds: ScreenBounds,
    drawer: &mut DrawerState,
) {
    layout_overlays(drawer_window, controls_window, quality_window, bounds);
    if !drawer.visible {
        drawer.visible = true;
        drawer.shown_at = Some(Instant::now());
        drawer_window.set_visible(true);
        controls_window.set_visible(true);
        quality_window.set_visible(true);
        drawer_window.set_always_on_top(true);
        controls_window.set_always_on_top(true);
        quality_window.set_always_on_top(true);
        raise_topmost(drawer_window);
        raise_topmost(controls_window);
        raise_topmost(quality_window);
        logging::info("显示频道、桌面按钮与清晰度");
    }
    drawer.hide_at = Some(Instant::now() + OVERLAY_AUTO_HIDE);
    drawer.scroll_at = Some(Instant::now() + Duration::from_millis(350));
}

fn layout_overlays(
    drawer_window: &Window,
    controls_window: &Window,
    quality_window: &Window,
    bounds: ScreenBounds,
) {
    let margin = ((16.0 * bounds.scale) as u32).min(bounds.width / 6);
    let drawer_width = ((760.0 * bounds.scale) as u32)
        .min((bounds.width as f64 * 0.56) as u32)
        .max((320u32).min(bounds.width))
        .min(bounds.width);
    drawer_window.set_outer_position(PhysicalPosition::new(bounds.x, bounds.y));
    drawer_window.set_inner_size(PhysicalSize::new(drawer_width, bounds.height));

    let controls_width = ((480.0 * bounds.scale) as u32)
        .min(bounds.width.saturating_sub(margin * 2).max(320))
        .max(320)
        .min(bounds.width);
    let controls_height = ((66.0 * bounds.scale) as u32).min(bounds.height);
    controls_window.set_outer_position(PhysicalPosition::new(
        bounds.x + bounds.width as i32 - controls_width as i32 - margin as i32,
        bounds.y + margin as i32,
    ));
    controls_window.set_inner_size(PhysicalSize::new(controls_width, controls_height));

    let quality_margin = ((20.0 * bounds.scale) as u32).min(bounds.height / 6);
    let quality_width = ((620.0 * bounds.scale) as u32)
        .min(bounds.width.saturating_sub(quality_margin * 2).max(320))
        .max(320)
        .min(bounds.width);
    let quality_height = ((66.0 * bounds.scale) as u32).min(bounds.height);
    quality_window.set_outer_position(PhysicalPosition::new(
        bounds.x + bounds.width as i32 - quality_width as i32 - quality_margin as i32,
        bounds.y
            + bounds
                .height
                .saturating_sub(quality_height + quality_margin) as i32,
    ));
    quality_window.set_inner_size(PhysicalSize::new(quality_width, quality_height));
}

#[cfg(windows)]
fn raise_topmost(window: &Window) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, HWND_TOPMOST, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW,
    };
    unsafe {
        SetWindowPos(
            window.hwnd() as *mut core::ffi::c_void,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
        );
    }
}

#[cfg(not(windows))]
fn raise_topmost(_window: &Window) {}

fn hide_overlays(
    drawer_window: &Window,
    controls_window: &Window,
    quality_window: &Window,
    drawer: &mut DrawerState,
) {
    if drawer.visible {
        drawer_window.set_visible(false);
        controls_window.set_visible(false);
        quality_window.set_visible(false);
        drawer.visible = false;
        logging::info("收起频道、桌面按钮与清晰度");
    }
    drawer.hide_at = None;
    drawer.shown_at = None;
}

fn set_current(webview: &WebView, pid: Option<&str>) {
    let quoted = serde_json::to_string(pid.unwrap_or("")).unwrap_or_else(|_| "\"\"".to_string());
    let script = format!("window.yspSetCurrent&&window.yspSetCurrent({quoted});");
    if let Err(error) = webview.evaluate_script(&script) {
        logging::warn(&format!("更新频道高亮失败: {error}"));
    }
}

fn set_guide(webview: &WebView, pid: &str, programs: &[EpgProgram], status: &str, message: &str) {
    let pid = serde_json::to_string(pid).unwrap_or_else(|_| "\"\"".to_string());
    let programs = serde_json::to_string(programs).unwrap_or_else(|_| "[]".to_string());
    let status = serde_json::to_string(status).unwrap_or_else(|_| "\"error\"".to_string());
    let message = serde_json::to_string(message).unwrap_or_else(|_| "\"\"".to_string());
    let script =
        format!("window.yspSetGuide&&window.yspSetGuide({pid},{programs},{status},{message});");
    if let Err(error) = webview.evaluate_script(&script) {
        logging::warn(&format!("更新节目单失败: {error}"));
    }
}

fn request_guide(
    webview: &WebView,
    drawer: &mut DrawerState,
    cache: &mut HashMap<String, (String, Vec<EpgProgram>)>,
    tx: &Sender<EpgResult>,
) {
    let Some(pid) = drawer.current_pid.clone() else {
        set_guide(webview, "", &[], "idle", "");
        return;
    };
    let date = guide::today_key();
    if let Some((cached_date, programs)) = cache.get(&pid) {
        if cached_date == &date {
            let status = if programs.is_empty() {
                "empty"
            } else {
                "ready"
            };
            set_guide(webview, &pid, programs, status, "");
            return;
        }
    }

    drawer.generation += 1;
    let generation = drawer.generation;
    set_guide(webview, &pid, &[], "loading", "");
    let pid_for_thread = pid.clone();
    let tx = tx.clone();
    thread::spawn(move || {
        let result = guide::fetch_today(&pid_for_thread).map_err(|error| format!("{error:#}"));
        let _ = tx.send(EpgResult {
            generation,
            pid: pid_for_thread,
            result,
        });
    });
    logging::info(&format!("加载节目单：PID {pid}，日期 {date}"));
}

fn switch_channel(flow: &mut QualityFlow, webview: &WebView, channel: &Channel) -> Result<()> {
    logging::info(&format!(
        "切换频道：{}（PID {}）",
        channel.name, channel.pid
    ));
    let page_url = channel.page_url()?;
    webview.load_url(&page_url).context("切换频道页面失败")?;
    flow.reset();
    Ok(())
}

fn fatal_error(message: &str) {
    logging::error(message);
    dialog_error("YSP Live 播放失败", message);
}

fn show_switch_error(message: &str) {
    dialog_error("YSP Live 切换频道失败", message);
}

fn dialog_error(title: &str, message: &str) {
    ysp_desktop_ui::dialog::show_error(
        title,
        message,
        logging::log_path().map(|path| path.as_path()),
    );
}

impl Config {
    fn parse() -> Result<Self> {
        let mut start_url = DEFAULT_START_URL.to_string();
        let mut visible = std::env::var_os("YSP_BRIDGE_VISIBLE").is_some();
        let mut run_seconds = None;

        let mut args = std::env::args().skip(1);
        while let Some(argument) = args.next() {
            match argument.as_str() {
                "--help" | "-h" => {
                    print_help();
                    std::process::exit(0);
                }
                "--list-channels" => {
                    let catalog = ChannelCatalog::bundled()?;
                    for channel in &catalog.channels {
                        println!(
                            "{}\t{}\t{}\t{}",
                            channel.kind.label(),
                            channel.name,
                            channel.pid,
                            channel.badge().unwrap_or("-")
                        );
                    }
                    std::process::exit(0);
                }
                "--debug-visible" | "--visible" => visible = true,
                "--channel" => {
                    let name = args.next().context("--channel 需要频道名称，例如 CCTV1")?;
                    let catalog = ChannelCatalog::bundled()?;
                    let channel = catalog
                        .find_name(&name)
                        .with_context(|| format!("找不到频道: {name}"))?;
                    start_url = channel.page_url()?;
                }
                "--pid" => {
                    let pid = args.next().context("--pid 需要频道 PID")?;
                    ysp_core::validate_pid(&pid)?;
                    start_url = format!("https://yangshipin.cn/tv/home?pid={pid}");
                }
                "--url" => {
                    start_url = args.next().context("--url 需要完整地址")?;
                }
                "--run-seconds" => {
                    let value = args.next().context("--run-seconds 需要秒数")?;
                    run_seconds = Some(value.parse().context("--run-seconds 必须是整数")?);
                }
                other if !other.starts_with('-') => {
                    start_url = other.to_string();
                }
                other => bail!("未知参数: {other}"),
            }
        }

        if run_seconds.is_none() {
            run_seconds = match std::env::var("YSP_RUN_SECONDS") {
                Ok(value) => Some(value.parse().context("YSP_RUN_SECONDS 必须是整数")?),
                Err(std::env::VarError::NotPresent) => None,
                Err(std::env::VarError::NotUnicode(_)) => {
                    bail!("YSP_RUN_SECONDS 不是有效的 Unicode 文本")
                }
            };
        }

        validate_start_url(&start_url)?;

        Ok(Self {
            start_url,
            visible,
            run_seconds,
        })
    }
}

fn validate_start_url(raw: &str) -> Result<()> {
    let url = Url::parse(raw).context("启动 URL 无效")?;
    if url.scheme() != "https" {
        bail!("启动 URL 必须使用 HTTPS");
    }
    if !url.username().is_empty() || url.password().is_some() {
        bail!("启动 URL 不能包含用户凭据");
    }
    let host = url.host_str().context("启动 URL 缺少主机名")?;
    if !is_allowed_yangshipin_host(host) {
        bail!("启动 URL 必须位于 yangshipin.cn 域名");
    }
    Ok(())
}

fn is_allowed_auth_navigation(raw: &str) -> bool {
    if raw == "about:blank" {
        return true;
    }
    Url::parse(raw).is_ok_and(|url| {
        url.scheme() == "https"
            && url.username().is_empty()
            && url.password().is_none()
            && url.host_str().is_some_and(is_allowed_bridge_host)
    })
}

fn is_allowed_bridge_source(raw: &str) -> bool {
    Url::parse(raw).is_ok_and(|url| {
        url.scheme() == "https"
            && url.username().is_empty()
            && url.password().is_none()
            && url.host_str().is_some_and(is_allowed_bridge_host)
    })
}

fn is_allowed_bridge_host(host: &str) -> bool {
    let host = host.to_ascii_lowercase();
    ["yangshipin.cn", "cctv.com", "cctv.cn", "cntv.cn"]
        .iter()
        .any(|domain| host == *domain || host.ends_with(&format!(".{domain}")))
}

fn is_allowed_yangshipin_host(host: &str) -> bool {
    let host = host.to_ascii_lowercase();
    host == "yangshipin.cn" || host.ends_with(".yangshipin.cn")
}

fn print_help() {
    println!(
        "YSP Live 隐藏 WebView + mpv 原型\n\
         \n\
         默认加载: {DEFAULT_START_URL}\n\
         \n\
         参数:\n\
           --channel <名称>     按频道名称启动，例如 CCTV1\n\
           --pid <PID>          按频道 PID 启动\n\
           --url <HTTPS URL>    指定 yangshipin.cn 页面\n\
           --debug-visible      显示 1:1 调试窗口\n\
           --run-seconds <秒>   自动退出，用于自动化验证\n\
           --list-channels      列出内置频道并退出\n\
         \n\
         交互:\n\
           鼠标移动显示左侧频道与右上角控制，静止 5 秒后收起\n\
           右上角可切换清晰度、缩回窗口、进入全屏或退出\n\
           Esc 收起控制层；Ctrl+Q 直接退出\n\
         \n\
         环境变量:\n\
           YSP_MPV              mpv 可执行文件路径\n\
           YSP_BRIDGE_VISIBLE   非空时显示鉴权 WebView\n\
           YSP_RUN_SECONDS      自动退出秒数\n"
    );
}
