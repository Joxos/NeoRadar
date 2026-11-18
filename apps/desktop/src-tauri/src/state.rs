use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, RwLock};

use neoradar_infrastructure::{
    GameAssets, GameAssetsDto, GameAssetsRequest, Settings, SettingsStore, ShipCatalog,
    WatchListStore, ensure_user_data_dir,
};

use crate::contracts::BattlefieldDto;

pub struct AppState {
    pub settings: RwLock<Settings>,
    pub settings_store: SettingsStore,
    pub watchlist: WatchListStore,
    pub catalog: Arc<ShipCatalog>,
    pub current: RwLock<Option<BattlefieldDto>>,
    pub loading: AtomicBool,
    /// Lazily opened unpacker (game root it was opened from, unpacker).
    pub game_assets: Mutex<Option<(String, GameAssets)>>,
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
                return GameAssetsDto {
                    note: Some("未设置游戏目录，游戏内资产不可用。".to_string()),
                    ..GameAssetsDto::default()
                };
            }
            match GameAssets::open(std::path::Path::new(&root)) {
                Ok(assets) => *slot = Some((root, assets)),
                Err(error) => {
                    return GameAssetsDto {
                        note: Some(format!("游戏内资产不可用：{error}")),
                        ..GameAssetsDto::default()
                    };
                }
            }
        }
        slot.as_ref()
            .expect("unpacker just opened")
            .1
            .snapshot(&request)
    }
}
