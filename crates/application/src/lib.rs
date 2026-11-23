//! Application ports and the single battle-loading use case.
//!
//! The desktop shell wires concrete implementations of [`BattleSource`],
//! [`StatsProvider`] and optionally [`WatchList`] into [`BattleIntake`]. This
//! crate only knows the order of operations and the domain types; it never
//! performs IO itself.

use std::path::Path;
use std::sync::Arc;

use async_trait::async_trait;
use neoradar_domain::{Battle, Battlefield};
use thiserror::Error;

/// Optional progress callback shared by the statistics providers. `done`/`total`
/// count participants, so the shell can render a real progress bar instead of
/// guessing. The callback must stay cheap: providers call it after every player.
pub type ProgressSink = Arc<dyn Fn(usize, usize) + Send + Sync>;

/// Errors surfaced by the battle-loading pipeline.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("battle source failed: {0}")]
    Source(String),
    #[error("battle format is invalid: {0}")]
    Format(String),
    #[error("statistics provider failed: {0}")]
    Stats(String),
}

/// Port for reading a battle from a local file.
#[async_trait]
pub trait BattleSource: Send + Sync {
    async fn read(&self, path: &Path) -> Result<Battle, AppError>;
}

/// Port for enriching a battle with account/ship statistics.
#[async_trait]
pub trait StatsProvider: Send + Sync {
    async fn enrich(&self, battle: Battle) -> Result<Battle, AppError>;
}

#[async_trait]
impl<T: StatsProvider + ?Sized> StatsProvider for Box<T> {
    async fn enrich(&self, battle: Battle) -> Result<Battle, AppError> {
        self.as_ref().enrich(battle).await
    }
}

/// Port for applying persisted watch-list markers to a battle.
pub trait WatchList: Send + Sync {
    fn apply(&self, battle: &mut Battle);
}

/// The single load path: source -> stats enrichment -> battlefield.
/// The desktop shell only wires ports; it never computes any of this itself.
pub struct BattleIntake {
    source: Box<dyn BattleSource>,
    stats: Box<dyn StatsProvider>,
    watchlist: Option<Box<dyn WatchList>>,
}

impl BattleIntake {
    /// Wire the required source and statistics ports.
    pub fn new(source: impl BattleSource + 'static, stats: impl StatsProvider + 'static) -> Self {
        Self {
            source: Box::new(source),
            stats: Box::new(stats),
            watchlist: None,
        }
    }

    /// Attach the optional watch-list port.
    pub fn with_watchlist(mut self, watchlist: impl WatchList + 'static) -> Self {
        self.watchlist = Some(Box::new(watchlist));
        self
    }

    /// Run source → statistics → watch list → battlefield aggregation.
    pub async fn load(&self, path: &Path) -> Result<Battlefield, AppError> {
        let mut battle = self.source.read(path).await?;
        battle = self.stats.enrich(battle).await?;
        if let Some(watchlist) = &self.watchlist {
            watchlist.apply(&mut battle);
        }
        Ok(Battlefield::from_battle(battle))
    }
}

#[cfg(test)]
mod tests {
    use async_trait::async_trait;
    use neoradar_domain::{
        AccountStats, Battle, Participant, PlayerStats, Relation, Server, ShipClass, ShipInfo,
        StatValue,
    };

    use super::*;

    struct FixedSource {
        battle: Battle,
    }

    #[async_trait]
    impl BattleSource for FixedSource {
        async fn read(&self, _path: &Path) -> Result<Battle, AppError> {
            Ok(self.battle.clone())
        }
    }

    struct KnownStats;

    #[async_trait]
    impl StatsProvider for KnownStats {
        async fn enrich(&self, mut battle: Battle) -> Result<Battle, AppError> {
            for participant in &mut battle.participants {
                participant.stats = PlayerStats {
                    account: AccountStats {
                        battles: StatValue::Known(1000.0),
                        winrate: StatValue::Known(0.60),
                        ..AccountStats::default()
                    },
                    ..PlayerStats::default()
                };
            }
            Ok(battle)
        }
    }

    fn sample_battle() -> Battle {
        let ship = ShipInfo {
            id: 1,
            name: "Yamato".into(),
            class: ShipClass::Battleship,
            tier: 10,
            nation: "japan".into(),
        };
        Battle {
            battle_type: "RandomBattle".into(),
            map_name: Some("TestMap".into()),
            started_at: None,
            server: Server::Asia,
            participants: vec![
                Participant::new("ally", Relation::Ally, ship.clone(), Server::Asia),
                Participant::new("enemy", Relation::Enemy, ship, Server::Asia),
            ],
        }
    }

    #[tokio::test]
    async fn load_runs_source_enrichment_and_battlefield_aggregation() {
        let intake = BattleIntake::new(
            FixedSource {
                battle: sample_battle(),
            },
            KnownStats,
        );

        let battlefield = intake.load(Path::new("ignored")).await.unwrap();
        assert_eq!(battlefield.allies.len(), 1);
        assert_eq!(battlefield.enemies.len(), 1);
        assert_eq!(battlefield.ally_aggregate.avg_account_winrate, Some(0.60));
    }

    #[tokio::test]
    async fn source_errors_are_propagated() {
        struct FailingSource;

        #[async_trait]
        impl BattleSource for FailingSource {
            async fn read(&self, _path: &Path) -> Result<Battle, AppError> {
                Err(AppError::Format("bad file".into()))
            }
        }

        let intake = BattleIntake::new(FailingSource, KnownStats);
        let error = intake.load(Path::new("ignored")).await.unwrap_err();
        assert!(matches!(error, AppError::Format(_)));
    }
}
