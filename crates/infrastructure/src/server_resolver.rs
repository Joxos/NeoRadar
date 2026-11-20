//! Resolve the active game region from settings or the client log.
//!
//! An explicit setting always wins. `auto` reads the last `Selected realm:`
//! line from `profile/clientrunner.log`, matching the original ApeRadar.

use std::fs::OpenOptions;
use std::io::Read;
use std::path::Path;

use neoradar_domain::Server;
use thiserror::Error;

/// Errors from explicit or automatic server selection.
#[derive(Debug, Error)]
pub enum ServerResolveError {
    #[error("server auto detection failed; select a server in settings")]
    AutoDetectionFailed,
    #[error("configured server is invalid: {0}")]
    InvalidConfigured(String),
}

/// Mirrors the old ApeRadar behavior: an explicit server wins; `auto` reads
/// `profile/clientrunner.log` and takes the last `Selected realm:` value.
pub fn resolve_server(configured: &str, game_path: &str) -> Result<Server, ServerResolveError> {
    if !configured.eq_ignore_ascii_case("auto") {
        return Server::from_realm(configured)
            .ok_or_else(|| ServerResolveError::InvalidConfigured(configured.to_string()));
    }

    if game_path.trim().is_empty() {
        return Err(ServerResolveError::AutoDetectionFailed);
    }

    let log_path = Path::new(game_path)
        .join("profile")
        .join("clientrunner.log");
    let text = read_shared(&log_path).map_err(|_| ServerResolveError::AutoDetectionFailed)?;
    let realm = text
        .rsplit_once("Selected realm:")
        .and_then(|(_, tail)| tail.lines().next())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or(ServerResolveError::AutoDetectionFailed)?;

    Server::from_realm(realm).ok_or(ServerResolveError::AutoDetectionFailed)
}

fn read_shared(path: &Path) -> std::io::Result<String> {
    let mut options = OpenOptions::new();
    options.read(true);

    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(0x0000_0007);
    }

    let mut file = options.open(path)?;
    let mut text = String::new();
    file.read_to_string(&mut text)?;
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_server_wins() {
        assert_eq!(resolve_server("ASIA", "").unwrap(), Server::Asia);
        assert!(matches!(
            resolve_server("moon", ""),
            Err(ServerResolveError::InvalidConfigured(_))
        ));
    }

    #[test]
    fn auto_detection_uses_the_last_selected_realm_line() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(directory.path().join("profile")).unwrap();
        std::fs::write(
            directory.path().join("profile").join("clientrunner.log"),
            "noise\nSelected realm: eu\nmore noise\nSelected realm: asia\n",
        )
        .unwrap();

        let server = resolve_server("auto", directory.path().to_str().unwrap()).unwrap();
        assert_eq!(server, Server::Asia);
    }

    #[test]
    fn auto_detection_fails_without_a_log() {
        let directory = tempfile::tempdir().unwrap();
        assert!(matches!(
            resolve_server("auto", directory.path().to_str().unwrap()),
            Err(ServerResolveError::AutoDetectionFailed)
        ));
    }
}
