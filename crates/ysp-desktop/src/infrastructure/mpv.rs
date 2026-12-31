use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use ysp_core::PlayUrl;

use crate::infrastructure::logging;

const MAX_STUCK_MPV_TRACKED: usize = 8;

#[derive(Clone, Copy, Debug)]
pub struct WindowRect {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
}

trait Reapable {
    fn pid(&self) -> u32;
    fn is_exited(&mut self) -> bool;
}

impl Reapable for Child {
    fn pid(&self) -> u32 {
        self.id()
    }

    fn is_exited(&mut self) -> bool {
        !matches!(self.try_wait(), Ok(None))
    }
}

/// 跟踪未能正常退出的 `mpv` 子进程（例如卡死在显卡驱动/内核态），
/// 防止切台时不断派生僵尸进程堆积内存与句柄。
struct StuckProcessTracker<T> {
    entries: Vec<T>,
}

impl<T: Reapable> StuckProcessTracker<T> {
    const fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    fn reap(&mut self) {
        self.entries.retain_mut(|item| !item.is_exited());
    }

    fn record(&mut self, child: T) {
        self.reap();
        if self.entries.len() >= MAX_STUCK_MPV_TRACKED {
            self.entries.remove(0);
        }
        self.entries.push(child);
    }

    fn active_pids(&mut self) -> Vec<u32> {
        self.reap();
        self.entries.iter().map(Reapable::pid).collect()
    }

    fn check_can_spawn(&mut self) -> Result<()> {
        let pids = self.active_pids();
        if pids.is_empty() {
            return Ok(());
        }
        let pid_list = pids
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        bail!(
            "检测到上一任 mpv.exe（PID: {pid_list}）未能正常退出（可能卡在显卡驱动或内核态）；\
             已暂停新建播放器以防僵尸进程堆积，建议重启系统"
        );
    }
}

fn build_ipc_command(args: &[&str], request_id: u64) -> String {
    let mut line = serde_json::json!({
        "command": args,
        "request_id": request_id,
    })
    .to_string();
    line.push('\n');
    line
}

fn parse_ipc_reply(line: &str, expected_id: u64) -> Option<std::result::Result<(), String>> {
    let value: serde_json::Value = serde_json::from_str(line).ok()?;
    let id = value.get("request_id")?.as_u64()?;
    if id != expected_id {
        return None;
    }
    match value.get("error").and_then(|v| v.as_str()) {
        Some("success") => Some(Ok(())),
        Some(err) => Some(Err(format!("mpv IPC 返回错误: {err}"))),
        None => Some(Err("mpv IPC 返回缺少 error 字段".to_string())),
    }
}

fn wait_child_bounded(child: &mut Child, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        match child.try_wait() {
            Ok(Some(_)) | Err(_) => return true,
            Ok(None) => std::thread::sleep(Duration::from_millis(25)),
        }
    }
    !matches!(child.try_wait(), Ok(None))
}

#[cfg(windows)]
fn assign_to_kill_on_close_job(child: &Child) {
    use std::ffi::c_void;
    use std::os::windows::io::AsRawHandle;
    use std::sync::OnceLock;
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };

    static JOB: OnceLock<Option<isize>> = OnceLock::new();
    let job_handle = JOB.get_or_init(|| unsafe {
        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if job.is_null() {
            return None;
        }
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let ok = SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            &info as *const _ as *const c_void,
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        );
        if ok == 0 {
            return None;
        }
        Some(job as isize)
    });
    if let Some(job) = *job_handle {
        unsafe {
            let _ = AssignProcessToJobObject(job as _, child.as_raw_handle() as _);
        }
    }
}

#[cfg(not(windows))]
fn assign_to_kill_on_close_job(_child: &Child) {}

fn send_ipc_payload(
    pipe: &str,
    payload: String,
    wait_reply: bool,
    request_id: u64,
    timeout: Duration,
) -> Result<()> {
    let pipe = pipe.to_string();
    let (tx, rx) = std::sync::mpsc::channel();
    let deadline = Instant::now() + timeout;

    std::thread::spawn(move || {
        let result = send_ipc_inner(&pipe, &payload, wait_reply, request_id, deadline);
        let _ = tx.send(result);
    });

    let remaining = deadline.saturating_duration_since(Instant::now());
    match rx.recv_timeout(remaining) {
        Ok(res) => res,
        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => bail!("mpv IPC 操作超时"),
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
            bail!("mpv IPC 通信线程意外退出")
        }
    }
}

fn send_ipc_inner(
    pipe: &str,
    payload: &str,
    wait_reply: bool,
    request_id: u64,
    deadline: Instant,
) -> Result<()> {
    use std::io::{ErrorKind, Write};

    #[cfg(windows)]
    const ERROR_PIPE_BUSY: i32 = 231;

    let mut file = loop {
        match std::fs::OpenOptions::new()
            .read(wait_reply)
            .write(true)
            .open(pipe)
        {
            Ok(f) => break f,
            Err(error)
                if Instant::now() < deadline
                    && (error.kind() == ErrorKind::NotFound || {
                        #[cfg(windows)]
                        {
                            error.raw_os_error() == Some(ERROR_PIPE_BUSY)
                        }
                        #[cfg(not(windows))]
                        {
                            false
                        }
                    }) =>
            {
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(error) => return Err(anyhow::anyhow!("连接 mpv IPC 失败: {error}")),
        }
    };

    file.write_all(payload.as_bytes())
        .context("写入 mpv IPC 命令失败")?;
    file.flush().context("刷新 mpv IPC 命令失败")?;

    if !wait_reply {
        return Ok(());
    }

    #[cfg(windows)]
    {
        use std::io::Read;
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::System::Pipes::PeekNamedPipe;

        let mut pending = Vec::new();
        let mut buf = [0u8; 4096];
        while Instant::now() < deadline {
            let mut available = 0u32;
            let ok = unsafe {
                PeekNamedPipe(
                    file.as_raw_handle() as _,
                    std::ptr::null_mut(),
                    0,
                    std::ptr::null_mut(),
                    &mut available,
                    std::ptr::null_mut(),
                )
            };
            if ok == 0 {
                bail!("mpv IPC 管道已断开");
            }
            if available == 0 {
                std::thread::sleep(Duration::from_millis(15));
                continue;
            }
            let want = (available as usize).min(buf.len());
            let n = file
                .read(&mut buf[..want])
                .context("读取 mpv IPC 回复失败")?;
            if n == 0 {
                bail!("mpv IPC 管道提前结束");
            }
            pending.extend_from_slice(&buf[..n]);
            while let Some(pos) = pending.iter().position(|&b| b == b'\n') {
                let line_bytes: Vec<u8> = pending.drain(..=pos).collect();
                if let Ok(line) = std::str::from_utf8(&line_bytes) {
                    if let Some(reply) = parse_ipc_reply(line.trim_end(), request_id) {
                        return reply.map_err(|e| anyhow::anyhow!(e));
                    }
                }
            }
        }
        bail!("等待 mpv IPC 回复超时");
    }

    #[cfg(not(windows))]
    {
        let _ = request_id;
        Ok(())
    }
}

pub struct MpvController {
    executable: Option<PathBuf>,
    child: Option<Child>,
    ipc_path: Option<String>,
    sequence: u64,
    fullscreen: bool,
    stuck: StuckProcessTracker<Child>,
}

impl MpvController {
    pub fn new() -> Self {
        Self {
            executable: locate_mpv(),
            child: None,
            ipc_path: None,
            sequence: 0,
            fullscreen: true,
            stuck: StuckProcessTracker::new(),
        }
    }

    pub fn executable(&self) -> Option<&Path> {
        self.executable.as_deref()
    }

    pub fn process_id(&self) -> Option<u32> {
        self.child.as_ref().map(Child::id)
    }

    pub fn is_fullscreen(&self) -> bool {
        self.fullscreen
    }

    pub fn is_running(&mut self) -> bool {
        let Some(child) = self.child.as_mut() else {
            return false;
        };
        match child.try_wait() {
            Ok(None) => true,
            Ok(Some(status)) => {
                logging::info(&format!("mpv 已退出: {status}"));
                self.child = None;
                self.ipc_path = None;
                false
            }
            Err(error) => {
                logging::error(&format!("等待 mpv 状态失败: {error}"));
                false
            }
        }
    }

    pub fn play(&mut self, stream: &PlayUrl) -> Result<()> {
        // 优先通过 IPC `loadfile` 复用存活的 mpv 进程，避免切台反复销毁/重建 GPU 上下文。
        if self.is_running() {
            if let Some(pipe) = self.ipc_path.clone() {
                let payload = build_ipc_command(&["loadfile", stream.as_str(), "replace"], 1);
                match send_ipc_payload(&pipe, payload, true, 1, Duration::from_secs(2)) {
                    Ok(()) => {
                        logging::info(&format!(
                            "已通过 IPC 复用 mpv 切台，HLS 主机 {}",
                            stream.host()
                        ));
                        return Ok(());
                    }
                    Err(error) => {
                        logging::warn(&format!("复用 mpv 切台失败，将优雅重启：{error:#}"));
                    }
                }
            }
            self.stop();
        }

        self.stuck.check_can_spawn()?;

        let executable = self
            .executable
            .clone()
            .context("未找到 mpv，可通过 YSP_MPV 指定 mpv.exe 路径")?;

        self.sequence = self.sequence.wrapping_add(1);
        let ipc_path = format!(
            r"\\.\pipe\ysp-live-{}-{}",
            std::process::id(),
            self.sequence
        );

        let mut command = Command::new(&executable);
        command
            .arg("--no-config")
            .arg("--force-window=yes")
            .arg("--fullscreen=yes")
            .arg("--ontop=yes")
            .arg("--no-osc")
            .arg("--osd-level=0")
            .arg("--input-default-bindings=no")
            .arg("--keep-open=no")
            .arg("--idle=no")
            .arg("--hwdec=auto-safe")
            .arg("--vo=gpu-next")
            .arg("--cache=yes")
            .arg("--demuxer-max-bytes=128MiB")
            .arg("--network-timeout=15")
            .arg("--volume=100")
            .arg("--title=YSP Live")
            .arg(format!("--input-ipc-server={ipc_path}"))
            .arg(
                "--http-header-fields=Referer: https://yangshipin.cn/\r\n\
                 User-Agent: Mozilla/5.0 (Windows NT 10.0; Win64; x64) \
                 AppleWebKit/537.36 (KHTML, like Gecko) \
                 Chrome/131.0.0.0 Safari/537.36",
            )
            .arg(stream.as_str())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }

        let mut child = command
            .spawn()
            .with_context(|| format!("启动 mpv 失败: {}", executable.display()))?;
        assign_to_kill_on_close_job(&child);
        let process_id = child.id();

        if !wait_for_window(process_id, Duration::from_secs(3)) {
            self.terminate_child(child, Some(&ipc_path));
            bail!("新播放器窗口未就绪，已清理启动失败的播放器");
        }
        std::thread::sleep(Duration::from_millis(100));
        if let Ok(Some(status)) = child.try_wait() {
            bail!("新播放器提前退出（{status}）");
        }

        self.child = Some(child);
        self.ipc_path = Some(ipc_path);
        self.fullscreen = true;

        logging::info(&format!(
            "已启动 mpv: {}，HLS 主机 {}",
            executable.display(),
            stream.host()
        ));
        Ok(())
    }

    pub fn set_fullscreen(&mut self, fullscreen: bool) -> Result<()> {
        if self.fullscreen == fullscreen {
            return Ok(());
        }
        let mut command = serde_json::json!({
            "command": ["set_property", "fullscreen", fullscreen],
            "request_id": 2,
        })
        .to_string();
        command.push('\n');
        self.send_ipc(&command)?;
        self.fullscreen = fullscreen;
        logging::info(if fullscreen {
            "播放器切换为全屏"
        } else {
            "播放器切换为窗口"
        });
        Ok(())
    }

    pub fn window_rect(&self) -> Option<WindowRect> {
        #[cfg(windows)]
        {
            let process_id = self.process_id()?;
            mpv_window_rect(process_id)
        }
        #[cfg(not(windows))]
        {
            None
        }
    }

    fn send_ipc(&self, command: &str) -> Result<()> {
        let Some(path) = self.ipc_path.as_deref() else {
            bail!("mpv IPC 尚未建立");
        };
        send_ipc_payload(
            path,
            command.to_string(),
            false,
            0,
            Duration::from_millis(500),
        )
    }

    fn terminate_child(&mut self, mut child: Child, ipc_path: Option<&str>) {
        let pid = child.id();
        if matches!(child.try_wait(), Ok(None)) {
            if let Some(pipe) = ipc_path {
                let quit = build_ipc_command(&["quit"], 0);
                let _ = send_ipc_payload(pipe, quit, false, 0, Duration::from_millis(400));
                let _ = wait_child_bounded(&mut child, Duration::from_millis(1800));
            }
        }
        if matches!(child.try_wait(), Ok(None)) {
            logging::warn(&format!(
                "mpv (PID {pid}) 未在限时内响应 quit，尝试强制结束"
            ));
            let _ = child.kill();
            let _ = wait_child_bounded(&mut child, Duration::from_secs(2));
        }
        if matches!(child.try_wait(), Ok(None)) {
            logging::error(&format!(
                "mpv (PID {pid}) 强制结束后仍未退出（疑似卡在显卡驱动/内核态）"
            ));
            self.stuck.record(child);
        }
    }

    pub fn stop(&mut self) {
        let child = self.child.take();
        let ipc_path = self.ipc_path.take();
        if let Some(child) = child {
            self.terminate_child(child, ipc_path.as_deref());
        }
    }
}

impl Drop for MpvController {
    fn drop(&mut self) {
        self.stop();
    }
}

pub fn locate_mpv() -> Option<PathBuf> {
    let mut candidates = Vec::new();

    if let Some(configured) = std::env::var_os("YSP_MPV") {
        let configured = PathBuf::from(configured);
        return configured.is_file().then_some(configured);
    }

    if let Ok(executable) = std::env::current_exe() {
        if let Some(directory) = executable.parent() {
            candidates.push(directory.join(if cfg!(windows) { "mpv.exe" } else { "mpv" }));
            candidates.push(directory.join("mpv").join(if cfg!(windows) {
                "mpv.exe"
            } else {
                "mpv"
            }));
        }
    }

    if let Some(path) = std::env::var_os("PATH") {
        for directory in std::env::split_paths(&path) {
            candidates.push(directory.join(if cfg!(windows) { "mpv.exe" } else { "mpv" }));
        }
    }

    #[cfg(windows)]
    {
        candidates.push(PathBuf::from(r"C:\Program Files\mpv\mpv.exe"));
        candidates.push(PathBuf::from(r"C:\Program Files (x86)\mpv\mpv.exe"));
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        candidates.push(PathBuf::from("/usr/bin/mpv"));
        candidates.push(PathBuf::from("/usr/local/bin/mpv"));
        candidates.push(PathBuf::from("/snap/bin/mpv"));
    }

    #[cfg(target_os = "macos")]
    {
        candidates.push(PathBuf::from("/opt/homebrew/bin/mpv"));
        candidates.push(PathBuf::from("/usr/local/bin/mpv"));
    }

    candidates.into_iter().find(|candidate| candidate.is_file())
}

pub fn assert_mpv_available(controller: &MpvController) -> Result<()> {
    if controller.executable().is_none() {
        if let Some(configured) = std::env::var_os("YSP_MPV") {
            let configured = PathBuf::from(configured);
            bail!(
                "YSP_MPV 指定的 mpv 不存在或不是文件：{}",
                configured.display()
            );
        }
        bail!("未找到 mpv。请安装 mpv，或设置环境变量 YSP_MPV 指向 mpv 可执行文件。");
    }
    Ok(())
}

#[cfg(windows)]
fn mpv_window_rect(process_id: u32) -> Option<WindowRect> {
    use std::ffi::c_void;
    use windows_sys::core::BOOL;
    use windows_sys::Win32::Foundation::{HWND, LPARAM, RECT, TRUE};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowRect, GetWindowThreadProcessId, IsWindowVisible,
    };

    struct Search {
        process_id: u32,
        hwnd: HWND,
    }

    unsafe extern "system" fn callback(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let search = &mut *(lparam as *mut Search);
        let mut owner = 0u32;
        GetWindowThreadProcessId(hwnd, &mut owner);
        if owner == search.process_id && IsWindowVisible(hwnd) != 0 {
            search.hwnd = hwnd;
            return 0;
        }
        TRUE
    }

    let mut search = Search {
        process_id,
        hwnd: std::ptr::null_mut::<c_void>(),
    };
    unsafe {
        EnumWindows(Some(callback), &mut search as *mut Search as isize);
    }
    if search.hwnd.is_null() {
        return None;
    }
    let mut rect = RECT::default();
    if unsafe { GetWindowRect(search.hwnd, &mut rect) } == 0 {
        return None;
    }
    Some(WindowRect {
        left: rect.left,
        top: rect.top,
        width: rect.right - rect.left,
        height: rect.bottom - rect.top,
    })
}

fn wait_for_window(process_id: u32, timeout: Duration) -> bool {
    #[cfg(windows)]
    {
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            if mpv_window_rect(process_id).is_some() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        false
    }
    #[cfg(not(windows))]
    {
        let _ = (process_id, timeout);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    struct FakeProc {
        pid: u32,
        exited: Arc<Mutex<bool>>,
    }

    impl Reapable for FakeProc {
        fn pid(&self) -> u32 {
            self.pid
        }

        fn is_exited(&mut self) -> bool {
            *self.exited.lock().unwrap()
        }
    }

    #[test]
    fn ipc_command_escapes_url_and_args() {
        let cmd = build_ipc_command(
            &[
                "loadfile",
                "https://example.com/a.m3u8?k=1&b=\"2\"",
                "replace",
            ],
            7,
        );
        assert!(cmd.ends_with('\n'));
        let parsed: serde_json::Value = serde_json::from_str(cmd.trim_end()).unwrap();
        assert_eq!(parsed["request_id"], 7);
        assert_eq!(
            parsed["command"],
            serde_json::json!([
                "loadfile",
                "https://example.com/a.m3u8?k=1&b=\"2\"",
                "replace"
            ])
        );
    }

    #[test]
    fn parse_ipc_reply_handles_events_success_and_error() {
        assert_eq!(parse_ipc_reply(r#"{"event":"file-loaded"}"#, 1), None);
        assert_eq!(
            parse_ipc_reply(r#"{"error":"success","request_id":2}"#, 1),
            None
        );
        assert_eq!(
            parse_ipc_reply(r#"{"error":"success","request_id":1}"#, 1),
            Some(Ok(()))
        );
        let err = parse_ipc_reply(r#"{"error":"invalid parameter","request_id":1}"#, 1)
            .unwrap()
            .unwrap_err();
        assert!(err.contains("invalid parameter"), "got: {err}");
        assert!(parse_ipc_reply("not json", 1).is_none());
    }

    #[test]
    fn stuck_tracker_blocks_spawn_until_reaped_and_caps_entries() {
        let mut tracker = StuckProcessTracker::new();
        assert!(tracker.check_can_spawn().is_ok());

        let exited_flag = Arc::new(Mutex::new(false));
        tracker.record(FakeProc {
            pid: 2001,
            exited: Arc::clone(&exited_flag),
        });
        let err = tracker.check_can_spawn().unwrap_err().to_string();
        assert!(err.contains("2001"), "got: {err}");

        *exited_flag.lock().unwrap() = true;
        assert!(tracker.check_can_spawn().is_ok());
        assert!(tracker.active_pids().is_empty());

        let live = Arc::new(Mutex::new(false));
        for pid in 1..=(MAX_STUCK_MPV_TRACKED as u32 + 2) {
            tracker.record(FakeProc {
                pid,
                exited: Arc::clone(&live),
            });
        }
        let pids = tracker.active_pids();
        assert_eq!(pids.len(), MAX_STUCK_MPV_TRACKED);
        assert_eq!(pids[0], 3);
    }
}
