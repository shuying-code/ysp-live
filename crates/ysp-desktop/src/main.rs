#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // 包级条件属性设置

mod application; // 声明子模块 application

use application::webview_bridge; // 引入模块 application::webview_bridge
use ysp_desktop_mpv::logging; // 引入模块 ysp_desktop_mpv::logging
use ysp_desktop_ui::dialog; // 引入模块 ysp_desktop_ui::dialog

fn main() { // 定义函数 main
    if let Err(error) = webview_bridge::run() { // 模式匹配条件分支
        logging::init(); // 字段/参数 logging
        let message = format!("{error:#}"); // 绑定变量 message
        logging::error(&message); // 字段/参数 logging
        if webview_bridge::gui_started() { // 条件判断
            dialog::show_error( // 字段/参数 dialog
                "YSP Live 启动失败", // 执行语句
                &message, // 执行语句
                logging::log_path().map(|path| path.as_path()), // 字段/参数 logging
            ); // 执行语句
        } // 结束代码块
        std::process::exit(1); // 字段/参数 std
    } // 结束代码块
} // 结束代码块
