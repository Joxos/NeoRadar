use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use neoradar_infrastructure::{latest_arena_file, latest_completed_replay};
use tauri::{AppHandle, Emitter};

use crate::contracts::BattlePhase;
use crate::orchestrator;
use crate::state::AppState;

/// The game writes the completed replay incrementally, so a fresh file can
/// still be half-written when it first appears. Wait until its mtime and size
/// stop changing before anyone reads the settlement payload out of it.
async fn wait_until_stable(path: &Path) -> Option<(SystemTime, u64)> {
    let stat = |path: &Path| {
        let meta = std::fs::metadata(path).ok()?;
        Some((meta.modified().ok()?, meta.len()))
    };
    let mut previous = stat(path);
    for _ in 0..20 {
        tokio::time::sleep(Duration::from_millis(500)).await;
        let current = stat(path);
        if current == previous {
            return current;
        }
        previous = current;
    }
    previous
}

/// Poll the replay directory for a newer tempArenaInfo.json. A short debounce
/// keeps the game's write-then-replace sequence from being parsed half-written.
/// We deliberately use polling instead of a native watcher here: it survives
/// directory replacement, network shares, and game restarts without extra state.
pub async fn run(app: AppHandle, state: Arc<AppState>) {
    let mut interval = tokio::time::interval(Duration::from_millis(1500));
    let mut last_directory: Option<std::path::PathBuf> = None;
    let mut last_modified: Option<SystemTime> = None;
    let mut last_completed_replay: Option<SystemTime> = None;

    loop {
        interval.tick().await;
        let settings = state.settings();
        if settings.game_path.trim().is_empty() {
            last_directory = None;
            last_modified = None;
            last_completed_replay = None;
            continue;
        }

        let replay_directory = Path::new(&settings.game_path).join("replays");
        if last_directory.as_deref() != Some(replay_directory.as_path()) {
            last_directory = Some(replay_directory.clone());
            last_modified = None;
            last_completed_replay = None;
        }

        if !state.auto_refresh() {
            // Keep the baselines current while paused, so re-enabling the
            // switch does not immediately announce old files.
            last_completed_replay =
                latest_completed_replay(&replay_directory).map(|(_, modified)| modified);
            last_modified = latest_arena_file(&replay_directory).map(|(_, modified)| modified);
            continue;
        }

        // A completed replay is written when the battle ends. Announce it once,
        // but only when a battle is actually loaded; the first scan just seeds
        // the baseline so old replays are not announced at startup.
        if let Some((path, modified)) = latest_completed_replay(&replay_directory) {
            match last_completed_replay {
                None => last_completed_replay = Some(modified),
                Some(previous) if modified > previous => {
                    if state.current().is_some() {
                        let stable = wait_until_stable(&path).await;
                        last_completed_replay =
                            Some(stable.map(|(modified, _)| modified).unwrap_or(modified));
                        log::info!(target: "watch", "completed replay: {}", path.display());
                        let _ = app.emit(
                            "battle:ended",
                            serde_json::json!({
                                "replayPath": path.to_string_lossy(),
                            }),
                        );
                    } else {
                        last_completed_replay = Some(modified);
                    }
                }
                _ => {}
            }
        }

        let Some((file, modified)) = latest_arena_file(&replay_directory) else {
            continue;
        };
        if last_modified.is_some_and(|previous| modified <= previous) {
            continue;
        }

        // Do not replay yesterday's battle when the app starts cold; only
        // auto-load a battle file that was written recently. Manual refresh and
        // "打开回放" still load any file.
        if last_modified.is_none() {
            if let Ok(age) = modified.elapsed() {
                if age > Duration::from_secs(600) {
                    last_modified = Some(modified);
                    continue;
                }
            }
        }

        tokio::time::sleep(Duration::from_millis(300)).await;
        last_modified = Some(modified);
        log::info!(target: "watch", "new arena file: {}", file.display());
        let _ = orchestrator::load_path(&app, &state, file, BattlePhase::Ready, true).await;
    }
}
