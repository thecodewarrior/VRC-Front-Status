use crate::strings;
use serde::{Deserialize, Serialize};
use std::io;
use std::path::Path;

#[derive(Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "Settings::default_osc_port")]
    pub osc_port: u16,
    #[serde(default = "Settings::default_font_size")]
    pub font_size: f32,
    #[serde(default = "Settings::default_front_parameter")]
    pub status_parameter: String,
    #[serde(default = "Settings::default_window_width")]
    pub window_width: f32,
    #[serde(default = "Settings::default_window_height")]
    pub window_height: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            osc_port: Self::default_osc_port(),
            font_size: Self::default_font_size(),
            status_parameter: Self::default_front_parameter(),
            window_width: Self::default_window_width(),
            window_height: Self::default_window_height(),
        }
    }
}

impl Settings {
    pub fn default_osc_port() -> u16 {
        9000
    }
    pub fn default_font_size() -> f32 {
        24.0
    }
    pub fn default_front_parameter() -> String {
        "".to_string()
    }
    pub fn default_window_width() -> f32 {
        320.0
    }
    pub fn default_window_height() -> f32 {
        275.0
    }
}

pub struct Persistence {
    pub settings: Settings,
    pub statuses: String,
}

impl Persistence {
    pub fn load(app_data_dir: &Path) -> io::Result<Self> {
        let settings_text = std::fs::read_to_string(app_data_dir.join("settings.json"))?;
        let statuses_text = std::fs::read_to_string(app_data_dir.join("statuses.txt"));
        Ok(Self {
            settings: serde_json::de::from_str(&settings_text)?,
            statuses: statuses_text.unwrap_or_else(|_| strings::EXAMPLE_STATUS_FILE.to_string()),
        })
    }

    pub fn save(&self, app_data_dir: &Path) -> io::Result<()> {
        let serialized = serde_json::to_string_pretty(&self.settings)?;
        std::fs::write(app_data_dir.join("settings.json"), serialized)?;
        std::fs::write(app_data_dir.join("statuses.txt"), &self.statuses)?;
        Ok(())
    }
}

impl Default for Persistence {
    fn default() -> Self {
        Self {
            settings: Default::default(),
            statuses: strings::EXAMPLE_STATUS_FILE.to_string(),
        }
    }
}
