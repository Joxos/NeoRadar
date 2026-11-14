use serde::Serialize;

use neoradar_application::LoadedBattle;
use neoradar_domain::{
    AccountStats, Battlefield, Participant, PlayerStats, ShipStats, StatValue, TeamAggregate,
};

#[derive(Clone, Debug, Serialize)]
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

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AggregateDto {
    pub players: usize,
    pub valid_players: usize,
    pub avg_account_winrate: Option<f64>,
    pub avg_weighted_winrate: Option<f64>,
    pub avg_battles: Option<f64>,
}

impl AggregateDto {
    fn from_aggregate(aggregate: &TeamAggregate) -> Self {
        Self {
            players: aggregate.players,
            valid_players: aggregate.valid_players,
            avg_account_winrate: aggregate.avg_account_winrate,
            avg_weighted_winrate: aggregate.avg_weighted_winrate,
            avg_battles: aggregate.avg_battles,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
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
            ship: ShipDto {
                id: participant.ship.id,
                name: participant.ship.name.clone(),
                class: participant.ship.class.code().to_string(),
                class_label: participant.ship.class.label_zh().to_string(),
                tier: participant.ship.tier,
            },
            stats: PlayerStatsDto::from_stats(&participant.stats),
            watch_status: participant.watch_status.code().to_string(),
            hidden: participant.is_hidden,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShipDto {
    pub id: i64,
    pub name: String,
    pub class: String,
    pub class_label: String,
    pub tier: u8,
}

#[derive(Clone, Debug, Serialize)]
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

#[derive(Clone, Debug, Serialize)]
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

#[derive(Clone, Debug, Serialize)]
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

#[derive(Clone, Debug, Serialize)]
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

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfoDto {
    pub version: String,
    pub product_name: String,
}
