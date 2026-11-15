use std::sync::Arc;

use neoradar_domain::{Server, WatchStatus};
use neoradar_infrastructure::{
    GameDataReport, Settings, read_battle_results, scan_game_data as scan_install_data,
};
use tauri::{AppHandle, Emitter, State};

use crate::contracts::{AppInfoDto, BattleResultsDto, BattlefieldDto};
use crate::orchestrator;
use crate::state::AppState;

#[tauri::command]
pub fn get_settings(state: State<'_, Arc<AppState>>) -> Settings {
    state.settings()
}

#[tauri::command]
pub fn save_settings(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    settings: Settings,
) -> Result<Settings, String> {
    settings.validate()?;
    state
        .settings_store
        .save(&settings)
        .map_err(|error| format!("保存设置失败：{error}"))?;
    state.replace_settings(settings.clone());
    let _ = app.emit(
        "toast",
        serde_json::json!({ "level": "info", "message": "设置已保存" }),
    );
    Ok(settings)
}

#[tauri::command]
pub fn get_current_battle(state: State<'_, Arc<AppState>>) -> Option<BattlefieldDto> {
    state.current()
}

#[tauri::command]
pub async fn refresh_battle(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> Result<BattlefieldDto, String> {
    let state = state.inner().clone();
    orchestrator::load_latest(&app, &state).await
}

#[tauri::command]
pub async fn load_battle(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    path: String,
) -> Result<BattlefieldDto, String> {
    let state = state.inner().clone();
    orchestrator::load_path(&app, &state, path.into()).await
}

#[tauri::command]
pub async fn load_sample_battle() -> Result<BattlefieldDto, String> {
    use std::path::Path;

    use neoradar_application::BattleIntake;
    use neoradar_infrastructure::{SampleBattleSource, SampleStatsProvider};

    let stats = SampleStatsProvider::new().map_err(|error| error.to_string())?;
    let intake = BattleIntake::new(SampleBattleSource, stats, "Fixture");
    let loaded = intake
        .load(Path::new("sample://battle"))
        .await
        .map_err(|error| error.to_string())?;
    Ok(BattlefieldDto::from_loaded(&loaded, "Fixture"))
}

#[tauri::command]
pub fn set_watch_status(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    account_id: Option<i64>,
    server: String,
    status: String,
) -> Result<BattlefieldDto, String> {
    let account_id = account_id.ok_or_else(|| "该玩家没有账号 ID（可能是机器人）".to_string())?;
    let server = Server::from_realm(&server).ok_or_else(|| "未知服务器".to_string())?;
    let status = WatchStatus::from_code(&status).ok_or_else(|| "未知关注状态".to_string())?;

    state
        .watchlist
        .set(server, account_id, status)
        .map_err(|error| format!("保存关注名单失败：{error}"))?;

    let mut current = state
        .current
        .write()
        .unwrap_or_else(|error| error.into_inner());
    let Some(dto) = current.as_mut() else {
        return Err("当前没有已加载的对局".into());
    };

    for player in dto.allies.iter_mut().chain(dto.enemies.iter_mut()) {
        if player.account_id == Some(account_id) && player.server == server.code() {
            player.watch_status = status.code().to_string();
        }
    }
    let updated = dto.clone();
    drop(current);

    let _ = app.emit(
        "toast",
        serde_json::json!({ "level": "info", "message": format!("已标记为{}", status.label_zh()) }),
    );
    Ok(updated)
}

#[tauri::command]
pub async fn load_battle_results(
    state: State<'_, Arc<AppState>>,
    replay_path: String,
) -> Result<BattleResultsDto, String> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let results = read_battle_results(std::path::Path::new(&replay_path))
            .map_err(|error| error.to_string())?;
        let current = state.current();
        let language = state.settings().ship_language();
        Ok(BattleResultsDto::from_results(
            results,
            current.as_ref(),
            &state.catalog,
            language,
        ))
    })
    .await
    .map_err(|error| format!("结算解析任务失败：{error}"))?
}

#[tauri::command]
pub async fn scan_game_data(state: State<'_, Arc<AppState>>) -> Result<GameDataReport, String> {
    let game_path = state.settings().game_path;
    if game_path.trim().is_empty() {
        return Err("请先在设置中填写游戏路径。".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        scan_install_data(std::path::Path::new(&game_path)).map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| format!("游戏数据扫描任务失败：{error}"))?
}

#[tauri::command]
pub fn copy_text(text: String) -> Result<(), String> {
    let mut clipboard =
        arboard::Clipboard::new().map_err(|error| format!("剪贴板不可用：{error}"))?;
    clipboard
        .set_text(text)
        .map_err(|error| format!("复制失败：{error}"))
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
