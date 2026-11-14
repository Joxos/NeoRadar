use std::path::Path;

use async_trait::async_trait;
use neoradar_domain::{Battle, Battlefield, DEFAULT_TEMPLATE, Thresholds, render_output};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("battle source failed: {0}")]
    Source(String),
    #[error("battle format is invalid: {0}")]
    Format(String),
    #[error("statistics provider failed: {0}")]
    Stats(String),
}

#[async_trait]
pub trait BattleSource: Send + Sync {
    async fn read(&self, path: &Path) -> Result<Battle, AppError>;
}

#[async_trait]
pub trait StatsProvider: Send + Sync {
    async fn enrich(&self, battle: Battle) -> Result<Battle, AppError>;
}

#[derive(Debug)]
pub struct LoadedBattle {
    pub battlefield: Battlefield,
    pub output_text: String,
}

/// The single load path: source -> stats enrichment -> battlefield -> output text.
/// The desktop shell only wires ports; it never computes any of this itself.
pub struct BattleIntake {
    source: Box<dyn BattleSource>,
    stats: Box<dyn StatsProvider>,
    template: String,
    data_source: String,
    thresholds: Thresholds,
}

impl BattleIntake {
    pub fn new(
        source: impl BattleSource + 'static,
        stats: impl StatsProvider + 'static,
        data_source: impl Into<String>,
    ) -> Self {
        Self {
            source: Box::new(source),
            stats: Box::new(stats),
            template: DEFAULT_TEMPLATE.to_string(),
            data_source: data_source.into(),
            thresholds: Thresholds::default(),
        }
    }

    pub fn with_thresholds(mut self, thresholds: Thresholds) -> Self {
        self.thresholds = thresholds;
        self
    }

    pub fn with_template(mut self, template: impl Into<String>) -> Self {
        self.template = template.into();
        self
    }

    pub async fn load(&self, path: &Path) -> Result<LoadedBattle, AppError> {
        let battle = self.source.read(path).await?;
        let battle = self.stats.enrich(battle).await?;
        let battlefield = Battlefield::from_battle(battle);
        let output_text = render_output(
            &battlefield,
            &self.template,
            &self.data_source,
            &self.thresholds,
        );

        Ok(LoadedBattle {
            battlefield,
            output_text,
        })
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
                    weighted_winrate: StatValue::Known(0.60),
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
        };
        Battle {
            battle_type: "RandomBattle".into(),
            map_name: Some("断层线".into()),
            started_at: None,
            server: Server::Asia,
            participants: vec![
                Participant::new("ally", Relation::Ally, ship.clone(), Server::Asia),
                Participant::new("enemy", Relation::Enemy, ship, Server::Asia),
            ],
        }
    }

    #[tokio::test]
    async fn load_runs_source_enrichment_battlefield_and_output() {
        let intake = BattleIntake::new(
            FixedSource {
                battle: sample_battle(),
            },
            KnownStats,
            "Fixture",
        );

        let loaded = intake.load(Path::new("ignored")).await.unwrap();
        assert_eq!(loaded.battlefield.allies.len(), 1);
        assert_eq!(loaded.battlefield.enemies.len(), 1);
        assert!(loaded.output_text.contains("数据来源：Fixture"));
        assert!(loaded.output_text.contains("60.0%"));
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

        let intake = BattleIntake::new(FailingSource, KnownStats, "Fixture");
        let error = intake.load(Path::new("ignored")).await.unwrap_err();
        assert!(matches!(error, AppError::Format(_)));
    }
}
