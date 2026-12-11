use crate::data::{Persistence, Settings};
use crate::osc::VrcOscSender;
use crate::strings;
use eframe::egui;
use eframe::egui::FontFamily::Proportional;
use eframe::egui::scroll_area::ScrollBarVisibility;
use eframe::egui::style::ScrollStyle;
use eframe::egui::text::LayoutJob;
use eframe::egui::{
    Align, FontId, FontSelection, Grid, Label, RichText, ScrollArea, TextStyle, TextWrapMode, Ui,
};
use egui::Slider;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use std::thread;

pub enum StatusItem {
    Status(Option<Status>),
    Header(String),
}

#[derive(Clone, Eq, PartialEq, Hash)]
pub struct Status {
    chatbox: String,
    parameter_value: i32,
}

impl Status {
    pub fn parse(line: &str) -> Status {
        if let Some((start, end)) = line.rsplit_once('=')
            && !start.trim().is_empty()
            && let Ok(parameter_value) = end.trim().parse::<i32>()
        {
            Self {
                chatbox: start.trim().replace("\\n", "\n"),
                parameter_value,
            }
        } else {
            Self {
                chatbox: line.replace("\\n", "\n"),
                parameter_value: 0,
            }
        }
    }
}

impl VrcOscSender {
    pub fn send_status(&self, status_parameter: &String, status: &Status) {
        self.set_chatbox(status.chatbox.clone());
        if !status_parameter.is_empty() {
            self.set_parameter(status_parameter.clone(), status.parameter_value);
        }
    }
}

pub struct FrontStatusApp {
    app_data_dir: PathBuf,
    persistence: Persistence,
    editing: bool,
    save_error: bool,
    ui_port_string: String,
    ui_status_parameter: String,
    thread_status_parameter: Arc<RwLock<String>>,
    current_status: Arc<RwLock<Option<Status>>>,
    osc_sender: VrcOscSender,
}

impl FrontStatusApp {
    pub fn new(app_data_dir: PathBuf) -> Self {
        let mut instance = Self {
            app_data_dir,
            editing: false,
            persistence: Default::default(),
            ui_port_string: Settings::default_osc_port().to_string(),
            ui_status_parameter: Settings::default_front_parameter().to_string(),
            save_error: false,
            thread_status_parameter: Arc::new(RwLock::new("".to_string())),
            current_status: Arc::new(RwLock::new(None)),
            osc_sender: VrcOscSender::new().unwrap(),
        };
        instance.load_persistence();

        let sender_clone = instance.osc_sender.clone();
        let current_status_clone = instance.current_status.clone();
        let status_parameter_clone = instance.thread_status_parameter.clone();
        thread::Builder::new()
            .name("text_refresh_daemon".to_string())
            .spawn(move || {
                Self::refresh_daemon(sender_clone, current_status_clone, status_parameter_clone)
            })
            .expect("Error creating text refresh daemon");
        instance
    }

    fn load_persistence(&mut self) {
        self.persistence = Persistence::load(&self.app_data_dir).unwrap_or_default();
        self.osc_sender
            .set_localhost_port(self.persistence.settings.osc_port);
        self.ui_port_string = self.persistence.settings.osc_port.to_string();
        self.ui_status_parameter = self.persistence.settings.status_parameter.clone();
        *self.thread_status_parameter.write().unwrap() =
            self.persistence.settings.status_parameter.clone();
    }

    fn save_persistence(&mut self) {
        self.save_error = self.persistence.save(&self.app_data_dir).is_err();
    }

    fn status_items(&self) -> Vec<StatusItem> {
        vec![StatusItem::Status(Default::default())]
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
                            StatusItem::Status(Some(Status::parse(s)))
                        }
                    }),
            )
            .collect()
    }

    fn refresh_daemon(
        vrc_osc_sender: VrcOscSender,
        current_status: Arc<RwLock<Option<Status>>>,
        status_parameter: Arc<RwLock<String>>,
    ) {
        loop {
            if let Ok(status_ref) = current_status.read()
                && let Ok(status_parameter_ref) = status_parameter.read()
            {
                if let Some(status) = &*status_ref {
                    vrc_osc_sender.send_status(&*status_parameter_ref, status);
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
                                StatusItem::Status(status) => {
                                    self.draw_status_button(ui, size, status, &mut *current_status);
                                }
                            }
                        }

                        if *current_status != pre_status {
                            self.osc_sender.send_status(
                                &self.persistence.settings.status_parameter,
                                current_status.as_ref().unwrap_or(&Status {
                                    chatbox: "".to_string(),
                                    parameter_value: 0,
                                }),
                            );
                        }
                    });
                });
        });
    }

    fn draw_status_button(
        &self,
        ui: &mut Ui,
        size: f32,
        status: Option<Status>,
        current_status: &mut Option<Status>,
    ) {
        let segments = match &status {
            Some(status) => {
                if let Some((first, rest)) = status.chatbox.split_once('\n') {
                    vec![
                        RichText::new(first.to_string()),
                        RichText::new(format!("\n{}", rest)).size(size * 0.6),
                    ]
                } else {
                    vec![RichText::new(status.chatbox.clone())]
                }
            }
            None => vec![RichText::new(strings::NONE_STATUS.to_string())],
        };
        let mut label = LayoutJob::default();
        label.halign = Align::Center;
        for segment in segments {
            segment.append_to(
                &mut label,
                &ui.style(),
                FontSelection::Default,
                Align::Center,
            )
        }
        ui.selectable_value(current_status, status.clone(), label);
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
                            Slider::new(&mut self.persistence.settings.font_size, 9.0..=48.0)
                                .integer()
                                .suffix("px"),
                        )
                        .changed()
                    {
                        self.save_persistence();
                    }
                    ui.end_row();

                    ui.label(strings::OSC_PORT_LABEL);
                    if ui
                        .text_edit_singleline(&mut self.ui_port_string)
                        .lost_focus()
                    {
                        self.persistence.settings.osc_port = self
                            .ui_port_string
                            .trim()
                            .parse()
                            .unwrap_or(Settings::default_osc_port());
                        self.osc_sender
                            .set_localhost_port(self.persistence.settings.osc_port);
                        self.ui_port_string = self.persistence.settings.osc_port.to_string();
                        self.save_persistence();
                    }
                    ui.end_row();

                    ui.label(strings::STATUS_PARAMETER_LABEL);
                    if ui
                        .text_edit_singleline(&mut self.ui_status_parameter)
                        .lost_focus()
                    {
                        self.persistence.settings.status_parameter =
                            self.ui_status_parameter.trim().to_string();
                        self.ui_status_parameter =
                            self.persistence.settings.status_parameter.clone();
                        *self.thread_status_parameter.write().unwrap() =
                            self.persistence.settings.status_parameter.clone();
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
