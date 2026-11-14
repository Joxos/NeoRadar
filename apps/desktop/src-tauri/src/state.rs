use std::sync::atomic::AtomicBool;
use std::sync::{Arc, RwLock};

use neoradar_infrastructure::{
    Settings, SettingsStore, ShipCatalog, WatchListStore, ensure_user_data_dir,
};

use crate::contracts::BattlefieldDto;

pub struct AppState {
    pub settings: RwLock<Settings>,
    pub settings_store: SettingsStore,
    pub watchlist: WatchListStore,
    pub catalog: Arc<ShipCatalog>,
    pub current: RwLock<Option<BattlefieldDto>>,
    pub loading: AtomicBool,
}

impl AppState {
    pub fn new() -> Result<Self, String> {
        ensure_user_data_dir().map_err(|error| format!("无法创建用户数据目录：{error}"))?;
        let settings_store = SettingsStore::default();
        let settings = settings_store.load();
        let catalog =
            ShipCatalog::bundled().map_err(|error| format!("无法加载船只目录：{error}"))?;
        Ok(Self {
            settings: RwLock::new(settings),
            settings_store,
            watchlist: WatchListStore::default(),
            catalog: Arc::new(catalog),
            current: RwLock::new(None),
            loading: AtomicBool::new(false),
        })
    }

    pub fn settings(&self) -> Settings {
        self.settings
            .read()
            .unwrap_or_else(|error| error.into_inner())
            .clone()
    }

    pub fn replace_settings(&self, settings: Settings) {
        *self
            .settings
            .write()
            .unwrap_or_else(|error| error.into_inner()) = settings;
    }

    pub fn current(&self) -> Option<BattlefieldDto> {
        self.current
            .read()
            .unwrap_or_else(|error| error.into_inner())
            .clone()
    }

    pub fn set_current(&self, dto: Option<BattlefieldDto>) {
        *self
            .current
            .write()
            .unwrap_or_else(|error| error.into_inner()) = dto;
    }
}
