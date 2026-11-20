//! Statistics provider that tries a primary source, then a fallback.
//!
//! Used by `auto` mode: WG Public is preferred, but a WG outage can still be
//! covered by Vortex. The input battle is cloned for the fallback attempt.

use async_trait::async_trait;

use neoradar_application::{AppError, StatsProvider};
use neoradar_domain::Battle;

/// Auto mode: prefer WG Public, but survive a WG outage by trying Vortex once.
pub struct FallbackStatsProvider {
    primary: Box<dyn StatsProvider>,
    fallback: Box<dyn StatsProvider>,
}

impl FallbackStatsProvider {
    /// Wrap a primary and fallback provider.
    pub fn new(
        primary: impl StatsProvider + 'static,
        fallback: impl StatsProvider + 'static,
    ) -> Self {
        Self {
            primary: Box::new(primary),
            fallback: Box::new(fallback),
        }
    }
}

#[async_trait]
impl StatsProvider for FallbackStatsProvider {
    async fn enrich(&self, battle: Battle) -> Result<Battle, AppError> {
        match self.primary.enrich(battle.clone()).await {
            Ok(result) => Ok(result),
            Err(primary_error) => {
                log::warn!(
                    target: "provider",
                    "primary source failed ({primary_error}); trying fallback"
                );
                self.fallback.enrich(battle).await.map_err(|fallback_error| {
                    AppError::Stats(format!(
                        "primary source failed: {primary_error}; fallback source failed: {fallback_error}"
                    ))
                })
            }
        }
    }
}
