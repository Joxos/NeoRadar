//! `BattleSource` backed by the local replay directory.
//!
//! Reads the arena JSON, converts it to a domain battle, then replaces the
//! placeholder ship ids with entries from the bundled catalog.

use std::path::Path;
use std::sync::Arc;

use async_trait::async_trait;
use neoradar_application::{AppError, BattleSource};
use neoradar_domain::{Battle, Server, ShipNameLanguage};

use crate::arena::{ArenaError, battle_from_arena, read_arena_info};
use crate::ship_catalog::ShipCatalog;

/// Local file source used by the desktop shell.
pub struct FileBattleSource {
    pub server: Server,
    catalog: Arc<ShipCatalog>,
    language: ShipNameLanguage,
}

impl FileBattleSource {
    /// Create a source bound to one region, catalog and display language.
    pub fn new(server: Server, catalog: Arc<ShipCatalog>, language: ShipNameLanguage) -> Self {
        Self {
            server,
            catalog,
            language,
        }
    }
}

#[async_trait]
impl BattleSource for FileBattleSource {
    async fn read(&self, path: &Path) -> Result<Battle, AppError> {
        let arena = read_arena_info(path).map_err(to_app_error)?;
        let mut battle = battle_from_arena(arena, self.server);
        for participant in &mut battle.participants {
            if let Some(ship) = self.catalog.lookup(participant.ship.id, self.language) {
                participant.ship = ship;
            }
        }
        Ok(battle)
    }
}

pub(crate) fn to_app_error(error: ArenaError) -> AppError {
    match error {
        ArenaError::Io(source) => AppError::Source(source.to_string()),
        ArenaError::Json(source) => AppError::Format(source.to_string()),
        ArenaError::InvalidHeader => {
            AppError::Format("tempArenaInfo.json / .wowsreplay header is invalid".into())
        }
        ArenaError::TooLarge => AppError::Format("battle file is too large".into()),
    }
}
