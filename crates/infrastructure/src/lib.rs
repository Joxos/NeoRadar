//! Local/Windows adapters for NeoRadar.
//!
//! This crate owns everything that touches the machine: replay and
//! `tempArenaInfo.json` parsing, the game-asset bundle interface
//! ([`GameAssetStore`]), settings/watch-list persistence, user-data paths and
//! server auto-detection. Unpacking the game install is not part of the app:
//! `apps/asset-extractor` writes the bundle and this crate only reads it. It implements
//! application ports such as [`neoradar_application::BattleSource`] but does
//! not decide which remote statistics provider to use or how to render a
//! battle.

pub mod arena;
pub mod file_source;
pub mod game_assets;
pub mod paths;
pub mod replay_results;
pub mod server_resolver;
pub mod settings;
pub mod ship_catalog;
pub mod watchlist;

pub use arena::{
    ArenaError, ArenaInfo, battle_from_arena, latest_arena_file, latest_completed_replay,
    parse_arena_info, read_arena_info,
};
pub use file_source::FileBattleSource;
pub use game_assets::{
    GameAsset, GameAssetStore, GameAssetsDto, GameAssetsError, GameAssetsRequest, MoeAssetRequest,
};
pub use neoradar_game_assets::{AssetBundle, BundleError, BundleManifest};
pub use paths::{ensure_user_data_dir, settings_file, user_data_dir, watchlist_file};
pub use replay_results::{
    AirstrikeReport, BatteryReport, BattleAchievement, BattleEconomy, BattleResultPlayer,
    BattleResults, BonusLine, CounterReport, DamageLine, EconomyColumn, EconomySummary,
    ExpenseLine, InteractionReport, KillerReport, ReceivedReport, ReplayResultsError, RibbonCount,
    SelfReport, WeaponReport, read_battle_results,
};
pub use server_resolver::{ServerResolveError, resolve_server};
pub use settings::{Settings, SettingsError, SettingsStore};
pub use ship_catalog::{CatalogEntry, ShipCatalog};
pub use watchlist::{WatchListData, WatchListError, WatchListStore};
