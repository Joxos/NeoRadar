use std::path::Path;

use async_trait::async_trait;
use neoradar_application::{AppError, BattleSource};
use neoradar_domain::{Battle, Server};

use crate::arena::{ArenaError, battle_from_arena, read_arena_info};

pub struct FileBattleSource {
    pub server: Server,
}

impl FileBattleSource {
    pub fn new(server: Server) -> Self {
        Self { server }
    }
}

#[async_trait]
impl BattleSource for FileBattleSource {
    async fn read(&self, path: &Path) -> Result<Battle, AppError> {
        let arena = read_arena_info(path).map_err(to_app_error)?;
        Ok(battle_from_arena(arena, self.server))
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
