use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use neoradar_application::{AppError, BattleIntake, ProgressSink, StatsProvider};
use neoradar_infrastructure::{FileBattleSource, latest_arena_file, resolve_server};
use neoradar_providers::{
    FallbackStatsProvider, HttpTransport, ReqwestTransport, TransportOptions, VortexOptions,
    VortexProvider, WG_PUBLIC_APP_ID, WgOptions, WgPublicProvider,
};
use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::contracts::{BattlePhase, BattleProgressStage, BattlefieldDto};
use crate::state::AppState;

#[derive(Clone, Serialize)]
struct BattleStateEvent {
    phase: BattlePhase,
    message: Option<String>,
}

#[derive(Clone, Serialize)]
struct BattleProgressEvent {
    stage: BattleProgressStage,
    done: usize,
    total: usize,
    message: String,
}

pub async fn load_latest(
    app: &AppHandle,
    state: &Arc<AppState>,
) -> Result<Option<BattlefieldDto>, String> {
    let settings = state.settings();
    if settings.game_path.trim().is_empty() {
        return Err("请先在设置中填写游戏路径。".into());
    }
    let replay_dir = Path::new(&settings.game_path).join("replays");
    let Some((file, _)) = latest_arena_file(&replay_dir) else {
        return Ok(None);
    };
    load_path(app, state, file, BattlePhase::Ready, false)
        .await
        .map(Some)
}

/// Loads one battle file. `notify` is true only for watcher-driven auto loads;
/// manual commands return the DTO directly and must not also emit it.
pub async fn load_path(
    app: &AppHandle,
    state: &Arc<AppState>,
    path: PathBuf,
    phase: BattlePhase,
    notify: bool,
) -> Result<BattlefieldDto, String> {
    if state.loading.swap(true, Ordering::SeqCst) {
        return Err("正在加载上一场对局，请稍候。".into());
    }
    log::info!(target: "load", "loading {}", path.display());
    emit_state(app, BattlePhase::Loading, None);
    emit_progress(app, BattleProgressStage::Source, 0, 0, "正在读取战斗文件");

    let result = load_once(app, state, &path).await;
    state.loading.store(false, Ordering::SeqCst);

    match result {
        Ok(dto) => {
            log::info!(
                target: "load",
                "loaded {}v{} · {} · {}",
                dto.allies.len(),
                dto.enemies.len(),
                dto.map_name.as_deref().unwrap_or("unknown map"),
                dto.data_source
            );
            state.set_current(dto.clone(), phase);
            if notify {
                let _ = app.emit("battle:ready", &dto);
            }
            emit_progress(app, BattleProgressStage::Done, 0, 0, "战绩取回完成");
            emit_state(app, phase, None);
            Ok(dto)
        }
        Err(message) => {
            log::error!(target: "load", "{message}");
            emit_state(app, BattlePhase::Error, Some(message.clone()));
            Err(message)
        }
    }
}

async fn load_once(
    app: &AppHandle,
    state: &Arc<AppState>,
    path: &Path,
) -> Result<BattlefieldDto, String> {
    let settings = state.settings();
    let server = resolve_server(&settings.server, &settings.game_path).map_err(|_| {
        "无法自动识别服务器。请打开设置手动选择服务器，或确认游戏路径。".to_string()
    })?;

    let transport: Arc<dyn HttpTransport> = Arc::new(
        ReqwestTransport::new(&TransportOptions {
            proxy_url: settings.proxy_url.clone(),
            delay_ms: settings.request_delay_ms,
            max_attempts: settings.max_attempts,
            timeout: Duration::from_secs(20),
        })
        .map_err(|error| format!("无法创建 HTTP 客户端：{error}"))?,
    );

    let secondary_server = settings.secondary_server();
    let wg_options = WgOptions {
        app_id: WG_PUBLIC_APP_ID.to_string(),
        secondary_server,
    };
    let vortex_options = VortexOptions { secondary_server };
    let progress_app = app.clone();
    let progress: ProgressSink = Arc::new(move |done, total| {
        let message = if total > 0 {
            format!("正在取回战绩 {done}/{total}")
        } else {
            "正在取回战绩".to_string()
        };
        emit_progress(
            &progress_app,
            BattleProgressStage::Stats,
            done,
            total,
            &message,
        );
    });

    let api_type = settings.api_type.to_ascii_lowercase();
    let (provider, label): (Box<dyn StatsProvider>, &'static str) = match api_type.as_str() {
        "vortex" => (
            Box::new(
                VortexProvider::new(transport.clone(), vortex_options)
                    .with_progress(progress.clone()),
            ),
            "Vortex",
        ),
        "wg" if !server.is_vortex_required() => (
            Box::new(
                WgPublicProvider::new(transport.clone(), wg_options)
                    .with_progress(progress.clone()),
            ),
            "WG Public",
        ),
        "wg" => (
            Box::new(
                VortexProvider::new(transport.clone(), vortex_options)
                    .with_progress(progress.clone()),
            ),
            "Vortex",
        ),
        _ if server.is_vortex_required() => (
            Box::new(
                VortexProvider::new(transport.clone(), vortex_options)
                    .with_progress(progress.clone()),
            ),
            "Vortex",
        ),
        _ => (
            Box::new(FallbackStatsProvider::new(
                WgPublicProvider::new(transport.clone(), wg_options)
                    .with_progress(progress.clone()),
                VortexProvider::new(transport, vortex_options).with_progress(progress.clone()),
            )),
            "WG Public",
        ),
    };

    let source = FileBattleSource::new(server, state.catalog.clone(), settings.ship_language());
    log::info!(target: "provider", "using {label} · server={}", server.code());
    let intake = BattleIntake::new(source, provider).with_watchlist(state.watchlist.clone());

    let battlefield = intake.load(path).await.map_err(map_app_error)?;
    Ok(BattlefieldDto::from_battlefield(&battlefield, label))
}

fn map_app_error(error: AppError) -> String {
    match error {
        AppError::Source(message) => format!("无法读取战斗文件：{message}"),
        AppError::Format(message) => format!("战斗文件格式无效或尚未写完：{message}"),
        AppError::Stats(message) => format!("获取战绩失败：{message}"),
    }
}

fn emit_state(app: &AppHandle, phase: BattlePhase, message: Option<String>) {
    let _ = app.emit("battle:state", BattleStateEvent { phase, message });
}

fn emit_progress(
    app: &AppHandle,
    stage: BattleProgressStage,
    done: usize,
    total: usize,
    message: &str,
) {
    let _ = app.emit(
        "battle:progress",
        BattleProgressEvent {
            stage,
            done,
            total,
            message: message.to_string(),
        },
    );
}
