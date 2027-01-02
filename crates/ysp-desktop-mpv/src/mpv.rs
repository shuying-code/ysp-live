use anyhow::{bail, Context, Result}; // 引入模块 anyhow::
use std::path::{Path, PathBuf}; // 引入模块 std::path::
use std::process::{Child, Command, Stdio}; // 引入模块 std::process::
use std::time::{Duration, Instant}; // 引入模块 std::time::
use ysp_core::PlayUrl; // 引入模块 ysp_core::PlayUrl

use crate::logging; // 引入模块 crate::logging

const MAX_STUCK_MPV_TRACKED: usize = 8; // 定义常量 MAX_STUCK_MPV_TRACKED

#[derive(Clone, Copy, Debug)] // 派生常用特征实现
pub struct WindowRect { // 定义结构体 WindowRect
    pub left: i32, // 字段/参数 left
    pub top: i32, // 字段/参数 top
    pub width: i32, // 字段/参数 width
    pub height: i32, // 字段/参数 height
} // 结束代码块

trait Reapable { // 定义特征 Reapable
    fn pid(&self) -> u32; // 定义函数 pid
    fn is_exited(&mut self) -> bool; // 定义函数 is_exited
} // 结束代码块

impl Reapable for Child { // 实现方法或特征
    fn pid(&self) -> u32 { // 定义函数 pid
        self.id() // 调用 id
    } // 结束代码块

    fn is_exited(&mut self) -> bool { // 定义函数 is_exited
        !matches!(self.try_wait(), Ok(None)) // 执行语句
    } // 结束代码块
} // 结束代码块

/// 跟踪未能正常退出的 `mpv` 子进程（例如卡死在显卡驱动/内核态），
/// 防止切台时不断派生僵尸进程堆积内存与句柄。
struct StuckProcessTracker<T> { // 定义结构体 StuckProcessTracker
    entries: Vec<T>, // 字段/参数 entries
} // 结束代码块

impl<T: Reapable> StuckProcessTracker<T> { // 实现方法或特征
    const fn new() -> Self { // 定义常量 fn
        Self { // 构造或分支 Self
            entries: Vec::new(), // 字段/参数 entries
        } // 结束代码块
    } // 结束代码块

    fn reap(&mut self) { // 定义函数 reap
        self.entries.retain_mut(|item| !item.is_exited()); // 执行语句
    } // 结束代码块

    fn record(&mut self, child: T) { // 定义函数 record
        self.reap(); // 调用 reap
        if self.entries.len() >= MAX_STUCK_MPV_TRACKED { // 条件判断
            self.entries.remove(0); // 执行语句
        } // 结束代码块
        self.entries.push(child); // 执行语句
    } // 结束代码块

    fn active_pids(&mut self) -> Vec<u32> { // 定义函数 active_pids
        self.reap(); // 调用 reap
        self.entries.iter().map(Reapable::pid).collect() // 执行语句
    } // 结束代码块

    fn check_can_spawn(&mut self) -> Result<()> { // 定义函数 check_can_spawn
        let pids = self.active_pids(); // 绑定变量 pids
        if pids.is_empty() { // 条件判断
            return Ok(()); // 返回结果
        } // 结束代码块
        let pid_list = pids // 绑定变量 pid_list
            .iter() // 调用方法 iter
            .map(u32::to_string) // 映射转换值
            .collect::<Vec<_>>() // 收集为集合
            .join(", "); // 调用方法 join
        bail!( // 立即返回错误
            "检测到上一任 mpv.exe（PID: {pid_list}）未能正常退出（可能卡在显卡驱动或内核态）；\
             已暂停新建播放器以防僵尸进程堆积，建议重启系统" // 执行语句
        ); // 执行语句
    } // 结束代码块
} // 结束代码块

fn build_ipc_command(args: &[&str], request_id: u64) -> String { // 定义函数 build_ipc_command
    let mut line = serde_json::json!({ // 声明可变变量 line
        "command": args, // 执行语句
        "request_id": request_id, // 执行语句
    }) // 结束代码块
    .to_string(); // 类型/字符串转换
    line.push('\n'); // 执行语句
    line // 执行语句
} // 结束代码块

fn parse_ipc_reply(line: &str, expected_id: u64) -> Option<std::result::Result<(), String>> { // 定义函数 parse_ipc_reply
    let value: serde_json::Value = serde_json::from_str(line).ok()?; // 绑定变量 value
    let id = value.get("request_id")?.as_u64()?; // 绑定变量 id
    if id != expected_id { // 条件判断
        return None; // 返回结果
    } // 结束代码块
    match value.get("error").and_then(|v| v.as_str()) { // 模式匹配分支
        Some("success") => Some(Ok(())), // 构造有值选项
        Some(err) => Some(Err(format!("mpv IPC 返回错误: {err}"))), // 构造有值选项
        None => Some(Err("mpv IPC 返回缺少 error 字段".to_string())), // 匹配分支处理
    } // 结束代码块
} // 结束代码块

#[cfg(any(unix, test))]
fn parse_mouse_pos_reply(line: &str, expected_id: u64) -> Option<(i64, i64, bool)> {
    let value: serde_json::Value = serde_json::from_str(line).ok()?;
    let id = value.get("request_id")?.as_u64()?;
    if id != expected_id {
        return None;
    }
    if value.get("error").and_then(|v| v.as_str()) != Some("success") {
        return None;
    }
    let data = value.get("data")?;
    let x = data.get("x")?.as_i64()?;
    let y = data.get("y")?.as_i64()?;
    let hover = data.get("hover").and_then(|v| v.as_bool()).unwrap_or(false);
    Some((x, y, hover))
}

fn wait_child_bounded(child: &mut Child, timeout: Duration) -> bool { // 定义函数 wait_child_bounded
    let deadline = Instant::now() + timeout; // 绑定变量 deadline
    while Instant::now() < deadline { // 条件循环
        match child.try_wait() { // 模式匹配分支
            Ok(Some(_)) | Err(_) => return true, // 返回成功结果
            Ok(None) => std::thread::sleep(Duration::from_millis(25)), // 返回成功结果
        } // 结束代码块
    } // 结束代码块
    !matches!(child.try_wait(), Ok(None)) // 执行语句
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn assign_to_kill_on_close_job(child: &Child) { // 定义函数 assign_to_kill_on_close_job
    use std::ffi::c_void; // 引入模块 std::ffi::c_void
    use std::os::windows::io::AsRawHandle; // 引入模块 std::os::windows::io::AsRawHandle
    use std::sync::OnceLock; // 引入模块 std::sync::OnceLock
    use windows_sys::Win32::System::JobObjects::{ // 引入模块 windows_sys::Win32::System::JobObjects::
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation, // 构造或分支 AssignProcessToJobObject
        SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION, // 构造或分支 SetInformationJobObject
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, // 构造或分支 JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
    }; // 结束代码块

    static JOB: OnceLock<Option<isize>> = OnceLock::new(); // 定义静态变量 JOB
    let job_handle = JOB.get_or_init(|| unsafe { // 绑定变量 job_handle
        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null()); // 绑定变量 job
        if job.is_null() { // 条件判断
            return None; // 返回结果
        } // 结束代码块
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed(); // 声明可变变量 info
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE; // 赋值 info.BasicLimitInform...
        let ok = SetInformationJobObject( // 绑定变量 ok
            job, // 传入或列举 job
            JobObjectExtendedLimitInformation, // 构造或分支 JobObjectExtendedLimitInformation
            &info as *const _ as *const c_void, // 执行语句
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32, // 字段/参数 std
        ); // 执行语句
        if ok == 0 { // 条件判断
            return None; // 返回结果
        } // 结束代码块
        Some(job as isize) // 构造有值选项
    }); // 结束代码块
    if let Some(job) = *job_handle { // 模式匹配条件分支
        unsafe { // 不安全代码块
            let _ = AssignProcessToJobObject(job as _, child.as_raw_handle() as _); // 绑定变量 _
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[cfg(not(windows))] // 条件编译属性
fn assign_to_kill_on_close_job(_child: &Child) {} // 定义函数 assign_to_kill_on_close_job

fn send_ipc_payload( // 定义函数 send_ipc_payload
    pipe: &str, // 字段/参数 pipe
    payload: String, // 字段/参数 payload
    wait_reply: bool, // 字段/参数 wait_reply
    request_id: u64, // 字段/参数 request_id
    timeout: Duration, // 字段/参数 timeout
) -> Result<()> { // 执行语句
    let pipe = pipe.to_string(); // 绑定变量 pipe
    let (tx, rx) = std::sync::mpsc::channel(); // 解构绑定变量
    let deadline = Instant::now() + timeout; // 绑定变量 deadline

    std::thread::spawn(move || { // 字段/参数 std
        let result = send_ipc_inner(&pipe, &payload, wait_reply, request_id, deadline); // 绑定变量 result
        let _ = tx.send(result); // 绑定变量 _
    }); // 结束代码块

    let remaining = deadline.saturating_duration_since(Instant::now()); // 绑定变量 remaining
    match rx.recv_timeout(remaining) { // 模式匹配分支
        Ok(res) => res, // 返回成功结果
        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => bail!("mpv IPC 操作超时"), // 返回错误结果
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => { // 返回错误结果
            bail!("mpv IPC 通信线程意外退出") // 立即返回错误
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn send_ipc_inner( // 定义函数 send_ipc_inner
    pipe: &str, // 字段/参数 pipe
    payload: &str, // 字段/参数 payload
    wait_reply: bool, // 字段/参数 wait_reply
    request_id: u64, // 字段/参数 request_id
    deadline: Instant, // 字段/参数 deadline
) -> Result<()> { // 执行语句
    use std::io::{ErrorKind, Read, Write}; // 引入模块 std::io::
    use std::os::windows::io::AsRawHandle; // 引入模块 std::os::windows::io::AsRawHandle
    use windows_sys::Win32::System::Pipes::PeekNamedPipe; // 引入模块 windows_sys::Win32::System::Pipes::Pe...

    const ERROR_PIPE_BUSY: i32 = 231; // 定义常量 ERROR_PIPE_BUSY

    let mut file = loop { // 声明可变变量 file
        match std::fs::OpenOptions::new() // 模式匹配分支
            .read(wait_reply) // 调用方法 read
            .write(true) // 调用方法 write
            .open(pipe) // 调用方法 open
        { // 开始代码块
            Ok(f) => break f, // 返回成功结果
            Err(error) // 返回错误结果
                if Instant::now() < deadline // 条件判断
                    && (error.kind() == ErrorKind::NotFound
                        || error.raw_os_error() == Some(ERROR_PIPE_BUSY)) =>
            { // 开始代码块
                std::thread::sleep(Duration::from_millis(25)); // 字段/参数 std
            } // 结束代码块
            Err(error) => return Err(anyhow::anyhow!("连接 mpv IPC 失败: {error}")), // 返回错误结果
        } // 结束代码块
    }; // 结束代码块

    file.write_all(payload.as_bytes()) // 执行语句
        .context("写入 mpv IPC 命令失败")?; // 错误处理与转换
    file.flush().context("刷新 mpv IPC 命令失败")?; // 错误向上传播

    if !wait_reply { // 条件判断
        return Ok(()); // 返回结果
    } // 结束代码块

    let mut pending = Vec::new(); // 声明可变变量 pending
    let mut buf = [0u8; 4096]; // 声明可变变量 buf
    while Instant::now() < deadline { // 条件循环
        let mut available = 0u32; // 声明可变变量 available
        let ok = unsafe { // 绑定变量 ok
            PeekNamedPipe( // 调用 PeekNamedPipe
                file.as_raw_handle() as _, // 执行语句
                std::ptr::null_mut(), // 字段/参数 std
                0, // 执行语句
                std::ptr::null_mut(), // 字段/参数 std
                &mut available, // 执行语句
                std::ptr::null_mut(), // 字段/参数 std
            ) // 结束代码块
        }; // 结束代码块
        if ok == 0 { // 条件判断
            bail!("mpv IPC 管道已断开"); // 立即返回错误
        } // 结束代码块
        if available == 0 { // 条件判断
            std::thread::sleep(Duration::from_millis(15)); // 字段/参数 std
            continue; // 跳过本轮继续循环
        } // 结束代码块
        let want = (available as usize).min(buf.len()); // 绑定变量 want
        let n = file // 绑定变量 n
            .read(&mut buf[..want]) // 调用方法 read
            .context("读取 mpv IPC 回复失败")?; // 错误处理与转换
        if n == 0 { // 条件判断
            bail!("mpv IPC 管道提前结束"); // 立即返回错误
        } // 结束代码块
        pending.extend_from_slice(&buf[..n]); // 执行语句
        while let Some(pos) = pending.iter().position(|&b| b == b'\n') { // 模式匹配循环
            let line_bytes: Vec<u8> = pending.drain(..=pos).collect(); // 绑定变量 line_bytes
            if let Ok(line) = std::str::from_utf8(&line_bytes) { // 模式匹配条件分支
                if let Some(reply) = parse_ipc_reply(line.trim_end(), request_id) { // 模式匹配条件分支
                    return reply.map_err(|e| anyhow::anyhow!(e)); // 返回结果
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
    bail!("等待 mpv IPC 回复超时"); // 立即返回错误
} // 结束代码块

#[cfg(unix)]
fn send_ipc_inner(
    pipe: &str,
    payload: &str,
    wait_reply: bool,
    request_id: u64,
    deadline: Instant,
) -> Result<()> {
    use std::io::{BufRead, BufReader, ErrorKind, Write};
    use std::os::unix::net::UnixStream;

    let mut stream = loop {
        match UnixStream::connect(pipe) {
            Ok(s) => break s,
            Err(error)
                if Instant::now() < deadline
                    && matches!(
                        error.kind(),
                        ErrorKind::NotFound | ErrorKind::ConnectionRefused
                    ) =>
            {
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(error) => return Err(anyhow::anyhow!("连接 mpv IPC 失败: {error}")),
        }
    };

    let remaining = deadline
        .saturating_duration_since(Instant::now())
        .max(Duration::from_millis(10));
    let _ = stream.set_write_timeout(Some(remaining));
    let _ = stream.set_read_timeout(Some(remaining));

    stream
        .write_all(payload.as_bytes())
        .context("写入 mpv IPC 命令失败")?;
    stream.flush().context("刷新 mpv IPC 命令失败")?;

    if !wait_reply {
        return Ok(());
    }

    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    while Instant::now() < deadline {
        let remaining = deadline
            .saturating_duration_since(Instant::now())
            .max(Duration::from_millis(10));
        let _ = reader.get_ref().set_read_timeout(Some(remaining));
        line.clear();
        let n = reader
            .read_line(&mut line)
            .context("读取 mpv IPC 回复失败")?;
        if n == 0 {
            bail!("mpv IPC 管道提前结束");
        }
        if let Some(reply) = parse_ipc_reply(line.trim_end(), request_id) {
            return reply.map_err(|e| anyhow::anyhow!(e));
        }
    }
    bail!("等待 mpv IPC 回复超时");
}

#[cfg(unix)]
fn query_unix_ipc_line(pipe: &str, payload: &str, request_id: u64, timeout: Duration) -> Option<String> {
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixStream;

    let deadline = Instant::now() + timeout;
    let mut stream = UnixStream::connect(pipe).ok()?;
    let _ = stream.set_write_timeout(Some(timeout));
    let _ = stream.set_read_timeout(Some(timeout));
    stream.write_all(payload.as_bytes()).ok()?;
    stream.flush().ok()?;

    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    while Instant::now() < deadline {
        let remaining = deadline
            .saturating_duration_since(Instant::now())
            .max(Duration::from_millis(5));
        let _ = reader.get_ref().set_read_timeout(Some(remaining));
        line.clear();
        let n = reader.read_line(&mut line).ok()?;
        if n == 0 {
            return None;
        }
        let trimmed = line.trim_end();
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(trimmed) {
            if value.get("request_id").and_then(|v| v.as_u64()) == Some(request_id) {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

#[cfg(not(any(windows, unix)))]
fn send_ipc_inner(
    _pipe: &str,
    _payload: &str,
    _wait_reply: bool,
    _request_id: u64,
    _deadline: Instant,
) -> Result<()> {
    bail!("当前平台不支持 mpv IPC");
}

pub struct MpvController { // 定义结构体 MpvController
    executable: Option<PathBuf>, // 字段/参数 executable
    child: Option<Child>, // 字段/参数 child
    ipc_path: Option<String>, // 字段/参数 ipc_path
    last_referer: Option<String>, // 上一次启动 mpv 使用的 Referer
    #[cfg(unix)]
    last_mpv_mouse: Option<(i64, i64)>,
    sequence: u64, // 字段/参数 sequence
    fullscreen: bool, // 字段/参数 fullscreen
    stuck: StuckProcessTracker<Child>, // 字段/参数 stuck
} // 结束代码块

impl Default for MpvController { // 实现默认构造
    fn default() -> Self { // 定义函数 default
        Self::new() // 执行语句
    } // 结束代码块
} // 结束代码块

impl MpvController { // 实现方法或特征
    pub fn new() -> Self { // 定义公开函数 new
        Self { // 构造或分支 Self
            executable: locate_mpv(), // 字段/参数 executable
            child: None, // 字段/参数 child
            ipc_path: None, // 字段/参数 ipc_path
            last_referer: None, // 字段/参数 last_referer
            #[cfg(unix)]
            last_mpv_mouse: None,
            sequence: 0, // 字段/参数 sequence
            fullscreen: true, // 字段/参数 fullscreen
            stuck: StuckProcessTracker::new(), // 字段/参数 stuck
        } // 结束代码块
    } // 结束代码块

    pub fn executable(&self) -> Option<&Path> { // 定义公开函数 executable
        self.executable.as_deref() // 执行语句
    } // 结束代码块

    pub fn process_id(&self) -> Option<u32> { // 定义公开函数 process_id
        self.child.as_ref().map(Child::id) // 执行语句
    } // 结束代码块

    pub fn is_fullscreen(&self) -> bool { // 定义公开函数 is_fullscreen
        self.fullscreen // 执行语句
    } // 结束代码块

    pub fn is_running(&mut self) -> bool { // 定义公开函数 is_running
        let Some(child) = self.child.as_mut() else { // 绑定变量 Some
            return false; // 返回结果
        }; // 结束代码块
        match child.try_wait() { // 模式匹配分支
            Ok(None) => true, // 返回成功结果
            Ok(Some(status)) => { // 返回成功结果
                logging::info(&format!("mpv 已退出: {status}")); // 字段/参数 logging
                self.child = None; // 赋值 self.child
                self.ipc_path = None; // 赋值 self.ipc_path
                false // 布尔常量值
            } // 结束代码块
            Err(error) => { // 返回错误结果
                logging::error(&format!("等待 mpv 状态失败: {error}")); // 字段/参数 logging
                false // 布尔常量值
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    pub fn play(&mut self, stream: &PlayUrl, referer: &str) -> Result<()> { // 定义公开函数 play
        let referer = if referer.trim().is_empty() {
            "https://yangshipin.cn/"
        } else {
            referer.trim()
        };
        // 优先通过 IPC `loadfile` 复用存活的 mpv 进程，但跨源切换 Referer 时需要重启。
        if self.is_running() { // 条件判断
            if self.last_referer.as_deref() == Some(referer) {
                if let Some(pipe) = self.ipc_path.clone() { // 模式匹配条件分支
                    let payload = build_ipc_command(&["loadfile", stream.as_str(), "replace"], 1); // 绑定变量 payload
                    match send_ipc_payload(&pipe, payload, true, 1, Duration::from_secs(2)) { // 模式匹配分支
                        Ok(()) => { // 返回成功结果
                            logging::info(&format!( // 字段/参数 logging
                                "已通过 IPC 复用 mpv 切台，HLS 主机 {}", // 执行语句
                                stream.host() // 执行语句
                            )); // 执行语句
                            return Ok(()); // 返回结果
                        } // 结束代码块
                        Err(error) => { // 返回错误结果
                            logging::warn(&format!("复用 mpv 切台失败，将优雅重启：{error:#}")); // 字段/参数 logging
                        } // 结束代码块
                    } // 结束代码块
                } // 结束代码块
            }
            self.stop(); // 调用 stop
        } // 结束代码块

        self.stuck.check_can_spawn()?; // 错误向上传播

        let executable = self // 绑定变量 executable
            .executable // 调用方法 executable
            .clone() // 克隆数据
            .context(if cfg!(windows) {
                "未找到 mpv，可通过 YSP_MPV 指定 mpv.exe 路径"
            } else {
                "未找到 mpv，请安装 mpv 或通过 YSP_MPV 指定可执行文件路径"
            })?; // 错误处理与转换

        self.sequence = self.sequence.wrapping_add(1); // 赋值 self.sequence
        #[cfg(windows)]
        let ipc_path = format!( // 绑定变量 ipc_path
            r"\\.\pipe\ysp-live-{}-{}", // 执行语句
            std::process::id(), // 字段/参数 std
            self.sequence // 执行语句
        ); // 执行语句
        #[cfg(unix)]
        let ipc_path = {
            let path = std::env::temp_dir()
                .join(format!("ysp-live-{}-{}.sock", std::process::id(), self.sequence));
            let _ = std::fs::remove_file(&path);
            path.to_string_lossy().into_owned()
        };
        #[cfg(not(any(windows, unix)))]
        let ipc_path = String::new();

        let origin = referer.trim_end_matches('/');
        let header_fields = if referer == "https://yangshipin.cn/" {
            format!(
                "--http-header-fields=Referer: {referer}\r\n\
                 User-Agent: Mozilla/5.0 (Windows NT 10.0; Win64; x64) \
                 AppleWebKit/537.36 (KHTML, like Gecko) \
                 Chrome/131.0.0.0 Safari/537.36"
            )
        } else {
            format!(
                "--http-header-fields=Referer: {referer}\r\n\
                 Origin: {origin}\r\n\
                 User-Agent: Mozilla/5.0 (Windows NT 10.0; Win64; x64) \
                 AppleWebKit/537.36 (KHTML, like Gecko) \
                 Chrome/131.0.0.0 Safari/537.36"
            )
        };

        let mut command = Command::new(&executable); // 声明可变变量 command
        command // 执行语句
            .arg("--no-config") // 调用方法 arg
            .arg("--force-window=yes") // 调用方法 arg
            .arg("--fullscreen=yes") // 调用方法 arg
            .arg("--ontop=yes") // 调用方法 arg
            .arg("--no-osc") // 调用方法 arg
            .arg("--osd-level=0") // 调用方法 arg
            .arg("--input-default-bindings=no") // 调用方法 arg
            .arg("--keep-open=no") // 调用方法 arg
            .arg("--idle=no") // 调用方法 arg
            .arg("--hwdec=auto-safe"); // 调用方法 arg
        #[cfg(windows)]
        command.arg("--vo=gpu-next");
        command
            .arg("--cache=yes") // 调用方法 arg
            .arg("--demuxer-max-bytes=128MiB") // 调用方法 arg
            .arg("--network-timeout=15") // 调用方法 arg
            .arg("--volume=100") // 调用方法 arg
            .arg("--title=YSP Live") // 调用方法 arg
            .arg(format!("--input-ipc-server={ipc_path}")) // 调用方法 arg
            .arg(header_fields) // 调用方法 arg
            .arg(stream.as_str()) // 调用方法 arg
            .stdin(Stdio::null()) // 调用方法 stdin
            .stdout(Stdio::null()) // 调用方法 stdout
            .stderr(Stdio::null()); // 调用方法 stderr

        #[cfg(windows)] // 条件编译属性
        { // 开始代码块
            use std::os::windows::process::CommandExt; // 引入模块 std::os::windows::process::CommandExt
            const CREATE_NO_WINDOW: u32 = 0x0800_0000; // 定义常量 CREATE_NO_WINDOW
            command.creation_flags(CREATE_NO_WINDOW); // 执行语句
        } // 结束代码块

        let mut child = command // 声明可变变量 child
            .spawn() // 调用方法 spawn
            .with_context(|| format!("启动 mpv 失败: {}", executable.display()))?; // 错误处理与转换
        assign_to_kill_on_close_job(&child); // 调用 assign_to_kill_on_close_job
        let process_id = child.id(); // 绑定变量 process_id

        #[cfg(windows)]
        let ready = wait_for_window(process_id, Duration::from_secs(3));
        #[cfg(not(windows))]
        let ready = {
            let _ = process_id;
            wait_for_ipc_socket(&mut child, &ipc_path, Duration::from_millis(1500))
        };
        if !ready { // 条件判断
            self.terminate_child(child, Some(&ipc_path)); // 调用 terminate_child
            bail!("新播放器窗口未就绪，已清理启动失败的播放器"); // 立即返回错误
        } // 结束代码块
        std::thread::sleep(Duration::from_millis(100)); // 字段/参数 std
        if let Ok(Some(status)) = child.try_wait() { // 模式匹配条件分支
            #[cfg(unix)]
            let _ = std::fs::remove_file(&ipc_path);
            bail!("新播放器提前退出（{status}）"); // 立即返回错误
        } // 结束代码块

        self.child = Some(child); // 赋值 self.child
        self.ipc_path = Some(ipc_path); // 赋值 self.ipc_path
        self.last_referer = Some(referer.to_string()); // 赋值 self.last_referer
        #[cfg(unix)]
        {
            self.last_mpv_mouse = None;
        }
        self.fullscreen = true; // 赋值 self.fullscreen

        logging::info(&format!( // 字段/参数 logging
            "已启动 mpv: {}，HLS 主机 {}", // 执行语句
            executable.display(), // 执行语句
            stream.host() // 执行语句
        )); // 执行语句
        Ok(()) // 返回成功结果
    } // 结束代码块

    pub fn set_fullscreen(&mut self, fullscreen: bool) -> Result<()> { // 定义公开函数 set_fullscreen
        if self.fullscreen == fullscreen { // 条件判断
            return Ok(()); // 返回结果
        } // 结束代码块
        let mut command = serde_json::json!({ // 声明可变变量 command
            "command": ["set_property", "fullscreen", fullscreen], // 执行语句
            "request_id": 2, // 执行语句
        }) // 结束代码块
        .to_string(); // 类型/字符串转换
        command.push('\n'); // 执行语句
        self.send_ipc(&command)?; // 调用 send_ipc
        self.fullscreen = fullscreen; // 赋值 self.fullscreen
        logging::info(if fullscreen { // 字段/参数 logging
            "播放器切换为全屏" // 执行语句
        } else { // 否则分支
            "播放器切换为窗口" // 执行语句
        }); // 结束代码块
        Ok(()) // 返回成功结果
    } // 结束代码块

    pub fn poll_mouse_activity(&mut self) -> bool {
        #[cfg(unix)]
        {
            let Some(pipe) = self.ipc_path.clone() else {
                return false;
            };
            let payload = build_ipc_command(&["get_property", "mouse-pos"], 3);
            let Some(line) = query_unix_ipc_line(&pipe, &payload, 3, Duration::from_millis(80))
            else {
                return false;
            };
            let Some((x, y, hover)) = parse_mouse_pos_reply(&line, 3) else {
                return false;
            };
            if !hover {
                return false;
            }
            let moved = self
                .last_mpv_mouse
                .is_some_and(|(lx, ly)| (x - lx).abs() >= 3 || (y - ly).abs() >= 3);
            self.last_mpv_mouse = Some((x, y));
            moved
        }
        #[cfg(not(unix))]
        {
            false
        }
    }

    pub fn window_rect(&self) -> Option<WindowRect> { // 定义公开函数 window_rect
        #[cfg(windows)] // 条件编译属性
        { // 开始代码块
            let process_id = self.process_id()?; // 绑定变量 process_id
            mpv_window_rect(process_id) // 调用 mpv_window_rect
        } // 结束代码块
        #[cfg(not(windows))] // 条件编译属性
        { // 开始代码块
            None // 空选项值
        } // 结束代码块
    } // 结束代码块

    fn send_ipc(&self, command: &str) -> Result<()> { // 定义函数 send_ipc
        let Some(path) = self.ipc_path.as_deref() else { // 绑定变量 Some
            bail!("mpv IPC 尚未建立"); // 立即返回错误
        }; // 结束代码块
        send_ipc_payload( // 调用 send_ipc_payload
            path, // 传入或列举 path
            command.to_string(), // 执行语句
            false, // 布尔常量值
            0, // 执行语句
            Duration::from_millis(500), // 执行语句
        ) // 结束代码块
    } // 结束代码块

    fn terminate_child(&mut self, mut child: Child, ipc_path: Option<&str>) { // 定义函数 terminate_child
        let pid = child.id(); // 绑定变量 pid
        if matches!(child.try_wait(), Ok(None)) { // 条件判断
            if let Some(pipe) = ipc_path { // 模式匹配条件分支
                let quit = build_ipc_command(&["quit"], 0); // 绑定变量 quit
                let _ = send_ipc_payload(pipe, quit, false, 0, Duration::from_millis(400)); // 绑定变量 _
                let _ = wait_child_bounded(&mut child, Duration::from_millis(1800)); // 绑定变量 _
            } // 结束代码块
        } // 结束代码块
        if matches!(child.try_wait(), Ok(None)) { // 条件判断
            logging::warn(&format!( // 字段/参数 logging
                "mpv (PID {pid}) 未在限时内响应 quit，尝试强制结束" // 执行语句
            )); // 执行语句
            let _ = child.kill(); // 绑定变量 _
            let _ = wait_child_bounded(&mut child, Duration::from_secs(2)); // 绑定变量 _
        } // 结束代码块
        if matches!(child.try_wait(), Ok(None)) { // 条件判断
            logging::error(&format!( // 字段/参数 logging
                "mpv (PID {pid}) 强制结束后仍未退出（疑似卡在显卡驱动/内核态）" // 执行语句
            )); // 执行语句
            self.stuck.record(child); // 执行语句
        } // 结束代码块
        #[cfg(unix)]
        if let Some(socket) = ipc_path {
            let _ = std::fs::remove_file(socket);
        }
    } // 结束代码块

    pub fn stop(&mut self) { // 定义公开函数 stop
        let child = self.child.take(); // 绑定变量 child
        let ipc_path = self.ipc_path.take(); // 绑定变量 ipc_path
        self.last_referer = None;
        #[cfg(unix)]
        {
            self.last_mpv_mouse = None;
        }
        if let Some(child) = child { // 模式匹配条件分支
            self.terminate_child(child, ipc_path.as_deref()); // 调用 terminate_child
        } else {
            #[cfg(unix)]
            if let Some(socket) = ipc_path.as_deref() {
                let _ = std::fs::remove_file(socket);
            }
        }
    } // 结束代码块
} // 结束代码块

impl Drop for MpvController { // 实现方法或特征
    fn drop(&mut self) { // 定义函数 drop
        self.stop(); // 调用 stop
    } // 结束代码块
} // 结束代码块

pub fn locate_mpv() -> Option<PathBuf> { // 定义公开函数 locate_mpv
    let mut candidates = Vec::new(); // 声明可变变量 candidates

    if let Some(configured) = std::env::var_os("YSP_MPV") { // 模式匹配条件分支
        let configured = PathBuf::from(configured); // 绑定变量 configured
        return configured.is_file().then_some(configured); // 返回结果
    } // 结束代码块

    if let Ok(executable) = std::env::current_exe() { // 模式匹配条件分支
        if let Some(directory) = executable.parent() { // 模式匹配条件分支
            candidates.push(directory.join(if cfg!(windows) { "mpv.exe" } else { "mpv" })); // 执行语句
            candidates.push(directory.join("mpv").join(if cfg!(windows) { // 执行语句
                "mpv.exe" // 执行语句
            } else { // 否则分支
                "mpv" // 执行语句
            })); // 执行语句
        } // 结束代码块
    } // 结束代码块

    if let Some(path) = std::env::var_os("PATH") { // 模式匹配条件分支
        for directory in std::env::split_paths(&path) { // 遍历循环
            candidates.push(directory.join(if cfg!(windows) { "mpv.exe" } else { "mpv" })); // 执行语句
        } // 结束代码块
    } // 结束代码块

    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        candidates.push(PathBuf::from(r"C:\Program Files\mpv\mpv.exe")); // 执行语句
        candidates.push(PathBuf::from(r"C:\Program Files (x86)\mpv\mpv.exe")); // 执行语句
    } // 结束代码块

    #[cfg(all(unix, not(target_os = "macos")))] // 条件编译属性
    { // 开始代码块
        candidates.push(PathBuf::from("/usr/bin/mpv")); // 执行语句
        candidates.push(PathBuf::from("/usr/local/bin/mpv")); // 执行语句
        candidates.push(PathBuf::from("/snap/bin/mpv")); // 执行语句
    } // 结束代码块

    #[cfg(target_os = "macos")] // 条件编译属性
    { // 开始代码块
        candidates.push(PathBuf::from("/opt/homebrew/bin/mpv")); // 执行语句
        candidates.push(PathBuf::from("/usr/local/bin/mpv")); // 执行语句
    } // 结束代码块

    candidates.into_iter().find(|candidate| candidate.is_file()) // 执行语句
} // 结束代码块

pub fn assert_mpv_available(controller: &MpvController) -> Result<()> { // 定义公开函数 assert_mpv_available
    if controller.executable().is_none() { // 条件判断
        if let Some(configured) = std::env::var_os("YSP_MPV") { // 模式匹配条件分支
            let configured = PathBuf::from(configured); // 绑定变量 configured
            bail!( // 立即返回错误
                "YSP_MPV 指定的 mpv 不存在或不是文件：{}", // 执行语句
                configured.display() // 执行语句
            ); // 执行语句
        } // 结束代码块
        bail!("未找到 mpv。请安装 mpv，或设置环境变量 YSP_MPV 指向 mpv 可执行文件。"); // 立即返回错误
    } // 结束代码块
    Ok(()) // 返回成功结果
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn mpv_window_rect(process_id: u32) -> Option<WindowRect> { // 定义函数 mpv_window_rect
    use std::ffi::c_void; // 引入模块 std::ffi::c_void
    use windows_sys::core::BOOL; // 引入模块 windows_sys::core::BOOL
    use windows_sys::Win32::Foundation::{HWND, LPARAM, RECT, TRUE}; // 引入模块 windows_sys::Win32::Foundation::
    use windows_sys::Win32::UI::WindowsAndMessaging::{ // 引入模块 windows_sys::Win32::UI::WindowsAndMes...
        EnumWindows, GetWindowRect, GetWindowThreadProcessId, IsWindowVisible, // 构造或分支 EnumWindows
    }; // 结束代码块

    struct Search { // 定义结构体 Search
        process_id: u32, // 字段/参数 process_id
        hwnd: HWND, // 字段/参数 hwnd
    } // 结束代码块

    unsafe extern "system" fn callback(hwnd: HWND, lparam: LPARAM) -> BOOL { // 定义函数 callback
        let search = &mut *(lparam as *mut Search); // 绑定变量 search
        let mut owner = 0u32; // 声明可变变量 owner
        GetWindowThreadProcessId(hwnd, &mut owner); // 调用 GetWindowThreadProcessId
        if owner == search.process_id && IsWindowVisible(hwnd) != 0 { // 条件判断
            search.hwnd = hwnd; // 赋值 search.hwnd
            return 0; // 返回结果
        } // 结束代码块
        TRUE // 执行语句
    } // 结束代码块

    let mut search = Search { // 声明可变变量 search
        process_id, // 传入或列举 process_id
        hwnd: std::ptr::null_mut::<c_void>(), // 字段/参数 hwnd
    }; // 结束代码块
    unsafe { // 不安全代码块
        EnumWindows(Some(callback), &mut search as *mut Search as isize); // 调用 EnumWindows
    } // 结束代码块
    if search.hwnd.is_null() { // 条件判断
        return None; // 返回结果
    } // 结束代码块
    let mut rect = RECT::default(); // 声明可变变量 rect
    if unsafe { GetWindowRect(search.hwnd, &mut rect) } == 0 { // 条件判断
        return None; // 返回结果
    } // 结束代码块
    Some(WindowRect { // 构造有值选项
        left: rect.left, // 字段/参数 left
        top: rect.top, // 字段/参数 top
        width: rect.right - rect.left, // 字段/参数 width
        height: rect.bottom - rect.top, // 字段/参数 height
    }) // 结束代码块
} // 结束代码块

#[cfg(windows)]
fn wait_for_window(process_id: u32, timeout: Duration) -> bool { // 定义函数 wait_for_window
    let deadline = Instant::now() + timeout; // 绑定变量 deadline
    while Instant::now() < deadline { // 条件循环
        if mpv_window_rect(process_id).is_some() { // 条件判断
            return true; // 返回结果
        } // 结束代码块
        std::thread::sleep(Duration::from_millis(25)); // 字段/参数 std
    } // 结束代码块
    false // 布尔常量值
} // 结束代码块

#[cfg(not(windows))]
fn wait_for_ipc_socket(child: &mut Child, ipc_path: &str, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    let socket = Path::new(ipc_path);
    while Instant::now() < deadline {
        if matches!(child.try_wait(), Ok(Some(_))) {
            return false;
        }
        if socket.exists() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    socket.exists()
}

#[cfg(test)] // 仅测试环境编译
mod tests { // 声明子模块 tests
    use super::*; // 引入模块 super::*
    use std::sync::{Arc, Mutex}; // 引入模块 std::sync::

    struct FakeProc { // 定义结构体 FakeProc
        pid: u32, // 字段/参数 pid
        exited: Arc<Mutex<bool>>, // 字段/参数 exited
    } // 结束代码块

    impl Reapable for FakeProc { // 实现方法或特征
        fn pid(&self) -> u32 { // 定义函数 pid
            self.pid // 执行语句
        } // 结束代码块

        fn is_exited(&mut self) -> bool { // 定义函数 is_exited
            *self.exited.lock().unwrap() // 执行语句
        } // 结束代码块
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn ipc_command_escapes_url_and_args() { // 定义函数 ipc_command_escapes_url_and_args
        let cmd = build_ipc_command( // 绑定变量 cmd
            &[ // 执行语句
                "loadfile", // 执行语句
                "https://example.com/a.m3u8?k=1&b=\"2\"", // 执行语句
                "replace", // 执行语句
            ], // 结束代码块
            7, // 执行语句
        ); // 执行语句
        assert!(cmd.ends_with('\n')); // 断言校验结果
        let parsed: serde_json::Value = serde_json::from_str(cmd.trim_end()).unwrap(); // 绑定变量 parsed
        assert_eq!(parsed["request_id"], 7); // 断言校验结果
        assert_eq!( // 断言校验结果
            parsed["command"], // 执行语句
            serde_json::json!([ // 字段/参数 serde_json
                "loadfile", // 执行语句
                "https://example.com/a.m3u8?k=1&b=\"2\"", // 执行语句
                "replace" // 执行语句
            ]) // 执行语句
        ); // 执行语句
    } // 结束代码块

    #[test] // 单元测试用例标记
    fn parse_ipc_reply_handles_events_success_and_error() { // 定义函数 parse_ipc_reply_handles_events_success_and_error
        assert_eq!(parse_ipc_reply(r#"{"event":"file-loaded"}"#, 1), None); // 断言校验结果
        assert_eq!( // 断言校验结果
            parse_ipc_reply(r#"{"error":"success","request_id":2}"#, 1), // 调用 parse_ipc_reply
            None // 空选项值
        ); // 执行语句
        assert_eq!( // 断言校验结果
            parse_ipc_reply(r#"{"error":"success","request_id":1}"#, 1), // 调用 parse_ipc_reply
            Some(Ok(())) // 构造有值选项
        ); // 执行语句
        let err = parse_ipc_reply(r#"{"error":"invalid parameter","request_id":1}"#, 1) // 绑定变量 err
            .unwrap() // 提取结果值
            .unwrap_err(); // 调用方法 unwrap_err
        assert!(err.contains("invalid parameter"), "got: {err}"); // 断言校验结果
        assert!(parse_ipc_reply("not json", 1).is_none()); // 断言校验结果
    } // 结束代码块

    #[test]
    fn parse_mouse_pos_reply_extracts_coordinates_and_hover() {
        assert_eq!(
            parse_mouse_pos_reply(
                r#"{"data":{"x":320,"y":180,"hover":true},"request_id":3,"error":"success"}"#,
                3
            ),
            Some((320, 180, true))
        );
        assert_eq!(
            parse_mouse_pos_reply(
                r#"{"data":{"x":10,"y":20},"request_id":3,"error":"success"}"#,
                3
            ),
            Some((10, 20, false))
        );
        assert_eq!(
            parse_mouse_pos_reply(
                r#"{"data":{"x":10,"y":20,"hover":true},"request_id":2,"error":"success"}"#,
                3
            ),
            None
        );
        assert_eq!(
            parse_mouse_pos_reply(
                r#"{"data":null,"request_id":3,"error":"property unavailable"}"#,
                3
            ),
            None
        );
        assert_eq!(parse_mouse_pos_reply("invalid", 3), None);
    }

    #[test] // 单元测试用例标记
    fn stuck_tracker_blocks_spawn_until_reaped_and_caps_entries() { // 定义函数 stuck_tracker_blocks_spawn_until_reaped_and_caps_entries
        let mut tracker = StuckProcessTracker::new(); // 声明可变变量 tracker
        assert!(tracker.check_can_spawn().is_ok()); // 断言校验结果

        let exited_flag = Arc::new(Mutex::new(false)); // 绑定变量 exited_flag
        tracker.record(FakeProc { // 执行语句
            pid: 2001, // 字段/参数 pid
            exited: Arc::clone(&exited_flag), // 字段/参数 exited
        }); // 结束代码块
        let err = tracker.check_can_spawn().unwrap_err().to_string(); // 绑定变量 err
        assert!(err.contains("2001"), "got: {err}"); // 断言校验结果

        *exited_flag.lock().unwrap() = true; // 赋值 *exited_flag.lock().u...
        assert!(tracker.check_can_spawn().is_ok()); // 断言校验结果
        assert!(tracker.active_pids().is_empty()); // 断言校验结果

        let live = Arc::new(Mutex::new(false)); // 绑定变量 live
        for pid in 1..=(MAX_STUCK_MPV_TRACKED as u32 + 2) { // 遍历循环
            tracker.record(FakeProc { // 执行语句
                pid, // 传入或列举 pid
                exited: Arc::clone(&live), // 字段/参数 exited
            }); // 结束代码块
        } // 结束代码块
        let pids = tracker.active_pids(); // 绑定变量 pids
        assert_eq!(pids.len(), MAX_STUCK_MPV_TRACKED); // 断言校验结果
        assert_eq!(pids[0], 3); // 断言校验结果
    } // 结束代码块
} // 结束代码块
