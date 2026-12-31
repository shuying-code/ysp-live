#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod application;
mod domain;
mod infrastructure;
mod interfaces;

use application::webview_bridge;
use infrastructure::logging;
use interfaces::dialog;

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
