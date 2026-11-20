//! Per-server watch-list persistence and application.
//!
//! The on-disk shape is `server -> account id -> status`. Every mutation writes
//! through a temporary file and rename; [`WatchListStore`] can be shared across
//! tasks via its internal `RwLock`.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};

use neoradar_application::WatchList;
use neoradar_domain::{Battle, Server, WatchStatus};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::paths::watchlist_file;

/// On-disk watch-list shape: server code → account id → status code.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct WatchListData {
    /// server code -> account id -> watch status code.
    pub servers: BTreeMap<String, BTreeMap<String, String>>,
}

/// Errors from reading or writing `watchlist.json`.
#[derive(Debug, Error)]
pub enum WatchListError {
    #[error("watch list could not be read or written: {0}")]
    Io(#[from] std::io::Error),
    #[error("watch list is not valid JSON: {0}")]
    Json(#[from] serde_json::Error),
}

/// Thread-safe watch-list store implementing the application port.
#[derive(Clone)]
pub struct WatchListStore {
    path: PathBuf,
    data: Arc<RwLock<WatchListData>>,
}

impl Default for WatchListStore {
    fn default() -> Self {
        Self::load(watchlist_file())
    }
}

impl WatchListStore {
    /// Load the file if present; malformed data falls back to an empty list.
    pub fn load(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let data = std::fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str::<WatchListData>(&text).ok())
            .unwrap_or_default();
        Self {
            path,
            data: Arc::new(RwLock::new(data)),
        }
    }

    /// Set/clear one account's status and persist the whole document.
    pub fn set(
        &self,
        server: Server,
        account_id: i64,
        status: WatchStatus,
    ) -> Result<(), WatchListError> {
        let mut data = self.data.write().unwrap_or_else(|error| error.into_inner());
        let server_key = server.code().to_string();
        let id = account_id.to_string();

        if status == WatchStatus::None {
            if let Some(entries) = data.servers.get_mut(&server_key) {
                entries.remove(&id);
                if entries.is_empty() {
                    data.servers.remove(&server_key);
                }
            }
        } else {
            data.servers
                .entry(server_key)
                .or_default()
                .insert(id, status.code().to_string());
        }

        self.save(&data)
    }

    fn save(&self, data: &WatchListData) -> Result<(), WatchListError> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let text = serde_json::to_string_pretty(data)?;
        let temporary = self.path.with_extension("json.tmp");
        std::fs::write(&temporary, text)?;
        if let Err(error) = std::fs::rename(&temporary, &self.path) {
            if self.path.exists() {
                let _ = std::fs::remove_file(&self.path);
                if std::fs::rename(&temporary, &self.path).is_ok() {
                    return Ok(());
                }
            }
            let _ = std::fs::remove_file(&temporary);
            return Err(error.into());
        }
        Ok(())
    }
}

impl WatchList for WatchListStore {
    fn apply(&self, battle: &mut Battle) {
        let data = self.data.read().unwrap_or_else(|error| error.into_inner());
        for participant in &mut battle.participants {
            let Some(account_id) = participant.account_id else {
                continue;
            };
            let Some(entries) = data.servers.get(participant.server.code()) else {
                continue;
            };
            let Some(value) = entries.get(&account_id.to_string()) else {
                continue;
            };
            if let Some(status) = WatchStatus::from_code(value) {
                participant.watch_status = status;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use neoradar_domain::{Participant, Relation, ShipInfo};

    fn participant(id: i64, server: Server) -> Participant {
        let mut participant = Participant::new(
            format!("player-{id}"),
            Relation::Ally,
            ShipInfo::unknown(1),
            server,
        );
        participant.account_id = Some(id);
        participant
    }

    #[test]
    fn persists_and_applies_status_by_server_and_account() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("watchlist.json");
        let store = WatchListStore::load(&path);
        store.set(Server::Asia, 42, WatchStatus::Positive).unwrap();
        store.set(Server::Eu, 42, WatchStatus::Cheater).unwrap();

        let mut battle = Battle {
            battle_type: "RandomBattle".into(),
            map_name: None,
            started_at: None,
            server: Server::Asia,
            participants: vec![participant(42, Server::Asia), participant(42, Server::Eu)],
        };
        store.apply(&mut battle);
        assert_eq!(battle.participants[0].watch_status, WatchStatus::Positive);
        assert_eq!(battle.participants[1].watch_status, WatchStatus::Cheater);

        let reloaded = WatchListStore::load(&path);
        let mut reloaded_battle = Battle {
            battle_type: "RandomBattle".into(),
            map_name: None,
            started_at: None,
            server: Server::Asia,
            participants: vec![participant(42, Server::Asia), participant(42, Server::Eu)],
        };
        reloaded.apply(&mut reloaded_battle);
        assert_eq!(
            reloaded_battle.participants[0].watch_status,
            WatchStatus::Positive
        );
        assert_eq!(
            reloaded_battle.participants[1].watch_status,
            WatchStatus::Cheater
        );
    }

    #[test]
    fn clearing_none_removes_the_entry() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("watchlist.json");
        let store = WatchListStore::load(&path);
        store.set(Server::Asia, 7, WatchStatus::Negative).unwrap();
        store.set(Server::Asia, 7, WatchStatus::None).unwrap();
        let data: WatchListData =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert!(data.servers.is_empty());
    }
}
