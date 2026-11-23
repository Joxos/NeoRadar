use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};

use neoradar_infrastructure::{
    GameAssetStore, GameAssetsDto, GameAssetsRequest, Settings, SettingsStore, ShipCatalog,
    WatchListStore, ensure_user_data_dir,
};
use tauri::AppHandle;

use crate::assets;
use crate::contracts::{BattlePhase, BattlefieldDto};

pub struct AppState {
    pub settings: RwLock<Settings>,
    pub settings_store: SettingsStore,
    pub watchlist: WatchListStore,
    pub catalog: Arc<ShipCatalog>,
    pub current: RwLock<Option<(BattlefieldDto, BattlePhase)>>,
    pub loading: AtomicBool,
    pub auto_refresh: AtomicBool,
    /// The single game-asset interface: an extracted bundle, or an empty store.
    pub assets: GameAssetStore,
}

impl AppState {
    pub fn new(app: &AppHandle) -> Result<Self, String> {
        ensure_user_data_dir().map_err(|error| format!("无法创建用户数据目录：{error}"))?;
        let settings_store = SettingsStore::default();
        let settings = settings_store.load();
        let assets = open_assets(app);
        let catalog = Arc::new(assets.ship_catalog());
        log::info!(
            target: "assets",
            "ship catalog: {} ships",
            catalog.len()
        );
        Ok(Self {
            settings: RwLock::new(settings),
            settings_store,
            watchlist: WatchListStore::default(),
            catalog,
            current: RwLock::new(None),
            loading: AtomicBool::new(false),
            auto_refresh: AtomicBool::new(true),
            assets,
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

    pub fn catalog_snapshot(&self) -> Arc<ShipCatalog> {
        self.catalog.clone()
    }

    pub fn current(&self) -> Option<BattlefieldDto> {
        self.current
            .read()
            .unwrap_or_else(|error| error.into_inner())
            .as_ref()
            .map(|(dto, _)| dto.clone())
    }

    pub fn current_phase(&self) -> Option<BattlePhase> {
        self.current
            .read()
            .unwrap_or_else(|error| error.into_inner())
            .as_ref()
            .map(|(_, phase)| *phase)
    }

    pub fn set_current(&self, dto: BattlefieldDto, phase: BattlePhase) {
        *self
            .current
            .write()
            .unwrap_or_else(|error| error.into_inner()) = Some((dto, phase));
    }

    pub fn auto_refresh(&self) -> bool {
        self.auto_refresh.load(Ordering::SeqCst)
    }

    pub fn set_auto_refresh(&self, enabled: bool) {
        self.auto_refresh.store(enabled, Ordering::SeqCst);
    }

    /// Serves one battle's assets from the extracted bundle. Without a bundle
    /// the DTO is empty; the app never synthesizes game assets.
    pub fn game_assets_snapshot(&self, request: GameAssetsRequest) -> GameAssetsDto {
        self.assets.snapshot(&request)
    }
}

fn open_assets(app: &AppHandle) -> GameAssetStore {
    let Some(directory) = assets::bundle_dir(app) else {
        log::warn!(
            target: "assets",
            "no game-asset bundle; run neoradar-asset-extractor (ship names fall back to #id)"
        );
        return GameAssetStore::unavailable();
    };
    match GameAssetStore::open(&directory) {
        Ok(store) => {
            log::info!(target: "assets", "game assets: {}", directory.display());
            store
        }
        Err(error) => {
            log::warn!(target: "assets", "game assets unusable: {error}");
            GameAssetStore::unavailable()
        }
    }
}
