// SenKey - Modern Vietnamese Input Method
// Copyright (C) 2026 SenKey Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Versioned TOML configuration model with atomic save and per-application persistence (#813, #810).

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use senkey_gaming::{default_game_profiles, GameProfile, GamingPolicy};
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const CONFIG_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("failed to read config file: {0}")]
    Io(#[from] std::io::Error),
    #[error("failed to parse TOML config: {0}")]
    TomlParse(#[from] toml::de::Error),
    #[error("failed to serialize TOML config: {0}")]
    TomlSerialize(#[from] toml::ser::Error),
    #[error("invalid config JSON: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InputMethodConfig {
    Telex,
    Vni,
    SimpleTelex,
    Viqr,
    MsVi,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OutputEncodingConfig {
    UnicodeNfc,
    UnicodeNfd,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToneStyleConfig {
    Classic,
    Modern,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputConfig {
    pub viet_enabled_by_default: bool,
    pub method: InputMethodConfig,
    pub encoding: OutputEncodingConfig,
    pub tone_style: ToneStyleConfig,
    pub free_marking: bool,
    pub spell_check: bool,
    pub strict_spell_check: bool,
    pub auto_restore_english: bool,
    pub auto_capitalize_sentence: bool,
    pub macro_enabled: bool,
    pub always_macro: bool,
    pub smart_macro_case: bool,
    pub custom_keymap_text: String,
}

impl Default for InputConfig {
    fn default() -> Self {
        Self {
            viet_enabled_by_default: true,
            method: InputMethodConfig::Telex,
            encoding: OutputEncodingConfig::UnicodeNfc,
            tone_style: ToneStyleConfig::Classic,
            free_marking: true,
            spell_check: true,
            strict_spell_check: false,
            auto_restore_english: true,
            auto_capitalize_sentence: false,
            macro_enabled: true,
            always_macro: false,
            smart_macro_case: true,
            custom_keymap_text: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HotkeysConfig {
    pub disable_all_hotkeys: bool,
    pub toggle_vie_eng: String,
    pub quick_convert_clipboard: String,
    pub restore_last_word: String,
}

impl Default for HotkeysConfig {
    fn default() -> Self {
        Self {
            disable_all_hotkeys: false,
            toggle_vie_eng: "Ctrl+Shift".into(),
            quick_convert_clipboard: "Ctrl+Shift+F6".into(),
            restore_last_word: "Ctrl+Shift+R".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppearanceConfig {
    pub theme: ThemeMode,
    pub use_mica: bool,
    pub accent_hex: String,
    pub tray_show_mode_badge: bool,
    pub ui_language: String,
}

impl Default for AppearanceConfig {
    fn default() -> Self {
        Self {
            theme: ThemeMode::System,
            use_mica: true,
            accent_hex: "#0078D4".into(),
            tray_show_mode_badge: true,
            ui_language: "vi".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemConfig {
    pub start_with_windows: bool,
    pub show_tray_icon: bool,
    pub remember_per_app_state: bool,
    pub auto_check_updates: bool,
    pub offline_mode_only: bool,
}

impl Default for SystemConfig {
    fn default() -> Self {
        Self {
            start_with_windows: false,
            show_tray_icon: true,
            remember_per_app_state: true,
            auto_check_updates: false,
            offline_mode_only: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PerAppPreference {
    pub process_name: String,
    pub viet_mode: bool,
    pub charset: String,
    pub input_method: Option<InputMethodConfig>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GamingConfig {
    pub enabled: bool,
    pub default_policy: GamingPolicy,
    pub profiles: Vec<GameProfile>,
}

impl Default for GamingConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            default_policy: GamingPolicy::SmartAuto,
            profiles: default_game_profiles(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacroRule {
    pub trigger: String,
    pub expansion: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SenKeyConfig {
    pub schema_version: u32,
    pub input: InputConfig,
    pub hotkeys: HotkeysConfig,
    pub appearance: AppearanceConfig,
    pub system: SystemConfig,
    pub gaming: GamingConfig,
    pub per_app: BTreeMap<String, PerAppPreference>,
    pub macros: Vec<MacroRule>,
}

impl Default for SenKeyConfig {
    fn default() -> Self {
        Self {
            schema_version: CONFIG_SCHEMA_VERSION,
            input: InputConfig::default(),
            hotkeys: HotkeysConfig::default(),
            appearance: AppearanceConfig::default(),
            system: SystemConfig::default(),
            gaming: GamingConfig::default(),
            per_app: BTreeMap::new(),
            macros: Vec::new(),
        }
    }
}

impl SenKeyConfig {
    pub fn default_config_path() -> PathBuf {
        #[cfg(windows)]
        {
            if let Ok(appdata) = std::env::var("APPDATA") {
                return PathBuf::from(appdata).join("SenKey").join("config.toml");
            }
        }
        if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
            return PathBuf::from(xdg).join("senkey").join("config.toml");
        }
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home)
                .join(".config")
                .join("senkey")
                .join("config.toml");
        }
        PathBuf::from("senkey_config.toml")
    }

    pub fn load_or_default(path: &Path) -> Result<Self, ConfigError> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let content = fs::read_to_string(path)?;
        let cfg: Self = toml::from_str(&content)?;
        Ok(cfg)
    }

    /// Saves configuration atomically (`write temp file -> flush/sync -> rename`),
    /// preventing partial/corrupted config files on unexpected shutdown (#813).
    pub fn save_atomic(&self, path: &Path) -> Result<(), ConfigError> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let body = toml::to_string_pretty(self)?;
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("config.toml");
        let tmp_path = path.with_file_name(format!(".{file_name}.{}.tmp", std::process::id()));
        {
            let mut f = File::create(&tmp_path)?;
            f.write_all(body.as_bytes())?;
            f.sync_all()?;
        }
        fs::rename(&tmp_path, path)?;
        Ok(())
    }

    pub fn set_per_app_preference(&mut self, pref: PerAppPreference) {
        let key = normalize_app_key(&pref.process_name);
        if !key.is_empty() {
            self.per_app.insert(key, pref);
        }
    }

    pub fn get_per_app_preference(&self, process_name: &str) -> Option<&PerAppPreference> {
        let key = normalize_app_key(process_name);
        self.per_app.get(&key)
    }
}

fn normalize_app_key(name: &str) -> String {
    name.rsplit(['\\', '/'])
        .next()
        .unwrap_or(name)
        .trim()
        .to_ascii_lowercase()
}
