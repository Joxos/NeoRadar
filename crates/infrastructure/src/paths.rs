//! User-data path policy.
//!
//! Data lives under `%LOCALAPPDATA%\com.joxos.neoradar`, separate from the
//! NSIS install directory so uninstalling the app does not delete settings.

use std::path::PathBuf;

/// NeoRadar's per-user data directory (not the NSIS install directory).
pub fn user_data_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    // Keep data away from the NSIS per-user install directory
    // (%LOCALAPPDATA%\NeoRadar), which the uninstaller removes.
    base.join("com.joxos.neoradar")
}

/// Create the user-data directory if needed and return it.
pub fn ensure_user_data_dir() -> std::io::Result<PathBuf> {
    let dir = user_data_dir();
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Path of the persisted settings JSON.
pub fn settings_file() -> PathBuf {
    user_data_dir().join("settings.json")
}

/// Path of the persisted per-server watch list.
pub fn watchlist_file() -> PathBuf {
    user_data_dir().join("watchlist.json")
}
