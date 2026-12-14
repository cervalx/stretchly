use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub microbreak_enabled: bool,
    pub microbreak_interval_sec: u64,
    pub microbreak_duration_sec: u64,
    pub microbreak_strict: bool,

    pub regular_enabled: bool,
    pub regular_every_n_microbreaks: u32,
    pub regular_duration_sec: u64,
    pub regular_strict: bool,

    pub long_enabled: bool,
    pub long_interval_sec: u64,
    pub long_duration_sec: u64,
    pub long_strict: bool,

    pub postpone_sec: u64,
    pub postpone_limit: u32,

    pub natural_breaks: bool,
    pub idle_reset_sec: u64,

    pub fullscreen: bool,
    pub all_screens: bool,
    pub opacity: f32,

    pub main_color: String,
    pub prepare_sleep_hour: u32,
    pub go_sleep_hour: u32,
    pub prepare_sleep_color: String,
    pub go_sleep_color: String,
    pub morning_hour: u32,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            microbreak_enabled: true,
            microbreak_interval_sec: 600,
            microbreak_duration_sec: 20,
            microbreak_strict: false,

            regular_enabled: true,
            regular_every_n_microbreaks: 2,
            regular_duration_sec: 300,
            regular_strict: false,

            long_enabled: true,
            long_interval_sec: 10800,
            long_duration_sec: 3600,
            long_strict: false,

            postpone_sec: 120,
            postpone_limit: 1,

            natural_breaks: true,
            idle_reset_sec: 300,

            fullscreen: false,
            all_screens: true,
            opacity: 0.92,

            main_color: "#478484".into(),
            prepare_sleep_hour: 18,
            go_sleep_hour: 20,
            prepare_sleep_color: "#C26A1B".into(),
            go_sleep_color: "#A63434".into(),
            morning_hour: 6,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NamedPreset {
    pub name: String,
    pub saved_at_utc: String,
    pub settings: AppSettings,
}

pub fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Stretchly")
}

pub fn settings_path() -> PathBuf {
    config_dir().join("rust-settings.json")
}

pub fn presets_path() -> PathBuf {
    config_dir().join("rust-presets.json")
}

pub fn load_settings_from(path: &Path) -> AppSettings {
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_settings_to(path: &Path, settings: &AppSettings) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())
}

pub fn load_presets_from(path: &Path) -> Vec<NamedPreset> {
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_preset_to(
    path: &Path,
    name: String,
    settings: AppSettings,
) -> Result<Vec<NamedPreset>, String> {
    let trimmed = name.trim().to_string();
    if trimmed.is_empty() {
        return Err("Preset name cannot be empty".into());
    }
    let mut presets = load_presets_from(path);
    let entry = NamedPreset {
        name: trimmed.clone(),
        saved_at_utc: Utc::now().to_rfc3339(),
        settings,
    };
    if let Some(existing) = presets.iter_mut().find(|p| p.name == trimmed) {
        *existing = entry;
    } else {
        presets.push(entry);
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(&presets).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())?;
    Ok(presets)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_and_presets_round_trip() {
        let dir = std::env::temp_dir().join(format!("stretchly-test-{}", std::process::id()));
        let sp = dir.join("settings.json");
        let pp = dir.join("presets.json");

        let mut s = AppSettings::default();
        s.main_color = "#567890".into();
        save_settings_to(&sp, &s).unwrap();
        assert_eq!(load_settings_from(&sp), s);

        let presets = save_preset_to(&pp, "Workday".into(), s.clone()).unwrap();
        assert_eq!(presets.len(), 1);
        assert_eq!(presets[0].name, "Workday");
        assert!(presets[0].saved_at_utc.ends_with('Z') || presets[0].saved_at_utc.contains("+00:00"));
        assert_eq!(load_presets_from(&pp), presets);

        let _ = fs::remove_dir_all(&dir);
    }
}
