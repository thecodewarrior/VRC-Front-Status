use crate::osc::VrcOscSender;
use crate::strings;
use eframe::egui;
use eframe::egui::FontFamily::Proportional;
use eframe::egui::scroll_area::ScrollBarVisibility;
use eframe::egui::style::ScrollStyle;
use eframe::egui::{Align, FontId, Label, ScrollArea, TextStyle};
use egui::Slider;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use std::{io, thread};

#[derive(Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "default_font_size")]
    pub font_size: f32,
    #[serde(default = "default_window_width")]
    pub window_width: f32,
    #[serde(default = "default_window_height")]
    pub window_height: f32,
}

fn default_font_size() -> f32 {
    24.0
}
fn default_window_width() -> f32 {
    320.0
}
fn default_window_height() -> f32 {
    240.0
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            font_size: default_font_size(),
            window_width: default_window_width(),
            window_height: default_window_height(),
        }
    }
}

impl Settings {
    pub fn new_from_file(path: &Path) -> io::Result<Settings> {
        let text = std::fs::read_to_string(path)?;
        Ok(serde_json::de::from_str(&text)?)
    }

    pub fn save_persistence(&self, path: &Path) -> io::Result<()> {
        let serialized = serde_json::to_string_pretty(self)?;
        std::fs::write(path, serialized)?;
        Ok(())
    }
}

pub struct FrontStatusApp {
    settings_path: PathBuf,
    statuses_path: PathBuf,
    statuses: String,
    settings: Settings,
    editing: bool,
    save_error: bool,
    current_status: Arc<RwLock<Option<String>>>,
    osc_sender: VrcOscSender,
}

impl FrontStatusApp {
    pub fn new(settings_path: PathBuf, statuses_path: PathBuf) -> Self {
        let mut instance = Self {
            settings_path,
            statuses_path,
            editing: false,
            statuses: "".to_string(),
            settings: Default::default(),
            current_status: Arc::new(RwLock::new(None)),
            save_error: false,
            osc_sender: VrcOscSender::new().unwrap(),
        };
        instance.load_persistence();

        let sender_clone = instance.osc_sender.clone();
        let current_status_clone = instance.current_status.clone();
        thread::Builder::new()
            .name("text_refresh_daemon".to_string())
            .spawn(move || Self::refresh_daemon(sender_clone, current_status_clone))
            .expect("Error creating text refresh daemon");
        instance
    }

    fn load_persistence(&mut self) {
        self.settings = Settings::new_from_file(&self.settings_path).unwrap_or_default();
        self.statuses = std::fs::read_to_string(&self.statuses_path).unwrap_or_default();
    }

    fn save_persistence(&mut self) {
        self.save_error = self.settings.save_persistence(&self.settings_path).is_err();
        self.save_error =
            std::fs::write(&self.statuses_path, &self.statuses).is_err() || self.save_error;
    }

    fn split_statuses(&self) -> Vec<String> {
        self.statuses
            .split('\n')
            .into_iter()
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.starts_with("#"))
            .map(|s| s.to_string())
            .collect()
    }

    fn refresh_daemon(vrc_osc_sender: VrcOscSender, current_front: Arc<RwLock<Option<String>>>) {
        loop {
            if let Ok(front_ref) = current_front.read() {
                if let Some(front) = &*front_ref {
                    vrc_osc_sender.set_chatbox(front.clone());
                }
            }
            thread::sleep(std::time::Duration::from_millis(10_000));
        }
    }
}

impl eframe::App for FrontStatusApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let (window_width, window_height) = frame
            .winit_window()
            .map(|window| window.inner_size().to_logical(window.scale_factor()))
            .map(|size| (size.width, size.height))
            .unwrap_or((default_window_width(), default_window_height()));
        if window_width != self.settings.window_width
            || window_height != self.settings.window_height
        {
            self.settings.window_width = window_width;
            self.settings.window_height = window_height;
            self.save_persistence();
        }

        egui::CentralPanel::default().show(ui, |ui| {
            if self.save_error {
                ui.vertical_centered(|ui| ui.label(strings::ERROR_SAVING));
            }
            ui.horizontal(|ui| {
                ui.centered_and_justified(|ui| {
                    ui.toggle_value(&mut self.editing, strings::EDIT_MODE_BUTTON)
                        .changed();
                })
            });
            if self.editing {
                ui.vertical_centered(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(strings::FONT_SIZE_LABEL);
                        if ui
                            .add(
                                Slider::new(&mut self.settings.font_size, 9.0..=48.0)
                                    .integer()
                                    .suffix("px"),
                            )
                            .changed()
                        {
                            self.save_persistence()
                        }
                    });
                    ui.add(Label::new(strings::STATUSES_HELP).halign(Align::Center));
                });
                ui.centered_and_justified(|ui| {
                    if ui.text_edit_multiline(&mut self.statuses).changed() {
                        self.save_persistence()
                    }
                });
            } else {
                ui.vertical_centered(|ui| {
                    ui.add(Label::new(strings::RATE_LIMIT_WARN).halign(Align::Center));
                });
                ui.centered_and_justified(|ui| {
                    let size = self.settings.font_size.clamp(9.0, 48.0);
                    ui.style_mut().spacing.scroll = ScrollStyle::solid();
                    ui.style_mut().spacing.scroll.bar_width = size;
                    ui.style_mut()
                        .text_styles
                        .insert(TextStyle::Body, FontId::new(size, Proportional));

                    ScrollArea::vertical()
                        .auto_shrink(false)
                        .scroll_bar_visibility(ScrollBarVisibility::VisibleWhenNeeded)
                        .show(ui, |ui| {
                            ui.vertical_centered_justified(|ui| {
                                let mut current_status = self.current_status.write().unwrap();
                                let pre_status = current_status.clone();

                                ui.selectable_value(
                                    &mut *current_status,
                                    None,
                                    strings::NONE_STATUS,
                                );

                                for status in self.split_statuses() {
                                    ui.selectable_value(
                                        &mut *current_status,
                                        Some(status.clone()),
                                        &status,
                                    );
                                }

                                if *current_status != pre_status {
                                    self.osc_sender.set_chatbox(
                                        current_status.clone().unwrap_or("".to_string()),
                                    );
                                }
                            });
                        });
                });
            }
        });
    }
}
