#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release

pub mod app;
pub mod data;
pub mod osc;
pub mod strings;

use crate::app::FrontStatusApp;
use crate::data::Persistence;
use app_dirs2::{AppDataType, AppInfo, get_app_root};
use eframe::egui;
use std::fs;

const APP_INFO: AppInfo = AppInfo {
    author: "Shimmer",
    name: "VrcPluralDisplay",
};

fn main() -> eframe::Result {
    env_logger::init();

    let app_data_dir =
        get_app_root(AppDataType::UserData, &APP_INFO).expect("Error locating app data directory");
    fs::create_dir_all(&app_data_dir).expect("Error creating app data directory");

    let persistence = Persistence::load(&app_data_dir).unwrap_or_default();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_resizable(true)
            .with_inner_size([
                persistence.settings.window_width.clamp(100.0, 10000.0),
                persistence.settings.window_height.clamp(100.0, 10000.0),
            ]),
        ..Default::default()
    };
    eframe::run_native(
        "VRC Front Status",
        options,
        Box::new(|_| Ok(Box::new(FrontStatusApp::new(app_data_dir)))),
    )
}
