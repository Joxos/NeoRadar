use async_trait::async_trait;
use neoradar_application::{AppError, StatsProvider};
use neoradar_domain::Battle;

/// Files can be parsed without a network provider. This keeps the walking
/// skeleton useful offline and is the fallback when every source fails.
#[derive(Clone, Copy, Debug, Default)]
pub struct UnavailableStatsProvider;

#[async_trait]
impl StatsProvider for UnavailableStatsProvider {
    async fn enrich(&self, battle: Battle) -> Result<Battle, AppError> {
        Ok(battle)
    }
}
