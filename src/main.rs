#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release

pub mod app;
pub mod osc;
pub mod strings;

use crate::app::{FrontStatusApp, Settings};
use app_dirs2::{AppDataType, AppInfo, get_app_dir};
use eframe::egui;
use std::fs;

const APP_INFO: AppInfo = AppInfo {
    author: "Shimmer",
    name: "VrcPluralDisplay",
};

fn main() -> eframe::Result {
    env_logger::init();

    let settings_path = get_app_dir(AppDataType::UserData, &APP_INFO, "settings.json")
        .expect("Error locating app data directory");
    let statuses_path = get_app_dir(AppDataType::UserData, &APP_INFO, "statuses.txt")
        .expect("Error locating app data directory");
    if let Some(dir) = statuses_path.parent() {
        fs::create_dir_all(dir).expect("Error creating app data directory");
    }

    let settings = Settings::new_from_file(&settings_path).unwrap_or_default();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_resizable(true)
            .with_inner_size([
                settings.window_width.clamp(100.0, 10000.0),
                settings.window_height.clamp(100.0, 10000.0),
            ]),
        ..Default::default()
    };
    eframe::run_native(
        "VRC Front Status",
        options,
        Box::new(|_| Ok(Box::new(FrontStatusApp::new(settings_path, statuses_path)))),
    )
}
