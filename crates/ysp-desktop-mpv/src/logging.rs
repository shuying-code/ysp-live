use std::fs::{File, OpenOptions}; // 引入模块 std::fs::
use std::io::Write; // 引入模块 std::io::Write
use std::path::PathBuf; // 引入模块 std::path::PathBuf
use std::sync::{Mutex, OnceLock}; // 引入模块 std::sync::
use std::time::{SystemTime, UNIX_EPOCH}; // 引入模块 std::time::

static LOG_FILE: OnceLock<Mutex<File>> = OnceLock::new(); // 定义静态变量 LOG_FILE
static LOG_PATH: OnceLock<PathBuf> = OnceLock::new(); // 定义静态变量 LOG_PATH

pub fn init() { // 定义公开函数 init
    let base = std::env::var_os("LOCALAPPDATA") // 绑定变量 base
        .map(PathBuf::from) // 映射转换值
        .or_else(|| std::env::var_os("HOME").map(PathBuf::from)) // 调用方法 or_else
        .unwrap_or_else(std::env::temp_dir) // 调用方法 unwrap_or_else
        .join("ysp-live"); // 调用方法 join

    if std::fs::create_dir_all(&base).is_err() { // 条件判断
        return; // 返回结果
    } // 结束代码块

    let path = base.join("ysp-live.log"); // 绑定变量 path
    let Ok(file) = OpenOptions::new().create(true).append(true).open(&path) else { // 绑定变量 Ok
        return; // 返回结果
    }; // 结束代码块

    let _ = LOG_PATH.set(path); // 绑定变量 _
    let _ = LOG_FILE.set(Mutex::new(file)); // 绑定变量 _
} // 结束代码块

pub fn log_path() -> Option<&'static PathBuf> { // 定义公开函数 log_path
    LOG_PATH.get() // 执行语句
} // 结束代码块

pub fn info(message: &str) { // 定义公开函数 info
    let elapsed = SystemTime::now() // 绑定变量 elapsed
        .duration_since(UNIX_EPOCH) // 调用方法 duration_since
        .unwrap_or_default() // 调用方法 unwrap_or_default
        .as_secs(); // 调用方法 as_secs
    let line = format!("[{elapsed}] {message}"); // 绑定变量 line
    #[cfg(debug_assertions)] // 条件编译属性
    eprintln!("{line}"); // 输出控制台信息

    if let Some(file) = LOG_FILE.get() { // 模式匹配条件分支
        if let Ok(mut file) = file.lock() { // 模式匹配条件分支
            let _ = writeln!(file, "{line}"); // 绑定变量 _
            let _ = file.flush(); // 绑定变量 _
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

pub fn error(message: &str) { // 定义公开函数 error
    info(&format!("ERROR {message}")); // 调用 info
} // 结束代码块

pub fn warn(message: &str) { // 定义公开函数 warn
    info(&format!("WARN {message}")); // 调用 info
} // 结束代码块
