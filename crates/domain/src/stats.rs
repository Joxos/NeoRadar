//! Statistics values and the account/ship breakdown.
//!
//! A value can be known, hidden by the player, or unavailable because a source
//! failed. Keeping that distinction in the domain prevents the UI from showing
//! a fabricated `0` for missing data.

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
    /// Return the value only when it is known; hidden/unavailable both yield
    /// `None` but remain distinguishable before this call.
    pub fn known(self) -> Option<T> {
        match self {
            Self::Known(value) => Some(value),
            Self::Hidden | Self::Unavailable => None,
        }
    }
}

/// Account-level battle statistics.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountStats {
    pub battles: StatValue<f64>,
    pub winrate: StatValue<f64>,
    pub avg_exp: StatValue<f64>,
    pub avg_dmg: StatValue<f64>,
}

impl AccountStats {
    /// Mark every account statistic as hidden by the player.
    pub fn hidden() -> Self {
        Self {
            battles: StatValue::Hidden,
            winrate: StatValue::Hidden,
            avg_exp: StatValue::Hidden,
            avg_dmg: StatValue::Hidden,
        }
    }
}

/// Statistics for the participant's specific ship.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShipStats {
    pub battles: StatValue<f64>,
    pub winrate: StatValue<f64>,
    pub avg_dmg: StatValue<f64>,
}

impl ShipStats {
    /// Mark every ship statistic as hidden by the player.
    pub fn hidden() -> Self {
        Self {
            battles: StatValue::Hidden,
            winrate: StatValue::Hidden,
            avg_dmg: StatValue::Hidden,
        }
    }
}

/// All statistics attached to one participant.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerStats {
    pub account: AccountStats,
    pub ship: ShipStats,
    pub solo_winrate: StatValue<f64>,
    pub div2_winrate: StatValue<f64>,
    pub div3_winrate: StatValue<f64>,
}

impl PlayerStats {
    /// No source has supplied statistics yet.
    pub fn unavailable() -> Self {
        Self::default()
    }

    /// The player explicitly hides their statistics.
    pub fn hidden() -> Self {
        Self {
            account: AccountStats::hidden(),
            ship: ShipStats::hidden(),
            solo_winrate: StatValue::Hidden,
            div2_winrate: StatValue::Hidden,
            div3_winrate: StatValue::Hidden,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_values_are_not_known() {
        assert_eq!(StatValue::<f64>::Hidden.known(), None);
        assert_eq!(StatValue::Known(1.0).known(), Some(1.0));
        assert_eq!(StatValue::<f64>::Unavailable.known(), None);
    }
}
