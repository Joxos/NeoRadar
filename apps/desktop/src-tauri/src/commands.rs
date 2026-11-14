use std::path::Path;

use neoradar_application::BattleIntake;
use neoradar_domain::Server;
use neoradar_infrastructure::{
    FileBattleSource, SampleBattleSource, SampleStatsProvider, UnavailableStatsProvider,
};

use crate::contracts::{AppInfoDto, BattlefieldDto};

#[tauri::command]
pub async fn load_sample_battle() -> Result<BattlefieldDto, String> {
    let stats = SampleStatsProvider::new().map_err(|error| error.to_string())?;
    let intake = BattleIntake::new(SampleBattleSource, stats, "Fixture");
    let loaded = intake
        .load(Path::new("sample://battle"))
        .await
        .map_err(|error| error.to_string())?;
    Ok(BattlefieldDto::from_loaded(&loaded, "Fixture"))
}

#[tauri::command]
pub async fn load_battle(path: String) -> Result<BattlefieldDto, String> {
    // Server resolution from ClientRunner.log / settings is the next slice.
    let intake = BattleIntake::new(
        FileBattleSource::new(Server::Asia),
        UnavailableStatsProvider,
        "Unavailable",
    );
    let loaded = intake
        .load(Path::new(&path))
        .await
        .map_err(|error| error.to_string())?;
    Ok(BattlefieldDto::from_loaded(&loaded, "Unavailable"))
}

#[tauri::command]
pub fn app_info() -> AppInfoDto {
    AppInfoDto {
        version: env!("CARGO_PKG_VERSION").to_string(),
        product_name: "NeoApeRadar".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn sample_command_returns_two_full_teams() {
        let dto = load_sample_battle().await.expect("sample command");
        assert_eq!(dto.allies.len(), 12);
        assert_eq!(dto.enemies.len(), 12);
        assert!(dto.output_text.contains("数据来源：Fixture"));
        assert_eq!(dto.ally_aggregate.valid_players, 11);
    }

    #[test]
    fn app_info_reports_the_crate_version() {
        let info = app_info();
        assert_eq!(info.product_name, "NeoApeRadar");
        assert!(!info.version.is_empty());
    }
}
