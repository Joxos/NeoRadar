use std::path::{Path, PathBuf};

use neoradar_domain::{DEFAULT_TEMPLATE, Server, ShipNameLanguage, Thresholds, WeightingConfig};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::paths::settings_file;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub version: u32,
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
    pub output_template: String,
    pub output_auto_copy: bool,
    pub output_chunk: bool,
    pub ape_winrate_threshold: f64,
    pub ape_battle_threshold: f64,
    pub unicum_winrate_threshold: f64,
    pub unicum_battle_threshold: f64,
    pub weight_solo: f64,
    pub weight_div2: f64,
    pub weight_div3: f64,
    pub ship_max_weight: f64,
    pub ship_battles_at_max_weight: f64,
    pub theme: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: 1,
            game_path: String::new(),
            server: "auto".to_string(),
            secondary_server_enabled: false,
            secondary_server: "ru".to_string(),
            api_type: "auto".to_string(),
            proxy_url: String::new(),
            max_attempts: 3,
            request_delay_ms: 100,
            ship_name_language: "zh-cn".to_string(),
            output_template: DEFAULT_TEMPLATE.to_string(),
            output_auto_copy: true,
            output_chunk: true,
            ape_winrate_threshold: 47.0,
            ape_battle_threshold: 0.0,
            unicum_winrate_threshold: 58.0,
            unicum_battle_threshold: 500.0,
            weight_solo: 5.0,
            weight_div2: 2.0,
            weight_div3: 1.0,
            ship_max_weight: 20.0,
            ship_battles_at_max_weight: 60.0,
            theme: "dark".to_string(),
        }
    }
}

impl Settings {
    pub fn configured_server(&self) -> Option<Server> {
        if self.server.eq_ignore_ascii_case("auto") {
            None
        } else {
            Server::from_realm(&self.server)
        }
    }

    pub fn secondary_server(&self) -> Option<Server> {
        if self.secondary_server_enabled {
            Server::from_realm(&self.secondary_server)
        } else {
            None
        }
    }

    pub fn ship_language(&self) -> ShipNameLanguage {
        ShipNameLanguage::from_code(&self.ship_name_language).unwrap_or(ShipNameLanguage::Auto)
    }

    pub fn weighting(&self) -> WeightingConfig {
        WeightingConfig {
            account_solo_weight: self.weight_solo,
            account_div2_weight: self.weight_div2,
            account_div3_weight: self.weight_div3,
            ship_max_weight_percent: self.ship_max_weight,
            ship_battles_at_max_weight: self.ship_battles_at_max_weight,
        }
    }

    pub fn thresholds(&self) -> Thresholds {
        Thresholds {
            ape_winrate_percent: self.ape_winrate_threshold,
            ape_battles: self.ape_battle_threshold,
            unicum_winrate_percent: self.unicum_winrate_threshold,
            unicum_battles: self.unicum_battle_threshold,
        }
    }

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
        for (name, value) in [
            ("apes 阈值", self.ape_winrate_threshold),
            ("unicum 阈值", self.unicum_winrate_threshold),
        ] {
            if !(0.0..=100.0).contains(&value) {
                return Err(format!("{name} 必须在 0–100 之间"));
            }
        }
        for (name, value) in [
            ("单人权重", self.weight_solo),
            ("双排权重", self.weight_div2),
            ("三排权重", self.weight_div3),
            ("单船最大权重", self.ship_max_weight),
        ] {
            if !value.is_finite() || value < 0.0 {
                return Err(format!("{name} 必须是非负数"));
            }
        }
        if !self.ship_battles_at_max_weight.is_finite() || self.ship_battles_at_max_weight < 0.0 {
            return Err("单船权重封顶场次必须是非负数".into());
        }
        Ok(())
    }

    pub fn game_path_valid(&self) -> bool {
        !self.game_path.trim().is_empty()
            && Path::new(self.game_path.trim()).join("replays").is_dir()
    }
}

#[derive(Debug, Error)]
pub enum SettingsError {
    #[error("settings could not be read or written: {0}")]
    Io(#[from] std::io::Error),
    #[error("settings are not valid JSON: {0}")]
    Json(#[from] serde_json::Error),
}

pub struct SettingsStore {
    path: PathBuf,
}

impl Default for SettingsStore {
    fn default() -> Self {
        Self::new(settings_file())
    }
}

impl SettingsStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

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
        assert!(settings.output_auto_copy);
        assert_eq!(settings.weighting().account_solo_weight, 5.0);
        assert_eq!(settings.thresholds().unicum_winrate_percent, 58.0);
        assert!(settings.validate().is_ok());
    }

    #[test]
    fn round_trips_through_json() {
        let directory = tempfile::tempdir().unwrap();
        let store = SettingsStore::new(directory.path().join("settings.json"));
        let settings = Settings {
            game_path: r"C:\Games\World_of_Warships".into(),
            server: "ASIA".into(),
            output_template: "hello {AllyAvgBattles}".into(),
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
