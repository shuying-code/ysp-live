#[cfg(windows)]
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

#[cfg(windows)]
static PENDING_CLICK: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
static CLICK_X: AtomicI32 = AtomicI32::new(0);
#[cfg(windows)]
static CLICK_Y: AtomicI32 = AtomicI32::new(0);

#[cfg(windows)]
unsafe extern "system" fn mouse_hook(code: i32, wparam: usize, lparam: isize) -> isize {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, MSLLHOOKSTRUCT, WM_LBUTTONDOWN,
    };

    if code >= 0 && wparam == WM_LBUTTONDOWN as usize && lparam != 0 {
        let info = &*(lparam as *const MSLLHOOKSTRUCT);
        CLICK_X.store(info.pt.x, Ordering::Relaxed);
        CLICK_Y.store(info.pt.y, Ordering::Relaxed);
        PENDING_CLICK.store(true, Ordering::Release);
    }
    CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam)
}

pub struct ClickWatcher {
    left_down: bool,
    last_cursor: Option<(i32, i32)>,
    #[cfg(windows)]
    hook: Option<windows_sys::Win32::UI::WindowsAndMessaging::HHOOK>,
}

impl Default for ClickWatcher {
    fn default() -> Self {
        #[cfg(windows)]
        {
            use windows_sys::Win32::UI::WindowsAndMessaging::{SetWindowsHookExW, WH_MOUSE_LL};
            let hook = unsafe {
                SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook), std::ptr::null_mut(), 0)
            };
            let hook = if hook.is_null() { None } else { Some(hook) };
            Self {
                left_down: false,
                last_cursor: None,
                hook,
            }
        }
        #[cfg(not(windows))]
        {
            Self {
                left_down: false,
                last_cursor: None,
            }
        }
    }
}

impl ClickWatcher {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn hook_installed(&self) -> bool {
        #[cfg(windows)]
        {
            self.hook.is_some()
        }
        #[cfg(not(windows))]
        {
            true
        }
    }

    /// Returns true when the cursor moved far enough since the previous poll.
    pub fn moved(&mut self) -> bool {
        #[cfg(windows)]
        {
            use windows_sys::Win32::Foundation::POINT;
            use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;

            let mut point = POINT::default();
            if unsafe { GetCursorPos(&mut point) } == 0 {
                return false;
            }
            let current = (point.x, point.y);
            let moved = self
                .last_cursor
                .is_some_and(|(x, y)| (point.x - x).abs() >= 3 || (point.y - y).abs() >= 3);
            self.last_cursor = Some(current);
            moved
        }
        #[cfg(not(windows))]
        {
            false
        }
    }

    /// Returns true on a fresh left-button press whose cursor is over a window
    /// owned by `process_id`.
    pub fn poll(&mut self, process_id: Option<u32>) -> bool {
        match process_id {
            Some(process_id) => self.poll_any(&[process_id]),
            None => false,
        }
    }

    /// Returns true on a fresh left-button press whose cursor is over a window
    /// owned by any of `process_ids`. WebView2 content lives in a child window
    /// owned by msedgewebview2, so ownership is resolved through the root
    /// ancestor window.
    pub fn poll_any(&mut self, process_ids: &[u32]) -> bool {
        #[cfg(windows)]
        {
            use windows_sys::Win32::Foundation::POINT;
            use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
            use windows_sys::Win32::UI::WindowsAndMessaging::{GetCursorPos, WindowFromPoint};

            let hooked_click = PENDING_CLICK.swap(false, Ordering::AcqRel);
            let mut point = POINT {
                x: CLICK_X.load(Ordering::Relaxed),
                y: CLICK_Y.load(Ordering::Relaxed),
            };
            if !hooked_click {
                if self.hook.is_some() {
                    return false;
                }
                let down = unsafe { GetAsyncKeyState(VK_LBUTTON as i32) } < 0;
                let pressed = down && !self.left_down;
                self.left_down = down;
                if !pressed {
                    return false;
                }
                if unsafe { GetCursorPos(&mut point) } == 0 {
                    return false;
                }
            }

            if process_ids.is_empty() {
                return false;
            }
            unsafe {
                let window = WindowFromPoint(point);
                if window.is_null() {
                    return false;
                }
                process_ids.contains(&root_window_owner(window))
            }
        }
        #[cfg(not(windows))]
        {
            let _ = process_ids;
            false
        }
    }
}

#[cfg(windows)]
fn root_window_owner(window: windows_sys::Win32::Foundation::HWND) -> u32 {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetAncestor, GetWindowThreadProcessId, GA_ROOT,
    };

    let root = unsafe { GetAncestor(window, GA_ROOT) };
    if root.is_null() {
        return 0;
    }
    let mut owner = 0u32;
    unsafe {
        GetWindowThreadProcessId(root, &mut owner);
    }
    owner
}

#[cfg(windows)]
pub fn cursor_over_process(process_id: Option<u32>) -> bool {
    match process_id {
        Some(process_id) => cursor_over_any_process(&[process_id]),
        None => false,
    }
}

#[cfg(windows)]
pub fn cursor_over_any_process(process_ids: &[u32]) -> bool {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetCursorPos, WindowFromPoint};

    if process_ids.is_empty() {
        return false;
    }
    let mut point = POINT::default();
    if unsafe { GetCursorPos(&mut point) } == 0 {
        return false;
    }
    let window = unsafe { WindowFromPoint(point) };
    if window.is_null() {
        return false;
    }
    process_ids.contains(&root_window_owner(window))
}

#[cfg(not(windows))]
pub fn cursor_over_process(_process_id: Option<u32>) -> bool {
    false
}

#[cfg(not(windows))]
pub fn cursor_over_any_process(_process_ids: &[u32]) -> bool {
    false
}

#[cfg(windows)]
pub fn cursor_inside_window(hwnd: isize) -> bool {
    use windows_sys::Win32::Foundation::{POINT, RECT};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetCursorPos, GetWindowRect, IsWindowVisible,
    };

    if hwnd == 0 {
        return false;
    }
    let window = hwnd as *mut core::ffi::c_void;
    if unsafe { IsWindowVisible(window) } == 0 {
        return false;
    }
    let mut point = POINT::default();
    let mut rect = RECT::default();
    if unsafe { GetCursorPos(&mut point) } == 0 || unsafe { GetWindowRect(window, &mut rect) } == 0
    {
        return false;
    }
    point.x >= rect.left && point.x < rect.right && point.y >= rect.top && point.y < rect.bottom
}

#[cfg(not(windows))]
pub fn cursor_inside_window(_hwnd: isize) -> bool {
    false
}

#[cfg(windows)]
pub fn foreground_belongs_to(processes: &[u32]) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowThreadProcessId,
    };

    let window = unsafe { GetForegroundWindow() };
    if window.is_null() {
        return false;
    }
    let mut owner = 0u32;
    unsafe {
        GetWindowThreadProcessId(window, &mut owner);
    }
    processes.contains(&owner)
}

#[cfg(not(windows))]
pub fn foreground_belongs_to(_processes: &[u32]) -> bool {
    false
}

#[cfg(windows)]
impl Drop for ClickWatcher {
    fn drop(&mut self) {
        if let Some(hook) = self.hook.take() {
            unsafe {
                windows_sys::Win32::UI::WindowsAndMessaging::UnhookWindowsHookEx(hook);
            }
        }
    }
}
