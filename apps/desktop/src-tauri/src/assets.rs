//! Resolves the extracted game-asset bundle for the running app.
//!
//! `neoradar-asset-extractor` is the only producer; this is the only place that
//! decides where the bundle lives. Resolution order:
//!
//! 1. `NEORADAR_GAME_ASSETS` — explicit override (tests, custom layouts);
//! 2. the bundled Tauri resource `game-assets/` — installed build;
//! 3. `<src-tauri>/../game-assets` — workspace dev build.
//!
//! A missing bundle is not an error: the store degrades to empty data.

use std::path::PathBuf;

use tauri::{AppHandle, Manager};

pub fn bundle_dir(app: &AppHandle) -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(directory) = std::env::var_os("NEORADAR_GAME_ASSETS") {
        candidates.push(PathBuf::from(directory));
    }
    if let Ok(resource) = app.path().resource_dir() {
        candidates.push(resource.join("game-assets"));
    }
    if cfg!(debug_assertions) {
        candidates.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../game-assets"));
    }
    candidates
        .into_iter()
        .find(|directory| directory.join("manifest.json").is_file())
}
