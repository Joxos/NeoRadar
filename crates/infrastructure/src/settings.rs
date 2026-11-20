//! Persisted user settings and their validation rules.
//!
//! Settings are JSON, saved with a temporary-file rename so an interrupted
//! write cannot leave a half-written file. Corrupt JSON is moved aside to
//! `settings.json.bad` and the defaults are used.

use std::path::{Path, PathBuf};

use neoradar_domain::{Server, ShipNameLanguage};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::paths::settings_file;

/// Persisted settings. Unknown JSON values are ignored (`#[serde(default)]`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub game_path: String,
    /// `auto`, `ru`, `eu`, `na`, `asia`, `cn`.
    pub server: String,
    pub secondary_server_enabled: bool,
    pub secondary_server: String,
    /// `auto`, `wg`, `vortex`.
    pub api_type: String,
    pub proxy_url: String,
    pub max_attempts: u32,
    pub request_delay_ms: u64,
    pub ship_name_language: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            game_path: String::new(),
            server: "auto".to_string(),
            secondary_server_enabled: false,
            secondary_server: "ru".to_string(),
            api_type: "auto".to_string(),
            proxy_url: String::new(),
            max_attempts: 3,
            request_delay_ms: 100,
            ship_name_language: "zh-cn".to_string(),
        }
    }
}

impl Settings {
    /// Optional secondary region used to query enemies separately.
    pub fn secondary_server(&self) -> Option<Server> {
        if self.secondary_server_enabled {
            Server::from_realm(&self.secondary_server)
        } else {
            None
        }
    }

    /// Parsed ship-name language, falling back to `Auto`.
    pub fn ship_language(&self) -> ShipNameLanguage {
        ShipNameLanguage::from_code(&self.ship_name_language).unwrap_or(ShipNameLanguage::Auto)
    }

    /// Validate enum-like values and retry/delay bounds.
    pub fn validate(&self) -> Result<(), String> {
        if !["auto", "ru", "eu", "na", "asia", "cn"]
            .contains(&self.server.to_ascii_lowercase().as_str())
        {
            return Err("服务器必须是 auto / ru / eu / na / asia / cn".into());
        }
        if !["auto", "ru", "eu", "na", "asia", "cn"]
            .contains(&self.secondary_server.to_ascii_lowercase().as_str())
        {
            return Err("副服务器必须是 ru / eu / na / asia / cn".into());
        }
        if !["auto", "wg", "vortex"].contains(&self.api_type.to_ascii_lowercase().as_str()) {
            return Err("数据源必须是 auto / wg / vortex".into());
        }
        if ShipNameLanguage::from_code(&self.ship_name_language).is_none() {
            return Err("船只名语言必须是 auto / zh-cn / en-us".into());
        }
        if !(1..=10).contains(&self.max_attempts) {
            return Err("重试次数必须在 1–10 之间".into());
        }
        if self.request_delay_ms > 2_000 {
            return Err("请求间隔不能超过 2000ms".into());
        }
        Ok(())
    }

    /// Whether the configured game path contains a `replays` directory.
    pub fn game_path_valid(&self) -> bool {
        !self.game_path.trim().is_empty()
            && Path::new(self.game_path.trim()).join("replays").is_dir()
    }
}

/// Errors from reading or writing `settings.json`.
#[derive(Debug, Error)]
pub enum SettingsError {
    #[error("settings could not be read or written: {0}")]
    Io(#[from] std::io::Error),
    #[error("settings are not valid JSON: {0}")]
    Json(#[from] serde_json::Error),
}

/// Loads/saves settings at a fixed path.
pub struct SettingsStore {
    path: PathBuf,
}

impl Default for SettingsStore {
    fn default() -> Self {
        Self::new(settings_file())
    }
}

impl SettingsStore {
    /// Use a custom path (tests) or the default user-data path.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Read settings. A missing/corrupt file yields defaults; corrupt JSON is
    /// renamed to `settings.json.bad` for diagnosis.
    pub fn load(&self) -> Settings {
        let Ok(text) = std::fs::read_to_string(&self.path) else {
            return Settings::default();
        };
        match serde_json::from_str(&text) {
            Ok(settings) => settings,
            Err(_) => {
                let backup = self.path.with_extension("json.bad");
                let _ = std::fs::rename(&self.path, backup);
                Settings::default()
            }
        }
    }

    /// Save atomically through a temporary file + rename.
    pub fn save(&self, settings: &Settings) -> Result<(), SettingsError> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let text = serde_json::to_string_pretty(settings)?;
        let temporary = self.path.with_extension("json.tmp");
        std::fs::write(&temporary, text)?;
        if let Err(error) = std::fs::rename(&temporary, &self.path) {
            let _ = std::fs::remove_file(&temporary);
            return Err(error.into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_a_complete_usable_profile() {
        let settings = Settings::default();
        assert_eq!(settings.server, "auto");
        assert_eq!(settings.api_type, "auto");
        assert_eq!(settings.max_attempts, 3);
        assert!(settings.validate().is_ok());
    }

    #[test]
    fn round_trips_through_json() {
        let directory = tempfile::tempdir().unwrap();
        let store = SettingsStore::new(directory.path().join("settings.json"));
        let settings = Settings {
            game_path: r"C:\Games\World_of_Warships".into(),
            server: "ASIA".into(),
            ..Settings::default()
        };

        store.save(&settings).unwrap();
        let loaded = store.load();
        assert_eq!(loaded, settings);
    }

    #[test]
    fn corrupt_file_falls_back_to_defaults_and_is_backed_up() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("settings.json");
        std::fs::write(&path, "{broken").unwrap();
        let store = SettingsStore::new(&path);
        let loaded = store.load();
        assert_eq!(loaded, Settings::default());
        assert!(path.with_extension("json.bad").exists());
    }

    #[test]
    fn rejects_invalid_enum_values() {
        let invalid_api = Settings {
            api_type: "yuyuko".into(),
            ..Settings::default()
        };
        assert!(invalid_api.validate().is_err());

        let invalid_attempts = Settings {
            api_type: "wg".into(),
            max_attempts: 0,
            ..Settings::default()
        };
        assert!(invalid_attempts.validate().is_err());
    }
}
