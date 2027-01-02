pub fn show_error(title: &str, message: &str, log_path: Option<&std::path::Path>) { // 定义公开函数 show_error
    let mut detail = message.to_string(); // 声明可变变量 detail
    if let Some(path) = log_path { // 模式匹配条件分支
        detail.push_str("\n\n详细日志：\n"); // 执行语句
        detail.push_str(&path.display().to_string()); // 执行语句
    } // 结束代码块

    #[cfg(windows)] // 条件编译属性
    { // 开始代码块
        use std::iter::once; // 引入模块 std::iter::once
        use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK}; // 引入模块 windows_sys::Win32::UI::WindowsAndMes...

        let title: Vec<u16> = title.encode_utf16().chain(once(0)).collect(); // 绑定变量 title
        let detail: Vec<u16> = detail.encode_utf16().chain(once(0)).collect(); // 绑定变量 detail
        unsafe { // 不安全代码块
            MessageBoxW( // 调用 MessageBoxW
                std::ptr::null_mut(), // 字段/参数 std
                detail.as_ptr(), // 执行语句
                title.as_ptr(), // 执行语句
                MB_OK | MB_ICONERROR, // 执行语句
            ); // 执行语句
        } // 结束代码块
    } // 结束代码块

    #[cfg(target_os = "macos")]
    {
        eprintln!("{title}: {detail}");
        let _ = std::process::Command::new("osascript")
            .arg("-e")
            .arg(
                "on run argv\n\
                 display alert (item 1 of argv) message (item 2 of argv) as critical\n\
                 end run",
            )
            .arg("--")
            .arg(title)
            .arg(&detail)
            .status();
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        eprintln!("{title}: {detail}");
        let has_display = std::env::var_os("DISPLAY").is_some_and(|v| !v.is_empty())
            || std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty());
        if has_display {
            let _ = std::process::Command::new("zenity")
                .args(["--error", "--title", title, "--text", &detail])
                .status();
        }
    }

    #[cfg(not(any(windows, unix)))]
    {
        eprintln!("{title}: {detail}");
    }
} // 结束代码块
