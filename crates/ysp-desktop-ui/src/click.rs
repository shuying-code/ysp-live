#[cfg(windows)] // 条件编译属性
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering}; // 引入模块 std::sync::atomic::

#[cfg(windows)] // 条件编译属性
static PENDING_CLICK: AtomicBool = AtomicBool::new(false); // 定义静态变量 PENDING_CLICK
#[cfg(windows)] // 条件编译属性
static CLICK_X: AtomicI32 = AtomicI32::new(0); // 定义静态变量 CLICK_X
#[cfg(windows)] // 条件编译属性
static CLICK_Y: AtomicI32 = AtomicI32::new(0); // 定义静态变量 CLICK_Y

#[cfg(windows)] // 条件编译属性
unsafe extern "system" fn mouse_hook(code: i32, wparam: usize, lparam: isize) -> isize { // 定义函数 mouse_hook
    use windows_sys::Win32::UI::WindowsAndMessaging::{ // 引入模块 windows_sys::Win32::UI::WindowsAndMes...
        CallNextHookEx, MSLLHOOKSTRUCT, WM_LBUTTONDOWN, // 构造或分支 CallNextHookEx
    }; // 结束代码块

    if code >= 0 && wparam == WM_LBUTTONDOWN as usize && lparam != 0 { // 条件判断
        let info = &*(lparam as *const MSLLHOOKSTRUCT); // 绑定变量 info
        CLICK_X.store(info.pt.x, Ordering::Relaxed); // 执行语句
        CLICK_Y.store(info.pt.y, Ordering::Relaxed); // 执行语句
        PENDING_CLICK.store(true, Ordering::Release); // 执行语句
    } // 结束代码块
    CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) // 调用 CallNextHookEx
} // 结束代码块

pub struct ClickWatcher { // 定义结构体 ClickWatcher
    left_down: bool, // 字段/参数 left_down
    last_cursor: Option<(i32, i32)>, // 字段/参数 last_cursor
    #[cfg(windows)] // 条件编译属性
    hook: Option<windows_sys::Win32::UI::WindowsAndMessaging::HHOOK>, // 字段/参数 hook
} // 结束代码块

impl Default for ClickWatcher { // 实现方法或特征
    fn default() -> Self { // 定义函数 default
        #[cfg(windows)] // 条件编译属性
        { // 开始代码块
            use windows_sys::Win32::UI::WindowsAndMessaging::{SetWindowsHookExW, WH_MOUSE_LL}; // 引入模块 windows_sys::Win32::UI::WindowsAndMes...
            let hook = unsafe { // 绑定变量 hook
                SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook), std::ptr::null_mut(), 0) // 调用 SetWindowsHookExW
            }; // 结束代码块
            let hook = if hook.is_null() { None } else { Some(hook) }; // 绑定变量 hook
            Self { // 构造或分支 Self
                left_down: false, // 字段/参数 left_down
                last_cursor: None, // 字段/参数 last_cursor
                hook, // 传入或列举 hook
            } // 结束代码块
        } // 结束代码块
        #[cfg(not(windows))] // 条件编译属性
        { // 开始代码块
            Self { // 构造或分支 Self
                left_down: false, // 字段/参数 left_down
                last_cursor: None, // 字段/参数 last_cursor
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

impl ClickWatcher { // 实现方法或特征
    pub fn new() -> Self { // 定义公开函数 new
        Self::default() // 执行语句
    } // 结束代码块

    pub fn hook_installed(&self) -> bool { // 定义公开函数 hook_installed
        #[cfg(windows)] // 条件编译属性
        { // 开始代码块
            self.hook.is_some() // 执行语句
        } // 结束代码块
        #[cfg(not(windows))] // 条件编译属性
        { // 开始代码块
            true // 布尔常量值
        } // 结束代码块
    } // 结束代码块

    /// Returns true when the cursor moved far enough since the previous poll.（中文说明：返回、光标）
    pub fn moved(&mut self) -> bool { // 定义公开函数 moved
        #[cfg(windows)] // 条件编译属性
        { // 开始代码块
            use windows_sys::Win32::Foundation::POINT; // 引入模块 windows_sys::Win32::Foundation::POINT
            use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos; // 引入模块 windows_sys::Win32::UI::WindowsAndMes...

            let mut point = POINT::default(); // 声明可变变量 point
            if unsafe { GetCursorPos(&mut point) } == 0 { // 条件判断
                return false; // 返回结果
            } // 结束代码块
            let current = (point.x, point.y); // 绑定变量 current
            let moved = self // 绑定变量 moved
                .last_cursor // 调用方法 last_cursor
                .is_some_and(|(x, y)| (point.x - x).abs() >= 3 || (point.y - y).abs() >= 3); // 调用方法 is_some_and
            self.last_cursor = Some(current); // 赋值 self.last_cursor
            moved // 执行语句
        } // 结束代码块
        #[cfg(not(windows))] // 条件编译属性
        { // 开始代码块
            false // 布尔常量值
        } // 结束代码块
    } // 结束代码块

    /// Returns true on a fresh left-button press whose cursor is over a window（中文说明：返回、窗口）
    /// owned by `process_id`.（中文说明）
    pub fn poll(&mut self, process_id: Option<u32>) -> bool { // 定义公开函数 poll
        match process_id { // 模式匹配分支
            Some(process_id) => self.poll_any(&[process_id]), // 构造有值选项
            None => false, // 匹配分支处理
        } // 结束代码块
    } // 结束代码块

    /// Returns true on a fresh left-button press whose cursor is over a window（中文说明：返回、窗口）
    /// owned by any of `process_ids`. WebView2 content lives in a child window（中文说明：窗口）
    /// owned by msedgewebview2, so ownership is resolved through the root（中文说明）
    /// ancestor window.（中文说明：窗口）
    pub fn poll_any(&mut self, process_ids: &[u32]) -> bool { // 定义公开函数 poll_any
        #[cfg(windows)] // 条件编译属性
        { // 开始代码块
            use windows_sys::Win32::Foundation::POINT; // 引入模块 windows_sys::Win32::Foundation::POINT
            use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON}; // 引入模块 windows_sys::Win32::UI::Input::Keyboa...
            use windows_sys::Win32::UI::WindowsAndMessaging::{GetCursorPos, WindowFromPoint}; // 引入模块 windows_sys::Win32::UI::WindowsAndMes...

            let hooked_click = PENDING_CLICK.swap(false, Ordering::AcqRel); // 绑定变量 hooked_click
            let mut point = POINT { // 声明可变变量 point
                x: CLICK_X.load(Ordering::Relaxed), // 字段/参数 x
                y: CLICK_Y.load(Ordering::Relaxed), // 字段/参数 y
            }; // 结束代码块
            if !hooked_click { // 条件判断
                if self.hook.is_some() { // 条件判断
                    return false; // 返回结果
                } // 结束代码块
                let down = unsafe { GetAsyncKeyState(VK_LBUTTON as i32) } < 0; // 绑定变量 down
                let pressed = down && !self.left_down; // 绑定变量 pressed
                self.left_down = down; // 赋值 self.left_down
                if !pressed { // 条件判断
                    return false; // 返回结果
                } // 结束代码块
                if unsafe { GetCursorPos(&mut point) } == 0 { // 条件判断
                    return false; // 返回结果
                } // 结束代码块
            } // 结束代码块

            if process_ids.is_empty() { // 条件判断
                return false; // 返回结果
            } // 结束代码块
            unsafe { // 不安全代码块
                let window = WindowFromPoint(point); // 绑定变量 window
                if window.is_null() { // 条件判断
                    return false; // 返回结果
                } // 结束代码块
                process_ids.contains(&root_window_owner(window)) // 执行语句
            } // 结束代码块
        } // 结束代码块
        #[cfg(not(windows))] // 条件编译属性
        { // 开始代码块
            let _ = process_ids; // 绑定变量 _
            false // 布尔常量值
        } // 结束代码块
    } // 结束代码块
} // 结束代码块

#[cfg(windows)] // 条件编译属性
fn root_window_owner(window: windows_sys::Win32::Foundation::HWND) -> u32 { // 定义函数 root_window_owner
    use windows_sys::Win32::UI::WindowsAndMessaging::{ // 引入模块 windows_sys::Win32::UI::WindowsAndMes...
        GetAncestor, GetWindowThreadProcessId, GA_ROOT, // 构造或分支 GetAncestor
    }; // 结束代码块

    let root = unsafe { GetAncestor(window, GA_ROOT) }; // 绑定变量 root
    if root.is_null() { // 条件判断
        return 0; // 返回结果
    } // 结束代码块
    let mut owner = 0u32; // 声明可变变量 owner
    unsafe { // 不安全代码块
        GetWindowThreadProcessId(root, &mut owner); // 调用 GetWindowThreadProcessId
    } // 结束代码块
    owner // 执行语句
} // 结束代码块

#[cfg(windows)] // 条件编译属性
pub fn cursor_over_process(process_id: Option<u32>) -> bool { // 定义公开函数 cursor_over_process
    match process_id { // 模式匹配分支
        Some(process_id) => cursor_over_any_process(&[process_id]), // 构造有值选项
        None => false, // 匹配分支处理
    } // 结束代码块
} // 结束代码块

#[cfg(windows)] // 条件编译属性
pub fn cursor_over_any_process(process_ids: &[u32]) -> bool { // 定义公开函数 cursor_over_any_process
    use windows_sys::Win32::Foundation::POINT; // 引入模块 windows_sys::Win32::Foundation::POINT
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetCursorPos, WindowFromPoint}; // 引入模块 windows_sys::Win32::UI::WindowsAndMes...

    if process_ids.is_empty() { // 条件判断
        return false; // 返回结果
    } // 结束代码块
    let mut point = POINT::default(); // 声明可变变量 point
    if unsafe { GetCursorPos(&mut point) } == 0 { // 条件判断
        return false; // 返回结果
    } // 结束代码块
    let window = unsafe { WindowFromPoint(point) }; // 绑定变量 window
    if window.is_null() { // 条件判断
        return false; // 返回结果
    } // 结束代码块
    process_ids.contains(&root_window_owner(window)) // 执行语句
} // 结束代码块

#[cfg(not(windows))] // 条件编译属性
pub fn cursor_over_process(_process_id: Option<u32>) -> bool { // 定义公开函数 cursor_over_process
    false // 布尔常量值
} // 结束代码块

#[cfg(not(windows))] // 条件编译属性
pub fn cursor_over_any_process(_process_ids: &[u32]) -> bool { // 定义公开函数 cursor_over_any_process
    false // 布尔常量值
} // 结束代码块

#[cfg(windows)] // 条件编译属性
pub fn cursor_inside_window(hwnd: isize) -> bool { // 定义公开函数 cursor_inside_window
    use windows_sys::Win32::Foundation::{POINT, RECT}; // 引入模块 windows_sys::Win32::Foundation::
    use windows_sys::Win32::UI::WindowsAndMessaging::{ // 引入模块 windows_sys::Win32::UI::WindowsAndMes...
        GetCursorPos, GetWindowRect, IsWindowVisible, // 构造或分支 GetCursorPos
    }; // 结束代码块

    if hwnd == 0 { // 条件判断
        return false; // 返回结果
    } // 结束代码块
    let window = hwnd as *mut core::ffi::c_void; // 绑定变量 window
    if unsafe { IsWindowVisible(window) } == 0 { // 条件判断
        return false; // 返回结果
    } // 结束代码块
    let mut point = POINT::default(); // 声明可变变量 point
    let mut rect = RECT::default(); // 声明可变变量 rect
    if unsafe { GetCursorPos(&mut point) } == 0 || unsafe { GetWindowRect(window, &mut rect) } == 0 // 条件判断
    { // 开始代码块
        return false; // 返回结果
    } // 结束代码块
    point.x >= rect.left && point.x < rect.right && point.y >= rect.top && point.y < rect.bottom // 执行语句
} // 结束代码块

#[cfg(not(windows))] // 条件编译属性
pub fn cursor_inside_window(_hwnd: isize) -> bool { // 定义公开函数 cursor_inside_window
    false // 布尔常量值
} // 结束代码块

#[cfg(windows)] // 条件编译属性
pub fn foreground_belongs_to(processes: &[u32]) -> bool { // 定义公开函数 foreground_belongs_to
    use windows_sys::Win32::UI::WindowsAndMessaging::{ // 引入模块 windows_sys::Win32::UI::WindowsAndMes...
        GetForegroundWindow, GetWindowThreadProcessId, // 构造或分支 GetForegroundWindow
    }; // 结束代码块

    let window = unsafe { GetForegroundWindow() }; // 绑定变量 window
    if window.is_null() { // 条件判断
        return false; // 返回结果
    } // 结束代码块
    let mut owner = 0u32; // 声明可变变量 owner
    unsafe { // 不安全代码块
        GetWindowThreadProcessId(window, &mut owner); // 调用 GetWindowThreadProcessId
    } // 结束代码块
    processes.contains(&owner) // 执行语句
} // 结束代码块

#[cfg(not(windows))] // 条件编译属性
pub fn foreground_belongs_to(_processes: &[u32]) -> bool { // 定义公开函数 foreground_belongs_to
    false // 布尔常量值
} // 结束代码块

#[cfg(windows)] // 条件编译属性
impl Drop for ClickWatcher { // 实现方法或特征
    fn drop(&mut self) { // 定义函数 drop
        if let Some(hook) = self.hook.take() { // 模式匹配条件分支
            unsafe { // 不安全代码块
                windows_sys::Win32::UI::WindowsAndMessaging::UnhookWindowsHookEx(hook); // 字段/参数 windows_sys
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块
} // 结束代码块
