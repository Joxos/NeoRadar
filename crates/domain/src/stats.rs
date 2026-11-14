use serde::{Deserialize, Serialize};

/// A statistic that can be known, hidden by the player, or unavailable because
/// a data source failed. Replaces the old `-1` sentinel.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "state", content = "value", rename_all = "camelCase")]
pub enum StatValue<T> {
    Known(T),
    Hidden,
    Unavailable,
}

// Implemented manually so `T` does not need to implement `Default`.
#[allow(clippy::derivable_impls)]
impl<T> Default for StatValue<T> {
    fn default() -> Self {
        Self::Unavailable
    }
}

impl<T> StatValue<T> {
    pub fn known(self) -> Option<T> {
        match self {
            Self::Known(value) => Some(value),
            Self::Hidden | Self::Unavailable => None,
        }
    }

    pub fn is_known(&self) -> bool {
        matches!(self, Self::Known(_))
    }

    pub fn map<U>(self, map: impl FnOnce(T) -> U) -> StatValue<U> {
        match self {
            Self::Known(value) => StatValue::Known(map(value)),
            Self::Hidden => StatValue::Hidden,
            Self::Unavailable => StatValue::Unavailable,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountStats {
    pub battles: StatValue<f64>,
    pub winrate: StatValue<f64>,
    pub avg_exp: StatValue<f64>,
    pub avg_dmg: StatValue<f64>,
}

impl AccountStats {
    pub fn hidden() -> Self {
        Self {
            battles: StatValue::Hidden,
            winrate: StatValue::Hidden,
            avg_exp: StatValue::Hidden,
            avg_dmg: StatValue::Hidden,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShipStats {
    pub battles: StatValue<f64>,
    pub winrate: StatValue<f64>,
    pub avg_dmg: StatValue<f64>,
}

impl ShipStats {
    pub fn hidden() -> Self {
        Self {
            battles: StatValue::Hidden,
            winrate: StatValue::Hidden,
            avg_dmg: StatValue::Hidden,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerStats {
    pub account: AccountStats,
    pub ship: ShipStats,
    pub solo_winrate: StatValue<f64>,
    pub div2_winrate: StatValue<f64>,
    pub div3_winrate: StatValue<f64>,
    pub weighted_winrate: StatValue<f64>,
}

impl PlayerStats {
    pub fn unavailable() -> Self {
        Self::default()
    }

    pub fn hidden() -> Self {
        Self {
            account: AccountStats::hidden(),
            ship: ShipStats::hidden(),
            solo_winrate: StatValue::Hidden,
            div2_winrate: StatValue::Hidden,
            div3_winrate: StatValue::Hidden,
            weighted_winrate: StatValue::Hidden,
        }
    }
}

/// Defaults mirror the old ApeRadar settings: solo/div2/div3 weights 5/2/1 and
/// a ship contribution that reaches 20% at 60 battles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeightingConfig {
    pub account_solo_weight: f64,
    pub account_div2_weight: f64,
    pub account_div3_weight: f64,
    pub ship_max_weight_percent: f64,
    pub ship_battles_at_max_weight: f64,
}

impl Default for WeightingConfig {
    fn default() -> Self {
        Self {
            account_solo_weight: 5.0,
            account_div2_weight: 2.0,
            account_div3_weight: 1.0,
            ship_max_weight_percent: 20.0,
            ship_battles_at_max_weight: 60.0,
        }
    }
}

/// Blend account winrate (split by division size) with the current ship winrate.
///
/// Each tuple is `(winrate, battles)`. Returns `None` when the account has no
/// battles at all, so callers render `—` instead of `NaN`.
pub fn weighted_winrate(
    config: &WeightingConfig,
    solo: (f64, f64),
    div2: (f64, f64),
    div3: (f64, f64),
    ship: (f64, f64),
) -> Option<f64> {
    let (solo_wr, solo_battles) = solo;
    let (div2_wr, div2_battles) = div2;
    let (div3_wr, div3_battles) = div3;

    let solo_weight = solo_battles.max(0.0) * config.account_solo_weight;
    let div2_weight = div2_battles.max(0.0) * config.account_div2_weight;
    let div3_weight = div3_battles.max(0.0) * config.account_div3_weight;
    let account_total = solo_weight + div2_weight + div3_weight;
    if account_total <= f64::EPSILON {
        return None;
    }

    let account_winrate =
        (solo_wr * solo_weight + div2_wr * div2_weight + div3_wr * div3_weight) / account_total;

    let (ship_wr, ship_battles) = ship;
    let ship_weight = if config.ship_battles_at_max_weight <= 0.0 {
        0.0
    } else if ship_battles >= config.ship_battles_at_max_weight {
        config.ship_max_weight_percent / 100.0
    } else {
        (config.ship_max_weight_percent * ship_battles.max(0.0) / config.ship_battles_at_max_weight)
            / 100.0
    };

    Some(account_winrate * (1.0 - ship_weight) + ship_wr * ship_weight)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < 1e-9,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn account_winrate_is_weighted_by_division_battles() {
        let config = WeightingConfig::default();
        let value = weighted_winrate(
            &config,
            (0.50, 100.0),
            (0.60, 100.0),
            (0.70, 100.0),
            (0.80, 0.0),
        )
        .unwrap();
        assert_close(value, 0.55);
    }

    #[test]
    fn ship_weight_scales_until_the_cap() {
        let config = WeightingConfig::default();
        let half = weighted_winrate(
            &config,
            (0.50, 100.0),
            (0.60, 100.0),
            (0.70, 100.0),
            (0.80, 30.0),
        )
        .unwrap();
        assert_close(half, 0.575);

        let capped = weighted_winrate(
            &config,
            (0.50, 100.0),
            (0.60, 100.0),
            (0.70, 100.0),
            (0.80, 60.0),
        )
        .unwrap();
        assert_close(capped, 0.60);
    }

    #[test]
    fn no_account_battles_returns_none() {
        let config = WeightingConfig::default();
        assert_eq!(
            weighted_winrate(&config, (0.5, 0.0), (0.0, 0.0), (0.0, 0.0), (0.8, 50.0)),
            None
        );
    }

    #[test]
    fn a_zero_threshold_does_not_divide_by_zero() {
        let config = WeightingConfig {
            ship_battles_at_max_weight: 0.0,
            ..WeightingConfig::default()
        };
        let value =
            weighted_winrate(&config, (0.50, 10.0), (0.0, 0.0), (0.0, 0.0), (0.80, 10.0)).unwrap();
        assert_close(value, 0.50);
    }

    #[test]
    fn hidden_values_are_not_known() {
        assert_eq!(StatValue::<f64>::Hidden.known(), None);
        assert_eq!(StatValue::Known(1.0).known(), Some(1.0));
        assert!(!StatValue::<f64>::Unavailable.is_known());
    }
}
