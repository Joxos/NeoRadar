use serde::{Deserialize, Serialize};

use neoradar_application::LoadedBattle;
use neoradar_domain::{
    AccountStats, Battlefield, Participant, PlayerStats, ShipInfo, ShipStats, StatValue,
    TeamAggregate,
};
use neoradar_infrastructure::BattleResults;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BattlefieldDto {
    pub battle_type: String,
    pub map_name: Option<String>,
    pub started_at: Option<String>,
    pub server: String,
    pub allies: Vec<PlayerDto>,
    pub enemies: Vec<PlayerDto>,
    pub ally_aggregate: AggregateDto,
    pub enemy_aggregate: AggregateDto,
    pub output_text: String,
    pub data_source: String,
}

impl BattlefieldDto {
    pub fn from_loaded(loaded: &LoadedBattle, data_source: &str) -> Self {
        Self::from_battlefield(&loaded.battlefield, &loaded.output_text, data_source)
    }

    pub fn from_battlefield(
        battlefield: &Battlefield,
        output_text: &str,
        data_source: &str,
    ) -> Self {
        Self {
            battle_type: battlefield.battle_type.clone(),
            map_name: battlefield.map_name.clone(),
            started_at: battlefield
                .started_at
                .map(|value| value.format("%Y-%m-%dT%H:%M:%S").to_string()),
            server: battlefield.server.code().to_string(),
            allies: battlefield
                .allies
                .iter()
                .map(PlayerDto::from_participant)
                .collect(),
            enemies: battlefield
                .enemies
                .iter()
                .map(PlayerDto::from_participant)
                .collect(),
            ally_aggregate: AggregateDto::from_aggregate(&battlefield.ally_aggregate),
            enemy_aggregate: AggregateDto::from_aggregate(&battlefield.enemy_aggregate),
            output_text: output_text.to_string(),
            data_source: data_source.to_string(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AggregateDto {
    pub players: usize,
    pub valid_players: usize,
    pub avg_account_winrate: Option<f64>,
    pub avg_weighted_winrate: Option<f64>,
    pub avg_battles: Option<f64>,
    pub avg_ship_winrate: Option<f64>,
    pub avg_ship_dmg: Option<f64>,
}

impl AggregateDto {
    fn from_aggregate(aggregate: &TeamAggregate) -> Self {
        Self {
            players: aggregate.players,
            valid_players: aggregate.valid_players,
            avg_account_winrate: aggregate.avg_account_winrate,
            avg_weighted_winrate: aggregate.avg_weighted_winrate,
            avg_battles: aggregate.avg_battles,
            avg_ship_winrate: aggregate.avg_ship_winrate,
            avg_ship_dmg: aggregate.avg_ship_dmg,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerDto {
    pub account_id: Option<i64>,
    pub name: String,
    pub clan_tag: Option<String>,
    pub relation: String,
    pub server: String,
    pub ship: ShipDto,
    pub stats: PlayerStatsDto,
    pub watch_status: String,
    pub hidden: bool,
}

impl PlayerDto {
    fn from_participant(participant: &Participant) -> Self {
        Self {
            account_id: participant.account_id,
            name: participant.name.clone(),
            clan_tag: participant.clan_tag.clone(),
            relation: participant.relation.code().to_string(),
            server: participant.server.code().to_string(),
            ship: ShipDto::from_ship(&participant.ship),
            stats: PlayerStatsDto::from_stats(&participant.stats),
            watch_status: participant.watch_status.code().to_string(),
            hidden: participant.is_hidden,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BattleResultsDto {
    pub winner_team_id: Option<u32>,
    pub duration_sec: Option<u32>,
    pub won: Option<bool>,
    pub self_team_id: Option<u32>,
    pub map_name: Option<String>,
    pub battle_type: Option<String>,
    pub players: Vec<BattleResultPlayerDto>,
    pub economy: Option<BattleEconomyDto>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BattleEconomyDto {
    pub credits: f64,
    pub credits_penalty: f64,
    pub exp_penalty: f64,
    pub exp: f64,
    pub credits_compensation: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BattleResultPlayerDto {
    pub account_id: i64,
    pub name: String,
    pub clan_tag: Option<String>,
    pub team_id: u32,
    pub ally: bool,
    pub self_player: bool,
    pub ship: ShipDto,
    pub damage: f64,
    pub kills: f64,
    pub exp: f64,
    pub raw_exp: f64,
    pub is_alive: bool,
    pub max_health: f64,
    pub remained_hp: f64,
    pub life_time_sec: f64,
    pub distance: f64,
    pub capture_points: f64,
    pub dropped_capture_points: f64,
    pub scouting_damage: f64,
}

impl BattleResultsDto {
    pub fn from_results(
        results: BattleResults,
        current: Option<&BattlefieldDto>,
        catalog: &neoradar_infrastructure::ShipCatalog,
        language: neoradar_domain::ShipNameLanguage,
    ) -> Self {
        let self_account = current.and_then(|battlefield| {
            battlefield
                .allies
                .iter()
                .chain(battlefield.enemies.iter())
                .find(|player| player.relation == "self")
                .and_then(|player| player.account_id)
        });
        let self_team_id = self_account.and_then(|account_id| {
            results
                .players
                .iter()
                .find(|player| player.account_id == account_id)
                .map(|player| player.team_id)
        });
        let won = match (results.winner_team_id, self_team_id) {
            (Some(winner), Some(team)) => Some(winner == team),
            _ => None,
        };
        let map_name = current.and_then(|battlefield| battlefield.map_name.clone());
        let battle_type = current.map(|battlefield| battlefield.battle_type.clone());

        let players = results
            .players
            .into_iter()
            .map(|player| {
                let ship = catalog
                    .lookup(player.ship_id, language)
                    .unwrap_or_else(|| ShipInfo::unknown(player.ship_id));
                let ally = self_team_id
                    .map(|team| player.team_id == team)
                    .unwrap_or(player.team_id == 0);
                BattleResultPlayerDto {
                    account_id: player.account_id,
                    name: player.name,
                    clan_tag: player.clan_tag,
                    team_id: player.team_id,
                    ally,
                    self_player: Some(player.account_id) == self_account,
                    ship: ShipDto::from_ship(&ship),
                    damage: player.damage,
                    kills: player.kills,
                    exp: player.exp,
                    raw_exp: player.raw_exp,
                    is_alive: player.is_alive,
                    max_health: player.max_health,
                    remained_hp: player.remained_hp,
                    life_time_sec: player.life_time_sec,
                    distance: player.distance,
                    capture_points: player.capture_points,
                    dropped_capture_points: player.dropped_capture_points,
                    scouting_damage: player.scouting_damage,
                }
            })
            .collect();

        Self {
            winner_team_id: results.winner_team_id,
            duration_sec: results.duration_sec,
            won,
            self_team_id,
            map_name,
            battle_type,
            players,
            economy: results.economy.map(|economy| BattleEconomyDto {
                credits: economy.credits,
                credits_penalty: economy.credits_penalty,
                exp_penalty: economy.exp_penalty,
                exp: economy.exp,
                credits_compensation: economy.credits_compensation,
            }),
        }
    }
}

impl ShipDto {
    fn from_ship(ship: &ShipInfo) -> Self {
        Self {
            id: ship.id,
            name: ship.name.clone(),
            class: ship.class.code().to_string(),
            class_label: ship.class.label_zh().to_string(),
            tier: ship.tier,
            nation: ship.nation.clone(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShipDto {
    pub id: i64,
    pub name: String,
    pub class: String,
    pub class_label: String,
    pub tier: u8,
    pub nation: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerStatsDto {
    pub account: AccountDto,
    pub ship: ShipStatsDto,
    pub solo_winrate: StatDto,
    pub div2_winrate: StatDto,
    pub div3_winrate: StatDto,
    pub weighted_winrate: StatDto,
}

impl PlayerStatsDto {
    fn from_stats(stats: &PlayerStats) -> Self {
        Self {
            account: AccountDto::from_account(&stats.account),
            ship: ShipStatsDto::from_ship(&stats.ship),
            solo_winrate: StatDto::from_stat(&stats.solo_winrate),
            div2_winrate: StatDto::from_stat(&stats.div2_winrate),
            div3_winrate: StatDto::from_stat(&stats.div3_winrate),
            weighted_winrate: StatDto::from_stat(&stats.weighted_winrate),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountDto {
    pub battles: StatDto,
    pub winrate: StatDto,
    pub avg_exp: StatDto,
    pub avg_dmg: StatDto,
}

impl AccountDto {
    fn from_account(account: &AccountStats) -> Self {
        Self {
            battles: StatDto::from_stat(&account.battles),
            winrate: StatDto::from_stat(&account.winrate),
            avg_exp: StatDto::from_stat(&account.avg_exp),
            avg_dmg: StatDto::from_stat(&account.avg_dmg),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShipStatsDto {
    pub battles: StatDto,
    pub winrate: StatDto,
    pub avg_dmg: StatDto,
}

impl ShipStatsDto {
    fn from_ship(ship: &ShipStats) -> Self {
        Self {
            battles: StatDto::from_stat(&ship.battles),
            winrate: StatDto::from_stat(&ship.winrate),
            avg_dmg: StatDto::from_stat(&ship.avg_dmg),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatDto {
    pub state: String,
    pub value: Option<f64>,
}

impl StatDto {
    fn from_stat(stat: &StatValue<f64>) -> Self {
        match stat {
            StatValue::Known(value) => Self {
                state: "known".into(),
                value: Some(*value),
            },
            StatValue::Hidden => Self {
                state: "hidden".into(),
                value: None,
            },
            StatValue::Unavailable => Self {
                state: "unavailable".into(),
                value: None,
            },
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfoDto {
    pub version: String,
    pub product_name: String,
}

#[cfg(test)]
mod tests {
    use neoradar_domain::{
        Battle, Battlefield, Participant, Relation, Server, ShipClass, ShipInfo, ShipNameLanguage,
    };
    use neoradar_infrastructure::{BattleEconomy, BattleResultPlayer, BattleResults, ShipCatalog};

    use super::*;

    #[test]
    fn maps_results_to_self_team_win_and_catalog_ship() {
        let catalog = ShipCatalog::bundled().expect("catalog");
        let self_ship = ShipInfo {
            id: 3_248_404_240,
            name: "Statenland".into(),
            class: ShipClass::Cruiser,
            tier: 8,
            nation: "netherlands".into(),
        };
        let enemy_ship = ShipInfo {
            id: 3_248_404_240,
            name: "Statenland".into(),
            class: ShipClass::Cruiser,
            tier: 8,
            nation: "netherlands".into(),
        };
        let mut self_player =
            Participant::new("self", Relation::SelfPlayer, self_ship, Server::Asia);
        self_player.account_id = Some(42);
        let mut enemy = Participant::new("enemy", Relation::Enemy, enemy_ship, Server::Asia);
        enemy.account_id = Some(43);
        let battlefield = Battlefield::from_battle(Battle {
            battle_type: "RandomBattle".into(),
            map_name: None,
            started_at: None,
            server: Server::Asia,
            participants: vec![self_player, enemy],
        });
        let current = BattlefieldDto::from_battlefield(&battlefield, "", "Fixture");

        let results = BattleResults {
            winner_team_id: Some(0),
            duration_sec: Some(700),
            players: vec![
                BattleResultPlayer {
                    account_id: 42,
                    name: "self".into(),
                    clan_tag: None,
                    team_id: 0,
                    ship_id: 3_248_404_240,
                    damage: 100_000.0,
                    kills: 2.0,
                    exp: 2_000.0,
                    raw_exp: 1_500.0,
                    is_alive: true,
                    max_health: 50_000.0,
                    remained_hp: 25_000.0,
                    life_time_sec: 700.0,
                    distance: 80_000.0,
                    capture_points: 2.0,
                    dropped_capture_points: 0.0,
                    scouting_damage: 10_000.0,
                },
                BattleResultPlayer {
                    account_id: 43,
                    name: "enemy".into(),
                    clan_tag: None,
                    team_id: 1,
                    ship_id: 3_248_404_240,
                    damage: 50_000.0,
                    kills: 0.0,
                    exp: 1_000.0,
                    raw_exp: 800.0,
                    is_alive: false,
                    max_health: 40_000.0,
                    remained_hp: 0.0,
                    life_time_sec: 500.0,
                    distance: 60_000.0,
                    capture_points: 0.0,
                    dropped_capture_points: 0.0,
                    scouting_damage: 5_000.0,
                },
            ],
            economy: Some(BattleEconomy {
                credits: 200_000.0,
                credits_penalty: 0.0,
                exp_penalty: 0.0,
                exp: 1_800.0,
                credits_compensation: 0.0,
            }),
        };
        let dto = BattleResultsDto::from_results(
            results,
            Some(&current),
            &catalog,
            ShipNameLanguage::ZhCn,
        );

        assert_eq!(dto.won, Some(true));
        assert_eq!(dto.self_team_id, Some(0));
        assert!(dto.players[0].ally);
        assert!(dto.players[0].self_player);
        assert_eq!(dto.players[0].ship.name, "斯塔滕兰");
        assert!(!dto.players[1].ally);
        assert!(!dto.players[1].is_alive);
        assert_eq!(dto.players[0].max_health, 50_000.0);
        assert_eq!(dto.players[0].scouting_damage, 10_000.0);
        assert_eq!(
            dto.economy.as_ref().map(|economy| economy.credits),
            Some(200_000.0)
        );
        assert_eq!(dto.map_name, None);
        assert_eq!(dto.battle_type.as_deref(), Some("RandomBattle"));
    }
}
