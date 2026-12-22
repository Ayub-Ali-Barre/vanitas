use crate::models::{LibraryData, Settings};
use std::fs;
use std::path::PathBuf;

fn app_dir() -> PathBuf {
    let dir = dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Vanitas");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn load_library() -> LibraryData {
    let path = app_dir().join("library.json");
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(data) = serde_json::from_str::<LibraryData>(&raw) {
            return data;
        }
    }
    let default = LibraryData::default();
    save_library(&default);
    default
}

pub fn save_library(data: &LibraryData) {
    let path = app_dir().join("library.json");
    if let Ok(json) = serde_json::to_string_pretty(data) {
        let _ = fs::write(path, json);
    }
}

pub fn load_settings() -> Settings {
    let path = app_dir().join("settings.json");
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(s) = serde_json::from_str::<Settings>(&raw) {
            return s;
        }
    }
    let default = Settings::default();
    save_settings(&default);
    default
}

pub fn save_settings(settings: &Settings) {
    let path = app_dir().join("settings.json");
    if let Ok(json) = serde_json::to_string_pretty(settings) {
        let _ = fs::write(path, json);
    }
}
