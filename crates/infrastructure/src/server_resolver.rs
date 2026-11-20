//! Resolve the active game region from the client log.
//!
//! NeoRadar is single-server: `profile/clientrunner.log` supplies the last
//! `Selected realm:` value. There is no manual server or secondary-server
//! override; if the log is missing, the caller asks the user to start the game
//! and retry.

use std::fs::OpenOptions;
use std::io::Read;
use std::path::Path;

use neoradar_domain::Server;
use thiserror::Error;

/// Errors from automatic server selection.
#[derive(Debug, Error)]
pub enum ServerResolveError {
    #[error("server auto detection failed; start the game and retry")]
    AutoDetectionFailed,
}

/// Read `profile/clientrunner.log` and take the last `Selected realm:` value.
pub fn resolve_server(game_path: &str) -> Result<Server, ServerResolveError> {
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
    fn detects_the_last_selected_realm() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(directory.path().join("profile")).unwrap();
        std::fs::write(
            directory.path().join("profile").join("clientrunner.log"),
            "noise\nSelected realm: eu\nmore noise\nSelected realm: asia\n",
        )
        .unwrap();

        let server = resolve_server(directory.path().to_str().unwrap()).unwrap();
        assert_eq!(server, Server::Asia);
    }

    #[test]
    fn detection_fails_without_a_log() {
        let directory = tempfile::tempdir().unwrap();
        assert!(matches!(
            resolve_server(directory.path().to_str().unwrap()),
            Err(ServerResolveError::AutoDetectionFailed)
        ));
    }
}
