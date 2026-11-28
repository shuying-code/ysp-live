#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod click;
mod controls;
mod dialog;
mod drawer;
mod guide;
mod logging;
mod mpv;
mod transition;
mod webview_bridge;

fn main() {
    if let Err(error) = webview_bridge::run() {
        logging::init();
        let message = format!("{error:#}");
        logging::error(&message);
        if webview_bridge::gui_started() {
            dialog::show_error("YSP Live 启动失败", &message);
        }
        std::process::exit(1);
    }
}
