mod commands;
mod contracts;

pub use contracts::{AppInfoDto, BattlefieldDto};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::load_sample_battle,
            commands::load_battle,
            commands::app_info
        ])
        .run(tauri::generate_context!())
        .expect("error while running NeoApeRadar");
}
