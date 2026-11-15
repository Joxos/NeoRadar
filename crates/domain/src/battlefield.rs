use chrono::NaiveDateTime;

use crate::battle::{Battle, Participant, Server};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TeamAggregate {
    pub players: usize,
    pub valid_players: usize,
    pub avg_account_winrate: Option<f64>,
    pub avg_weighted_winrate: Option<f64>,
    pub avg_battles: Option<f64>,
    pub avg_ship_winrate: Option<f64>,
    pub avg_ship_dmg: Option<f64>,
}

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
    /// Keep the roster order exactly as it is in `tempArenaInfo.json`: that is
    /// the order the game itself uses (divisions stay together and the teams
    /// read left-to-right). Do not re-sort here.
    pub fn from_battle(battle: Battle) -> Self {
        let (allies, enemies): (Vec<_>, Vec<_>) = battle
            .participants
            .into_iter()
            .partition(|participant| participant.relation.is_ally());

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

fn aggregate(team: &[Participant]) -> TeamAggregate {
    let mut account_winrates = Vec::new();
    let mut weighted_winrates = Vec::new();
    let mut battles = Vec::new();
    let mut ship_winrates = Vec::new();
    let mut ship_damage = Vec::new();

    for participant in team {
        if let Some(value) = participant.stats.account.winrate.known() {
            account_winrates.push(value);
        }
        if let Some(value) = participant.stats.weighted_winrate.known() {
            weighted_winrates.push(value);
        }
        if let Some(value) = participant.stats.account.battles.known() {
            battles.push(value);
        }
        if let Some(value) = participant.stats.ship.winrate.known() {
            ship_winrates.push(value);
        }
        if let Some(value) = participant.stats.ship.avg_dmg.known() {
            ship_damage.push(value);
        }
    }

    TeamAggregate {
        players: team.len(),
        valid_players: account_winrates.len(),
        avg_account_winrate: average(&account_winrates),
        avg_weighted_winrate: average(&weighted_winrates),
        avg_battles: average(&battles),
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
            weighted_winrate: winrate.map_or(StatValue::Unavailable, StatValue::Known),
            ..PlayerStats::default()
        };
        participant
    }

    #[test]
    fn teams_keep_the_in_game_roster_order() {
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
        assert_eq!(ally_names, vec!["dd", "bb", "ca-top", "ca-mid"]);
        assert_eq!(battlefield.enemies.len(), 1);
        assert_eq!(battlefield.ally_aggregate.players, 4);
        assert_eq!(battlefield.ally_aggregate.valid_players, 4);
        assert_eq!(
            battlefield.ally_aggregate.avg_ship_winrate,
            Some((0.50 + 0.48 + 0.60 + 0.55) / 4.0)
        );
        assert_eq!(battlefield.ally_aggregate.avg_ship_dmg, Some(50_000.0));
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
        assert_eq!(battlefield.ally_aggregate.valid_players, 1);
        assert_eq!(battlefield.ally_aggregate.avg_weighted_winrate, Some(0.60));
        assert_eq!(battlefield.ally_aggregate.avg_ship_winrate, Some(0.60));
    }
}
