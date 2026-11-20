//! Team grouping, roster ordering and aggregate statistics.
//!
//! [`Battlefield`] is the presentation-ready counterpart of
//! [`crate::battle::Battle`]; the desktop UI should not re-sort or re-aggregate
//! participants on its own.

use std::cmp::Ordering;

use chrono::NaiveDateTime;

use crate::battle::{Battle, Participant, Server};

/// Average statistics for one team. Values are computed only from
/// [`crate::stats::StatValue::Known`] entries; all-unknown teams yield `None`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TeamAggregate {
    pub avg_account_winrate: Option<f64>,
    pub avg_ship_winrate: Option<f64>,
    pub avg_ship_dmg: Option<f64>,
}

/// A battle split into allied/enemy rosters and their aggregates.
///
/// This is the presentation-ready view; sorting and averaging have already been
/// applied and should not be redone by the UI.
#[derive(Clone, Debug)]
pub struct Battlefield {
    pub battle_type: String,
    pub map_name: Option<String>,
    pub started_at: Option<NaiveDateTime>,
    pub server: Server,
    pub allies: Vec<Participant>,
    pub enemies: Vec<Participant>,
    pub ally_aggregate: TeamAggregate,
    pub enemy_aggregate: TeamAggregate,
}

impl Battlefield {
    /// The roster order of the original ApeRadar (its default
    /// `SortPlayersByShipTypeAndShipTierAndWinrateDescending`): ship class
    /// (lexicographic WG type order), then tier descending, then account
    /// winrate descending. ApeRadar has no nation key; equal keys keep the
    /// original roster order because this is a stable sort.
    pub fn from_battle(battle: Battle) -> Self {
        let (mut allies, mut enemies): (Vec<_>, Vec<_>) = battle
            .participants
            .into_iter()
            .partition(|participant| participant.relation.is_ally());
        allies.sort_by(aperadar_order);
        enemies.sort_by(aperadar_order);

        let ally_aggregate = aggregate(&allies);
        let enemy_aggregate = aggregate(&enemies);

        Self {
            battle_type: battle.battle_type,
            map_name: battle.map_name,
            started_at: battle.started_at,
            server: battle.server,
            allies,
            enemies,
            ally_aggregate,
            enemy_aggregate,
        }
    }
}

/// Ship class ascending, tier descending, account winrate descending; players
/// with unknown statistics sort last inside their class.
fn aperadar_order(left: &Participant, right: &Participant) -> Ordering {
    fn winrate(participant: &Participant) -> f64 {
        participant
            .stats
            .account
            .winrate
            .known()
            .unwrap_or(f64::NEG_INFINITY)
    }

    left.ship
        .class
        .rank()
        .cmp(&right.ship.class.rank())
        .then(right.ship.tier.cmp(&left.ship.tier))
        .then(
            winrate(right)
                .partial_cmp(&winrate(left))
                .unwrap_or(Ordering::Equal),
        )
}

fn aggregate(team: &[Participant]) -> TeamAggregate {
    let mut account_winrates = Vec::new();
    let mut ship_winrates = Vec::new();
    let mut ship_damage = Vec::new();

    for participant in team {
        if let Some(value) = participant.stats.account.winrate.known() {
            account_winrates.push(value);
        }
        if let Some(value) = participant.stats.ship.winrate.known() {
            ship_winrates.push(value);
        }
        if let Some(value) = participant.stats.ship.avg_dmg.known() {
            ship_damage.push(value);
        }
    }

    TeamAggregate {
        avg_account_winrate: average(&account_winrates),
        avg_ship_winrate: average(&ship_winrates),
        avg_ship_dmg: average(&ship_damage),
    }
}

fn average(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        None
    } else {
        Some(values.iter().sum::<f64>() / values.len() as f64)
    }
}

#[cfg(test)]
mod tests {
    use crate::battle::{Relation, ShipClass, ShipInfo};
    use crate::stats::{AccountStats, PlayerStats, ShipStats, StatValue};

    use super::*;

    fn participant(
        name: &str,
        relation: Relation,
        class: ShipClass,
        tier: u8,
        winrate: Option<f64>,
    ) -> Participant {
        let mut participant = Participant::new(
            name,
            relation,
            ShipInfo {
                id: 1,
                name: format!("Ship{name}"),
                class,
                tier,
                nation: "japan".into(),
            },
            Server::Asia,
        );
        participant.stats = PlayerStats {
            account: AccountStats {
                battles: winrate.map_or(StatValue::Unavailable, |_| StatValue::Known(1000.0)),
                winrate: winrate.map_or(StatValue::Unavailable, StatValue::Known),
                ..AccountStats::default()
            },
            ship: ShipStats {
                battles: winrate.map_or(StatValue::Unavailable, |_| StatValue::Known(200.0)),
                winrate: winrate.map_or(StatValue::Unavailable, StatValue::Known),
                avg_dmg: winrate.map_or(StatValue::Unavailable, |_| StatValue::Known(50_000.0)),
            },
            ..PlayerStats::default()
        };
        participant
    }

    #[test]
    fn teams_follow_the_original_aperadar_order() {
        let battle = Battle {
            battle_type: "RandomBattle".into(),
            map_name: Some("Thunder".into()),
            started_at: None,
            server: Server::Asia,
            participants: vec![
                participant("dd", Relation::Ally, ShipClass::Destroyer, 10, Some(0.50)),
                participant("bb", Relation::Ally, ShipClass::Battleship, 10, Some(0.48)),
                participant("ca-top", Relation::Ally, ShipClass::Cruiser, 10, Some(0.60)),
                participant("ca-mid", Relation::Ally, ShipClass::Cruiser, 9, Some(0.55)),
                participant(
                    "enemy",
                    Relation::Enemy,
                    ShipClass::Battleship,
                    10,
                    Some(0.51),
                ),
            ],
        };

        let battlefield = Battlefield::from_battle(battle);
        let ally_names: Vec<_> = battlefield
            .allies
            .iter()
            .map(|participant| participant.name.as_str())
            .collect();
        // class (BB < CA < DD), then tier descending, then winrate descending
        assert_eq!(ally_names, vec!["bb", "ca-top", "ca-mid", "dd"]);
        assert_eq!(battlefield.enemies.len(), 1);
        assert_eq!(
            battlefield.ally_aggregate.avg_ship_winrate,
            Some((0.50 + 0.48 + 0.60 + 0.55) / 4.0)
        );
        assert_eq!(battlefield.ally_aggregate.avg_ship_dmg, Some(50_000.0));
    }

    #[test]
    fn same_class_and_tier_falls_back_to_winrate() {
        let battle = Battle {
            battle_type: "RandomBattle".into(),
            map_name: None,
            started_at: None,
            server: Server::Asia,
            participants: vec![
                participant("low", Relation::Ally, ShipClass::Cruiser, 10, Some(0.42)),
                participant("hidden", Relation::Ally, ShipClass::Cruiser, 10, None),
                participant("high", Relation::Ally, ShipClass::Cruiser, 10, Some(0.61)),
            ],
        };

        let battlefield = Battlefield::from_battle(battle);
        let ally_names: Vec<_> = battlefield
            .allies
            .iter()
            .map(|participant| participant.name.as_str())
            .collect();
        assert_eq!(ally_names, vec!["high", "low", "hidden"]);
    }

    #[test]
    fn equal_sort_keys_keep_the_roster_order() {
        let battle = Battle {
            battle_type: "RandomBattle".into(),
            map_name: None,
            started_at: None,
            server: Server::Asia,
            participants: vec![
                participant(
                    "second",
                    Relation::Ally,
                    ShipClass::Battleship,
                    10,
                    Some(0.50),
                ),
                participant(
                    "first",
                    Relation::Ally,
                    ShipClass::Battleship,
                    10,
                    Some(0.50),
                ),
                participant(
                    "third",
                    Relation::Ally,
                    ShipClass::Battleship,
                    10,
                    Some(0.50),
                ),
            ],
        };

        let battlefield = Battlefield::from_battle(battle);
        let names: Vec<_> = battlefield
            .allies
            .iter()
            .map(|participant| participant.name.as_str())
            .collect();
        assert_eq!(names, vec!["second", "first", "third"]);
    }

    #[test]
    fn hidden_players_do_not_move_the_average() {
        let battle = Battle {
            battle_type: "RandomBattle".into(),
            map_name: None,
            started_at: None,
            server: Server::Asia,
            participants: vec![
                participant("known", Relation::Ally, ShipClass::Cruiser, 10, Some(0.60)),
                participant("hidden", Relation::Ally, ShipClass::Cruiser, 10, None),
            ],
        };

        let battlefield = Battlefield::from_battle(battle);
        assert_eq!(battlefield.ally_aggregate.avg_ship_winrate, Some(0.60));
        assert_eq!(battlefield.ally_aggregate.avg_account_winrate, Some(0.60));
    }
}
