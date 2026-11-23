mod assets;
mod commands;
mod contracts;
mod orchestrator;
mod state;
mod tray;
mod watcher;

use std::sync::Arc;

use tauri::Manager;

pub use contracts::{BattleResultsDto, BattlefieldDto};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Info)
                .max_file_size(5_000_000)
                .timezone_strategy(tauri_plugin_log::TimezoneStrategy::UseLocal)
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .invoke_handler(tauri::generate_handler![
            commands::get_settings,
            commands::save_settings,
            commands::get_current_battle,
            commands::get_current_phase,
            commands::refresh_battle,
            commands::get_auto_refresh,
            commands::set_auto_refresh,
            commands::load_battle,
            commands::set_watch_status,
            commands::load_battle_results,
            commands::load_game_assets,
            commands::copy_text,
            commands::app_info
        ])
        .setup(|app| {
            log::info!(target: "app", "NeoRadar {} starting", env!("CARGO_PKG_VERSION"));
            let state =
                Arc::new(state::AppState::new(app.handle()).map_err(std::io::Error::other)?);
            app.manage(state.clone());
            tauri::async_runtime::spawn(watcher::run(app.handle().clone(), state));
            tray::setup(app)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running NeoRadar");
}
