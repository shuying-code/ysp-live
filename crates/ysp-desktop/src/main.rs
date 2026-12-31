#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod application;

use application::webview_bridge;
use ysp_desktop_mpv::logging;
use ysp_desktop_ui::dialog;

fn main() {
    if let Err(error) = webview_bridge::run() {
        logging::init();
        let message = format!("{error:#}");
        logging::error(&message);
        if webview_bridge::gui_started() {
            dialog::show_error(
                "YSP Live 启动失败",
                &message,
                logging::log_path().map(|path| path.as_path()),
            );
        }
        std::process::exit(1);
    }
}
