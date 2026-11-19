use std::path::PathBuf;

pub fn user_data_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    // Keep data away from the NSIS per-user install directory
    // (%LOCALAPPDATA%\NeoRadar), which the uninstaller removes.
    base.join("com.joxos.neoradar")
}

pub fn ensure_user_data_dir() -> std::io::Result<PathBuf> {
    let dir = user_data_dir();
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

pub fn settings_file() -> PathBuf {
    user_data_dir().join("settings.json")
}

pub fn watchlist_file() -> PathBuf {
    user_data_dir().join("watchlist.json")
}
