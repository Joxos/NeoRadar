use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};

use neoradar_infrastructure::{
    GameAssets, GameAssetsDto, GameAssetsRequest, Settings, SettingsStore, ShipCatalog,
    WatchListStore, ensure_user_data_dir,
};

use crate::contracts::{BattlePhase, BattlefieldDto};

pub struct AppState {
    pub settings: RwLock<Settings>,
    pub settings_store: SettingsStore,
    pub watchlist: WatchListStore,
    pub catalog: RwLock<Arc<ShipCatalog>>,
    pub current: RwLock<Option<(BattlefieldDto, BattlePhase)>>,
    pub loading: AtomicBool,
    pub auto_refresh: AtomicBool,
    /// Lazily opened unpacker (game root it was opened from, unpacker).
    pub game_assets: Mutex<Option<(String, GameAssets)>>,
}

impl AppState {
    pub fn new() -> Result<Self, String> {
        ensure_user_data_dir().map_err(|error| format!("无法创建用户数据目录：{error}"))?;
        let settings_store = SettingsStore::default();
        let settings = settings_store.load();
        let catalog = load_catalog(&settings.game_path);
        Ok(Self {
            settings: RwLock::new(settings),
            settings_store,
            watchlist: WatchListStore::default(),
            catalog: RwLock::new(catalog),
            current: RwLock::new(None),
            loading: AtomicBool::new(false),
            auto_refresh: AtomicBool::new(true),
            game_assets: Mutex::new(None),
        })
    }

    pub fn settings(&self) -> Settings {
        self.settings
            .read()
            .unwrap_or_else(|error| error.into_inner())
            .clone()
    }

    pub fn replace_settings(&self, settings: Settings) {
        let game_path = settings.game_path.clone();
        *self
            .settings
            .write()
            .unwrap_or_else(|error| error.into_inner()) = settings;
        self.reload_catalog(&game_path);
    }

    /// Rebuild the ship catalog after the game path changes. A failure leaves
    /// an empty catalog so the app still loads battles with `#id` ship names.
    pub fn reload_catalog(&self, game_path: &str) {
        let catalog = load_catalog(game_path);
        *self
            .catalog
            .write()
            .unwrap_or_else(|error| error.into_inner()) = catalog;
    }

    /// Snapshot the current runtime catalog for a load.
    pub fn catalog_snapshot(&self) -> Arc<ShipCatalog> {
        self.catalog
            .read()
            .unwrap_or_else(|error| error.into_inner())
            .clone()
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

    /// Serves one battle's game assets from the cached unpacker. Failures
    /// degrade to an empty, unavailable DTO instead of synthesized art.
    pub fn game_assets_snapshot(&self, request: GameAssetsRequest) -> GameAssetsDto {
        let root = self.settings().game_path;
        let mut slot = self
            .game_assets
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        let stale = slot
            .as_ref()
            .map(|(opened, _)| opened != &root)
            .unwrap_or(true);
        if stale {
            if root.trim().is_empty() {
                return GameAssetsDto::default();
            }
            match GameAssets::open(std::path::Path::new(&root)) {
                Ok(assets) => *slot = Some((root, assets)),
                Err(error) => {
                    log::warn!(target: "assets", "game assets unavailable: {error}");
                    return GameAssetsDto::default();
                }
            }
        }
        slot.as_ref()
            .expect("unpacker just opened")
            .1
            .snapshot(&request)
    }
}

fn load_catalog(game_path: &str) -> Arc<ShipCatalog> {
    if game_path.trim().is_empty() {
        return Arc::new(ShipCatalog::empty());
    }
    match ShipCatalog::from_game(Path::new(game_path)) {
        Ok(catalog) => Arc::new(catalog),
        Err(error) => {
            log::warn!(target: "catalog", "ship catalog unavailable: {error}");
            Arc::new(ShipCatalog::empty())
        }
    }
}
