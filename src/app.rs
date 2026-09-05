use crate::data::{Persistence, Settings};
use crate::osc::VrcOscSender;
use crate::strings;
use eframe::egui;
use eframe::egui::FontFamily::Proportional;
use eframe::egui::scroll_area::ScrollBarVisibility;
use eframe::egui::style::ScrollStyle;
use eframe::egui::{Align, FontId, Grid, Label, RichText, ScrollArea, TextStyle, TextWrapMode};
use egui::Slider;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use std::thread;

pub enum StatusItem {
    Status(Option<String>),
    Header(String),
}

pub struct FrontStatusApp {
    app_data_dir: PathBuf,
    persistence: Persistence,
    editing: bool,
    save_error: bool,
    port_string: String,
    current_status: Arc<RwLock<Option<String>>>,
    osc_sender: VrcOscSender,
}

impl FrontStatusApp {
    pub fn new(app_data_dir: PathBuf) -> Self {
        let mut instance = Self {
            app_data_dir,
            editing: false,
            persistence: Default::default(),
            port_string: Settings::default_osc_port().to_string(),
            save_error: false,
            current_status: Arc::new(RwLock::new(None)),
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
        self.persistence = Persistence::load(&self.app_data_dir).unwrap_or_default();
        self.osc_sender
            .set_localhost_port(self.persistence.settings.osc_port);
        self.port_string = self.persistence.settings.osc_port.to_string();
    }

    fn save_persistence(&mut self) {
        self.save_error = self.persistence.save(&self.app_data_dir).is_err();
    }

    fn status_items(&self) -> Vec<StatusItem> {
        vec![StatusItem::Status(None)]
            .into_iter()
            .chain(
                self.persistence
                    .statuses
                    .split('\n')
                    .into_iter()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(|s| {
                        if s.starts_with("#") {
                            StatusItem::Header(s.trim_start_matches("#").trim().to_string())
                        } else {
                            StatusItem::Status(Some(s.to_string()))
                        }
                    }),
            )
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

    fn display_selector(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add(Label::new(strings::RATE_LIMIT_WARN).halign(Align::Center));
        });
        ui.centered_and_justified(|ui| {
            let size = self.persistence.settings.font_size.clamp(9.0, 48.0);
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

                        for status in self.status_items() {
                            match status {
                                StatusItem::Header(s) => {
                                    ui.separator();
                                    if !s.is_empty() {
                                        ui.label(RichText::new(s).underline().size(size * 0.75));
                                    }
                                }
                                StatusItem::Status(s) => {
                                    ui.selectable_value(
                                        &mut *current_status,
                                        s.clone(),
                                        &s.unwrap_or_else(|| strings::NONE_STATUS.to_string()),
                                    );
                                }
                            }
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

    fn display_settings(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            Grid::new("settings_grid")
                .num_columns(2)
                .spacing((10.0, 2.0))
                .show(ui, |ui| {
                    ui.label(strings::FONT_SIZE_LABEL);
                    if ui
                        .add(
                            Slider::new(
                                &mut self.persistence.settings.font_size,
                                9.0..=48.0,
                            )
                                .integer()
                                .suffix("px"),
                        )
                        .changed()
                    {
                        self.save_persistence();
                    }
                    ui.end_row();

                    ui.label(strings::OSC_PORT_LABEL);
                    if ui.text_edit_singleline(&mut self.port_string).lost_focus() {
                        self.persistence.settings.osc_port = self
                            .port_string
                            .trim()
                            .parse()
                            .unwrap_or(Settings::default_osc_port());
                        self.osc_sender
                            .set_localhost_port(self.persistence.settings.osc_port);
                        self.port_string = self.persistence.settings.osc_port.to_string();
                        self.save_persistence();
                    }
                    ui.end_row();
                    ui.label(strings::APP_DATA_PATH_LABEL);
                    ui.add(
                        Label::new(self.app_data_dir.to_str().unwrap_or("???"))
                            .selectable(true)
                            .wrap_mode(TextWrapMode::Truncate),
                    );
                });
            ui.separator();
            ui.collapsing(strings::STATUSES_HELP_DISCLOSURE, |ui| {
                ui.label(strings::STATUSES_HELP);
            });
        });
        ui.centered_and_justified(|ui| {
            if ui
                .text_edit_multiline(&mut self.persistence.statuses)
                .changed()
            {
                self.save_persistence()
            }
        });
    }
}

impl eframe::App for FrontStatusApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let (window_width, window_height) = frame
            .winit_window()
            .map(|window| window.inner_size().to_logical(window.scale_factor()))
            .map(|size| (size.width, size.height))
            .unwrap_or((
                Settings::default_window_width(),
                Settings::default_window_height(),
            ));
        if window_width != self.persistence.settings.window_width
            || window_height != self.persistence.settings.window_height
        {
            self.persistence.settings.window_width = window_width;
            self.persistence.settings.window_height = window_height;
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
                self.display_settings(ui);
            } else {
                self.display_selector(ui);
            }
        });
    }
}
