pub fn show_error(title: &str, message: &str, log_path: Option<&std::path::Path>) {
    let mut detail = message.to_string();
    if let Some(path) = log_path {
        detail.push_str("\n\n详细日志：\n");
        detail.push_str(&path.display().to_string());
    }

    #[cfg(windows)]
    {
        use std::iter::once;
        use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};

        let title: Vec<u16> = title.encode_utf16().chain(once(0)).collect();
        let detail: Vec<u16> = detail.encode_utf16().chain(once(0)).collect();
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                detail.as_ptr(),
                title.as_ptr(),
                MB_OK | MB_ICONERROR,
            );
        }
    }

    #[cfg(not(windows))]
    {
        eprintln!("{title}: {detail}");
    }
}
