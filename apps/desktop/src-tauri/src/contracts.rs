use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use neoradar_domain::{
    AccountStats, Battlefield, MarkOfExcellence, Participant, PlayerStats, ShipInfo, ShipStats,
    StatValue, TeamAggregate,
};
use neoradar_infrastructure::{
    BattleAchievement, BattleEconomy, BattleResultPlayer, BattleResults, SelfReport,
};

// The frontend also owns idle/ended; Rust does not emit every protocol value.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum BattlePhase {
    Idle,
    Loading,
    Ready,
    Historical,
    Ended,
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum BattleProgressStage {
    Source,
    Stats,
    Done,
}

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
    pub data_source: String,
}

impl BattlefieldDto {
    pub fn from_battlefield(battlefield: &Battlefield, data_source: &str) -> Self {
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
            data_source: data_source.to_string(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AggregateDto {
    pub avg_account_winrate: Option<f64>,
    pub avg_ship_winrate: Option<f64>,
    pub avg_ship_dmg: Option<f64>,
}

impl AggregateDto {
    fn from_aggregate(aggregate: &TeamAggregate) -> Self {
        Self {
            avg_account_winrate: aggregate.avg_account_winrate,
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
    pub clan_color: Option<i64>,
    pub mastery_sign: Option<String>,
    pub mark_of_excellence: Option<MarkOfExcellence>,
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
            clan_color: participant.clan_color,
            mastery_sign: participant.mastery_sign.clone(),
            mark_of_excellence: participant.mark_of_excellence.clone(),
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
    pub account_id: i64,
    pub winner_team_id: Option<u32>,
    pub duration_sec: Option<u32>,
    /// Battle start as a Unix timestamp (seconds).
    pub start_time: Option<i64>,
    pub finish_reason: Option<u32>,
    pub game_mode: Option<u32>,
    pub won: Option<bool>,
    pub self_team_id: Option<u32>,
    pub map_name: Option<String>,
    pub battle_type: Option<String>,
    pub players: Vec<BattleResultPlayerDto>,
    /// Detailed-report data. Interactions and the killer reference
    /// `players[*].accountId`; the UI joins them with the roster above.
    pub self_report: Option<SelfReport>,
    /// Fully derived Credits & XP page (both premium columns).
    pub economy: Option<BattleEconomy>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BattleResultPlayerDto {
    pub account_id: i64,
    pub name: String,
    pub clan_tag: Option<String>,
    /// Server-side clan tag color, joined in from the live roster when known.
    pub clan_color: Option<i64>,
    pub mastery_sign: Option<String>,
    pub mark_of_excellence: Option<MarkOfExcellence>,
    pub team_id: u32,
    pub division_id: Option<i64>,
    pub ally: bool,
    pub self_player: bool,
    pub ship: ShipDto,
    pub damage: f64,
    pub kills: f64,
    /// `exp` includes the win bonus in this client build; the team report
    /// shows this value.
    pub exp: f64,
    /// `raw_exp` is the pre-bonus value used by the personal/economy pages.
    pub raw_exp: f64,
    pub is_alive: bool,
    pub max_health: f64,
    pub remained_hp: f64,
    pub life_time_sec: f64,
    pub distance: f64,
    pub capture_points: f64,
    pub dropped_capture_points: f64,
    pub scouting_damage: f64,
    pub planes_killed: f64,
    pub achievements: Vec<BattleAchievement>,
}

type RosterExtras = HashMap<i64, (Option<i64>, Option<String>, Option<MarkOfExcellence>)>;

impl BattleResultsDto {
    pub fn from_results(
        results: BattleResults,
        current: Option<&BattlefieldDto>,
        catalog: &neoradar_infrastructure::ShipCatalog,
        language: neoradar_domain::ShipNameLanguage,
    ) -> Self {
        let self_account = results.account_id;
        let self_team_id = results
            .players
            .iter()
            .find(|player| player.account_id == self_account)
            .map(|player| player.team_id);
        let won = match (results.winner_team_id, self_team_id) {
            (Some(winner), Some(team)) => Some(winner == team),
            _ => None,
        };
        let map_name = results
            .map_name
            .clone()
            .or_else(|| current.and_then(|battlefield| battlefield.map_name.clone()));
        let battle_type = results
            .battle_type
            .clone()
            .or_else(|| current.map(|battlefield| battlefield.battle_type.clone()));

        // The replay has no clan color / mastery / MoE; join them in from the
        // live roster (the same providers that feed the main screen).
        let roster_extras: RosterExtras = current
            .map(|battlefield| {
                battlefield
                    .allies
                    .iter()
                    .chain(battlefield.enemies.iter())
                    .filter_map(|player| {
                        player.account_id.map(|id| {
                            (
                                id,
                                (
                                    player.clan_color,
                                    player.mastery_sign.clone(),
                                    player.mark_of_excellence.clone(),
                                ),
                            )
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();

        let players = results
            .players
            .into_iter()
            .map(|player| {
                map_player(
                    player,
                    &roster_extras,
                    self_account,
                    self_team_id,
                    catalog,
                    language,
                )
            })
            .collect();

        Self {
            account_id: self_account,
            winner_team_id: results.winner_team_id,
            duration_sec: results.duration_sec,
            start_time: results.start_time,
            finish_reason: results.finish_reason,
            game_mode: results.game_mode,
            won,
            self_team_id,
            map_name,
            battle_type,
            players,
            self_report: results.self_report,
            economy: results.economy,
        }
    }
}

fn map_player(
    player: BattleResultPlayer,
    roster_extras: &RosterExtras,
    self_account: i64,
    self_team_id: Option<u32>,
    catalog: &neoradar_infrastructure::ShipCatalog,
    language: neoradar_domain::ShipNameLanguage,
) -> BattleResultPlayerDto {
    let ship = catalog
        .lookup(player.ship_id, language)
        .unwrap_or_else(|| ShipInfo::unknown(player.ship_id));
    let ally = self_team_id
        .map(|team| player.team_id == team)
        .unwrap_or(player.team_id == 0);
    let extras = roster_extras.get(&player.account_id).cloned();
    BattleResultPlayerDto {
        account_id: player.account_id,
        name: player.name,
        clan_tag: player.clan_tag,
        clan_color: extras.as_ref().and_then(|extra| extra.0),
        mastery_sign: extras.as_ref().and_then(|extra| extra.1.clone()),
        mark_of_excellence: extras.and_then(|extra| extra.2),
        team_id: player.team_id,
        division_id: player.division_id,
        ally,
        self_player: player.account_id == self_account,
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
        planes_killed: player.planes_killed,
        achievements: player.achievements,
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
}

impl PlayerStatsDto {
    fn from_stats(stats: &PlayerStats) -> Self {
        Self {
            account: AccountDto::from_account(&stats.account),
            ship: ShipStatsDto::from_ship(&stats.ship),
            solo_winrate: StatDto::from_stat(&stats.solo_winrate),
            div2_winrate: StatDto::from_stat(&stats.div2_winrate),
            div3_winrate: StatDto::from_stat(&stats.div3_winrate),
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
    fn from_ship(stats: &ShipStats) -> Self {
        Self {
            battles: StatDto::from_stat(&stats.battles),
            winrate: StatDto::from_stat(&stats.winrate),
            avg_dmg: StatDto::from_stat(&stats.avg_dmg),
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
    use neoradar_infrastructure::{BattleResultPlayer, BattleResults, CatalogEntry, ShipCatalog};

    use super::*;

    fn test_catalog() -> ShipCatalog {
        ShipCatalog::from_entries([CatalogEntry {
            id: 3_248_404_240,
            name_zh_cn: "斯塔滕兰".into(),
            name_en_us: "Statenland".into(),
            nation: "netherlands".into(),
            class: ShipClass::Cruiser,
            tier: 8,
        }])
    }

    fn player(account_id: i64, name: &str, team_id: u32, ship_id: i64) -> BattleResultPlayer {
        BattleResultPlayer {
            account_id,
            name: name.into(),
            clan_tag: Some("TEST".into()),
            team_id,
            ship_id,
            division_id: None,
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
            planes_killed: 1.0,
            achievements: Vec::new(),
        }
    }

    #[test]
    fn maps_results_to_self_team_win_and_catalog_ship() {
        let catalog = test_catalog();
        let self_ship = ShipInfo {
            id: 3_248_404_240,
            name: "Statenland".into(),
            class: ShipClass::Cruiser,
            tier: 8,
            nation: "netherlands".into(),
        };
        let mut self_player = Participant::new(
            "self",
            Relation::SelfPlayer,
            self_ship.clone(),
            Server::Asia,
        );
        self_player.account_id = Some(42);
        let mut enemy = Participant::new("enemy", Relation::Enemy, self_ship, Server::Asia);
        enemy.account_id = Some(43);
        let battlefield = Battlefield::from_battle(Battle {
            battle_type: "RandomBattle".into(),
            map_name: None,
            started_at: None,
            server: Server::Asia,
            participants: vec![self_player, enemy],
        });
        let current = BattlefieldDto::from_battlefield(&battlefield, "Fixture");

        let results = BattleResults {
            account_id: 42,
            winner_team_id: Some(0),
            duration_sec: Some(700),
            start_time: Some(1_700_000_000),
            finish_reason: Some(13),
            game_mode: Some(7),
            map_name: Some("spaces/46_Estuary".into()),
            battle_type: Some("RandomBattle".into()),
            players: vec![
                player(42, "self", 0, 3_248_404_240),
                player(43, "enemy", 1, 3_248_404_240),
            ],
            self_report: None,
            economy: None,
        };
        let dto = BattleResultsDto::from_results(
            results,
            Some(&current),
            &catalog,
            ShipNameLanguage::ZhCn,
        );

        assert_eq!(dto.account_id, 42);
        assert_eq!(dto.won, Some(true));
        assert_eq!(dto.self_team_id, Some(0));
        assert_eq!(dto.map_name.as_deref(), Some("spaces/46_Estuary"));
        assert_eq!(dto.battle_type.as_deref(), Some("RandomBattle"));
        assert!(dto.players[0].ally);
        assert!(dto.players[0].self_player);
        assert_eq!(dto.players[0].ship.name, "斯塔滕兰");
        assert!(!dto.players[1].ally);
        assert!(!dto.players[1].self_player);
        assert_eq!(dto.players[0].planes_killed, 1.0);
        assert_eq!(dto.players[0].raw_exp, 1_500.0);
    }

    #[test]
    fn falls_back_to_the_current_battle_map_when_metadata_is_missing() {
        let catalog = test_catalog();
        let ship = ShipInfo {
            id: 3_248_404_240,
            name: "Statenland".into(),
            class: ShipClass::Cruiser,
            tier: 8,
            nation: "netherlands".into(),
        };
        let mut self_player =
            Participant::new("self", Relation::SelfPlayer, ship.clone(), Server::Asia);
        self_player.account_id = Some(42);
        let battlefield = Battlefield::from_battle(Battle {
            battle_type: "pvp".into(),
            map_name: Some("spaces/46_Estuary".into()),
            started_at: None,
            server: Server::Asia,
            participants: vec![self_player],
        });
        let current = BattlefieldDto::from_battlefield(&battlefield, "Fixture");
        let results = BattleResults {
            account_id: 42,
            winner_team_id: Some(0),
            duration_sec: None,
            start_time: None,
            finish_reason: None,
            game_mode: None,
            map_name: None,
            battle_type: None,
            players: vec![player(42, "self", 0, 3_248_404_240)],
            self_report: None,
            economy: None,
        };
        let dto = BattleResultsDto::from_results(
            results,
            Some(&current),
            &catalog,
            ShipNameLanguage::ZhCn,
        );
        assert_eq!(dto.map_name.as_deref(), Some("spaces/46_Estuary"));
        assert_eq!(dto.battle_type.as_deref(), Some("pvp"));
    }

    #[test]
    fn battle_phases_match_the_frontend_contract() {
        for (phase, expected) in [
            (BattlePhase::Idle, "\"idle\""),
            (BattlePhase::Loading, "\"loading\""),
            (BattlePhase::Ready, "\"ready\""),
            (BattlePhase::Historical, "\"historical\""),
            (BattlePhase::Ended, "\"ended\""),
            (BattlePhase::Error, "\"error\""),
        ] {
            assert_eq!(serde_json::to_string(&phase).unwrap(), expected);
        }
        for (stage, expected) in [
            (BattleProgressStage::Source, "\"source\""),
            (BattleProgressStage::Stats, "\"stats\""),
            (BattleProgressStage::Done, "\"done\""),
        ] {
            assert_eq!(serde_json::to_string(&stage).unwrap(), expected);
        }
    }

    #[test]
    fn checked_in_sample_battle_matches_the_contract() {
        let dto: BattlefieldDto =
            serde_json::from_str(include_str!("../../public/sample-battle.json"))
                .expect("sample battle fixture");
        assert_eq!(dto.allies.len(), 12);
        assert_eq!(dto.enemies.len(), 12);
        assert_eq!(dto.data_source, "Vortex");
        assert!(dto.allies.iter().any(|player| player.relation == "self"));
    }

    #[test]
    fn checked_in_sample_results_match_the_contract() {
        let dto: BattleResultsDto =
            serde_json::from_str(include_str!("../../public/sample-results.json"))
                .expect("sample results fixture");
        assert_eq!(dto.players.len(), 24);
        assert!(dto.players.iter().any(|player| player.self_player));
    }
}
