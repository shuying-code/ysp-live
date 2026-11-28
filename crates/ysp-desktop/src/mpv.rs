use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use ysp_core::PlayUrl;

use crate::logging;

#[derive(Clone, Copy, Debug)]
pub struct WindowRect {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
}

pub struct MpvController {
    executable: Option<PathBuf>,
    child: Option<Child>,
    ipc_path: Option<String>,
    sequence: u64,
    fullscreen: bool,
}

impl MpvController {
    pub fn new() -> Self {
        Self {
            executable: locate_mpv(),
            child: None,
            ipc_path: None,
            sequence: 0,
            fullscreen: true,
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
                false
            }
            Err(error) => {
                logging::error(&format!("等待 mpv 状态失败: {error}"));
                false
            }
        }
    }

    pub fn play(&mut self, stream: &PlayUrl) -> Result<()> {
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
        let process_id = child.id();

        if !wait_for_window(process_id, Duration::from_secs(3)) {
            let _ = child.kill();
            let _ = child.wait();
            bail!("新播放器窗口未就绪，已保留原频道继续播放");
        }
        std::thread::sleep(Duration::from_millis(100));
        if let Ok(Some(status)) = child.try_wait() {
            bail!("新播放器提前退出（{status}），已保留原频道继续播放");
        }

        let previous = self.child.replace(child);
        self.ipc_path = Some(ipc_path);
        self.fullscreen = true;
        if let Some(mut previous) = previous {
            let _ = previous.kill();
            let _ = previous.wait();
        }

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
        let command = format!(
            r#"{{"command":["set_property","fullscreen",{}]}}"#,
            if fullscreen { "true" } else { "false" }
        );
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
        let mut last_error = None;
        for attempt in 0..6 {
            match std::fs::OpenOptions::new().write(true).open(path) {
                Ok(mut pipe) => {
                    use std::io::Write;
                    pipe.write_all(command.as_bytes())
                        .context("写入 mpv IPC 命令失败")?;
                    pipe.write_all(b"\n").context("写入 mpv IPC 换行失败")?;
                    pipe.flush().context("刷新 mpv IPC 命令失败")?;
                    return Ok(());
                }
                Err(error) => {
                    last_error = Some(error);
                    if attempt < 5 {
                        std::thread::sleep(std::time::Duration::from_millis(30));
                    }
                }
            }
        }
        Err(last_error
            .map(|error| anyhow::anyhow!("连接 mpv IPC 失败: {error}"))
            .unwrap_or_else(|| anyhow::anyhow!("连接 mpv IPC 失败")))
    }

    pub fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        self.ipc_path = None;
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
        candidates.push(PathBuf::from(
            r"F:\codex工作区\wallpaper-rs\bundled-mpv\mpv.exe",
        ));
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
