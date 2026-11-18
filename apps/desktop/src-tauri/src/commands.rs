use std::sync::Arc;

use neoradar_domain::{Server, WatchStatus};
use neoradar_infrastructure::{GameAssetsDto, GameAssetsRequest, Settings, read_battle_results};
use tauri::{AppHandle, State};

use crate::contracts::{AppInfoDto, BattleResultsDto, BattlefieldDto};
use crate::orchestrator;
use crate::state::AppState;

#[tauri::command]
pub fn get_settings(state: State<'_, Arc<AppState>>) -> Settings {
    state.settings()
}

#[tauri::command]
pub fn save_settings(
    state: State<'_, Arc<AppState>>,
    settings: Settings,
) -> Result<Settings, String> {
    settings.validate()?;
    state
        .settings_store
        .save(&settings)
        .map_err(|error| format!("保存设置失败：{error}"))?;
    state.replace_settings(settings.clone());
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
) -> Result<Option<BattlefieldDto>, String> {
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

/// Real CN battle captured from the local 15.10 client, enriched by Vortex.
/// Regenerate with `cargo run -p neoradar --example generate_sample -- <replay>`.
const SAMPLE_BATTLE: &str = include_str!("../../public/sample-battle.json");
const SAMPLE_RESULTS: &str = include_str!("../../public/sample-results.json");

#[tauri::command]
pub fn load_sample_battle() -> Result<BattlefieldDto, String> {
    serde_json::from_str(SAMPLE_BATTLE).map_err(|error| format!("样例对局解析失败：{error}"))
}

/// The settlement of the checked-in sample, so the sample demo can settle too.
#[tauri::command]
pub fn load_sample_results() -> Result<BattleResultsDto, String> {
    serde_json::from_str(SAMPLE_RESULTS).map_err(|error| format!("样例结算解析失败：{error}"))
}

#[tauri::command]
pub fn set_watch_status(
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

    Ok(updated)
}

#[tauri::command]
pub async fn load_battle_results(
    state: State<'_, Arc<AppState>>,
    replay_path: String,
) -> Result<BattleResultsDto, String> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let results = match read_battle_results(std::path::Path::new(&replay_path)) {
            Ok(results) => results,
            Err(error) => {
                let message = error.to_string();
                log::error!(target: "results", "failed to read {replay_path}: {message}");
                return Err(message);
            }
        };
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
    .map_err(|error| {
        let message = format!("结算解析任务失败：{error}");
        log::error!(target: "results", "{message}");
        message
    })?
}

/// Unpacks the battle's game-owned assets (silhouettes, icons, names) from the
/// client install; see `neoradar_infrastructure::game_assets`.
#[tauri::command]
pub async fn load_game_assets(
    state: State<'_, Arc<AppState>>,
    request: GameAssetsRequest,
) -> Result<GameAssetsDto, String> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || state.game_assets_snapshot(request))
        .await
        .map_err(|error| format!("游戏资产加载任务失败：{error}"))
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
    async fn sample_command_returns_the_checked_in_real_battle() {
        let dto = load_sample_battle().expect("sample command");
        assert_eq!(dto.allies.len(), 12);
        assert_eq!(dto.enemies.len(), 12);
        assert!(dto.output_text.contains("数据来源：Vortex"));
        assert_eq!(dto.data_source, "Vortex");
        assert!(dto.allies.iter().any(|player| player.relation == "self"));
    }

    #[test]
    fn app_info_reports_the_crate_version() {
        let info = app_info();
        assert_eq!(info.product_name, "NeoApeRadar");
        assert!(!info.version.is_empty());
    }
}
