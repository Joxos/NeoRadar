use std::collections::BTreeMap;
use std::path::Path;

use async_trait::async_trait;
use chrono::{Duration, Local};
use neoradar_application::{AppError, BattleSource, StatsProvider};
use neoradar_domain::{
    AccountStats, Battle, Participant, PlayerStats, Relation, Server, ShipClass, ShipInfo,
    ShipStats, StatValue, WatchStatus,
};
use serde::Deserialize;

use crate::arena::{Flexible, parse_arena_info};
use crate::file_source::to_app_error;

const SAMPLE_ARENA: &str = include_str!("../fixtures/sample_arena.json");
const SAMPLE_SHIPS: &str = include_str!("../fixtures/sample_ships.json");
const SAMPLE_PLAYERS: &str = include_str!("../fixtures/sample_players.json");

#[derive(Debug, Deserialize)]
struct ShipFile {
    ships: BTreeMap<String, SampleShip>,
}

#[derive(Debug, Deserialize)]
struct SampleShip {
    name: String,
    class: String,
    tier: u8,
    #[serde(default)]
    nation: String,
}

#[derive(Debug, Deserialize)]
struct PlayersFile {
    players: BTreeMap<String, SamplePlayer>,
}

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct SamplePlayer {
    #[serde(default)]
    account_id: Option<i64>,
    #[serde(default)]
    clan: Option<String>,
    #[serde(default)]
    watch: Option<String>,
    #[serde(default)]
    hidden: bool,
    #[serde(default)]
    account: SampleAccount,
    #[serde(default)]
    ship: SampleShipStats,
    #[serde(default)]
    solo: f64,
    #[serde(default)]
    div2: f64,
    #[serde(default)]
    div3: f64,
    #[serde(default)]
    weighted: f64,
}

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct SampleAccount {
    #[serde(default)]
    battles: f64,
    #[serde(default)]
    winrate: f64,
    #[serde(default)]
    avg_exp: f64,
    #[serde(default)]
    avg_dmg: f64,
}

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct SampleShipStats {
    #[serde(default)]
    battles: f64,
    #[serde(default)]
    winrate: f64,
    #[serde(default)]
    avg_dmg: f64,
}

/// Offline battle used by the walking skeleton and by the UI development loop.
/// It deliberately goes through the same arena -> domain -> output path as a
/// real file, only the statistics provider is a fixture.
pub struct SampleBattleSource;

#[async_trait]
impl BattleSource for SampleBattleSource {
    async fn read(&self, _path: &Path) -> Result<Battle, AppError> {
        sample_battle()
    }
}

pub fn sample_battle() -> Result<Battle, AppError> {
    let arena = parse_arena_info(SAMPLE_ARENA).map_err(to_app_error)?;
    let ship_file: ShipFile =
        serde_json::from_str(SAMPLE_SHIPS).map_err(|error| AppError::Format(error.to_string()))?;
    let player_file: PlayersFile = serde_json::from_str(SAMPLE_PLAYERS)
        .map_err(|error| AppError::Format(error.to_string()))?;

    let mut participants = Vec::new();
    for vehicle in arena.vehicles {
        let vehicle_id = vehicle
            .id
            .as_ref()
            .and_then(Flexible::as_i64)
            .unwrap_or_default();
        if vehicle_id <= 30 {
            continue;
        }

        let Some(name) = vehicle.name else {
            continue;
        };
        let Some(relation) = vehicle
            .relation
            .as_ref()
            .and_then(Flexible::as_string)
            .and_then(|value| Relation::from_arena(&value))
        else {
            continue;
        };
        let ship_id = vehicle
            .ship_id
            .as_ref()
            .and_then(Flexible::as_i64)
            .unwrap_or_default();

        let ship = ship_file
            .ships
            .get(&ship_id.to_string())
            .map(|sample| ShipInfo {
                id: ship_id,
                name: sample.name.clone(),
                class: ShipClass::from_code(&sample.class),
                tier: sample.tier,
                nation: sample.nation.clone(),
            })
            .unwrap_or_else(|| ShipInfo::unknown(ship_id));

        let mut participant = Participant::new(name.clone(), relation, ship, Server::Asia);
        if let Some(player) = player_file.players.get(name.as_str()) {
            participant.account_id = player.account_id;
            participant.clan_tag = player.clan.clone();
            participant.watch_status = player
                .watch
                .as_deref()
                .and_then(WatchStatus::from_code)
                .unwrap_or_default();
            participant.is_hidden = player.hidden;
        }
        participants.push(participant);
    }

    Ok(Battle {
        battle_type: arena
            .match_group
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| "RandomBattle".to_string()),
        map_name: arena.map_name,
        started_at: Some(Local::now().naive_local() - Duration::seconds(221)),
        server: Server::Asia,
        participants,
    })
}

pub struct SampleStatsProvider {
    players: BTreeMap<String, SamplePlayer>,
}

impl SampleStatsProvider {
    pub fn new() -> Result<Self, AppError> {
        let file: PlayersFile = serde_json::from_str(SAMPLE_PLAYERS)
            .map_err(|error| AppError::Format(error.to_string()))?;
        Ok(Self {
            players: file.players,
        })
    }
}

#[async_trait]
impl StatsProvider for SampleStatsProvider {
    async fn enrich(&self, mut battle: Battle) -> Result<Battle, AppError> {
        for participant in &mut battle.participants {
            let Some(sample) = self.players.get(participant.name.as_str()) else {
                continue;
            };

            participant.account_id = sample.account_id;
            participant.clan_tag = sample.clan.clone();
            participant.watch_status = sample
                .watch
                .as_deref()
                .and_then(WatchStatus::from_code)
                .unwrap_or_default();
            participant.is_hidden = sample.hidden;

            participant.stats = if sample.hidden {
                PlayerStats::hidden()
            } else {
                PlayerStats {
                    account: AccountStats {
                        battles: StatValue::Known(sample.account.battles),
                        winrate: StatValue::Known(sample.account.winrate),
                        avg_exp: StatValue::Known(sample.account.avg_exp),
                        avg_dmg: StatValue::Known(sample.account.avg_dmg),
                    },
                    ship: ShipStats {
                        battles: StatValue::Known(sample.ship.battles),
                        winrate: StatValue::Known(sample.ship.winrate),
                        avg_dmg: StatValue::Known(sample.ship.avg_dmg),
                    },
                    solo_winrate: StatValue::Known(sample.solo),
                    div2_winrate: StatValue::Known(sample.div2),
                    div3_winrate: StatValue::Known(sample.div3),
                    weighted_winrate: StatValue::Known(sample.weighted),
                }
            };
        }

        Ok(battle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn sample_has_two_full_teams_and_real_ship_metadata() {
        let battle = sample_battle().unwrap();
        assert_eq!(battle.participants.len(), 24);
        assert_eq!(battle.participants[0].name, "深海");
        assert_eq!(battle.participants[0].ship.name, "Yamato");
        assert_eq!(battle.participants[0].ship.class, ShipClass::Battleship);
        assert_eq!(battle.participants[0].ship.tier, 10);
        assert!(battle.started_at.is_some());
    }

    #[tokio::test]
    async fn provider_enriches_stats_and_watch_status() {
        let battle = sample_battle().unwrap();
        let provider = SampleStatsProvider::new().unwrap();
        let battle = provider.enrich(battle).await.unwrap();

        let deep_sea = battle
            .participants
            .iter()
            .find(|participant| participant.name == "深海")
            .unwrap();
        assert_eq!(deep_sea.account_id, Some(100_001));
        assert_eq!(deep_sea.watch_status, WatchStatus::Positive);
        assert_eq!(deep_sea.stats.weighted_winrate.known(), Some(0.589));

        let hidden = battle
            .participants
            .iter()
            .find(|participant| participant.name == "隐者")
            .unwrap();
        assert!(hidden.is_hidden);
        assert_eq!(hidden.stats.weighted_winrate, StatValue::Hidden);
    }
}
