use std::collections::BTreeMap;

use crate::battle::Participant;
use crate::battlefield::Battlefield;

/// Defaults mirror the old ApeRadar settings (47% ape, 58% unicum).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thresholds {
    pub ape_winrate_percent: f64,
    pub ape_battles: f64,
    pub unicum_winrate_percent: f64,
    pub unicum_battles: f64,
}

impl Default for Thresholds {
    fn default() -> Self {
        Self {
            ape_winrate_percent: 47.0,
            ape_battles: 0.0,
            unicum_winrate_percent: 58.0,
            unicum_battles: 500.0,
        }
    }
}

pub const DEFAULT_TEMPLATE: &str = concat!(
    "我方 加权 {AllyAvgWeightedWinrate} · 均场 {AllyAvgBattles}",
    "  ｜  ",
    "敌方 加权 {EnemyAvgWeightedWinrate} · 均场 {EnemyAvgBattles}\n",
    "我方上等马：{AllyUnicumList}。我方下等马：{AllyApeList}。我方隐藏马：{AllyHiddenList}。\n",
    "敌方上等马：{EnemyUnicumList}。敌方下等马：{EnemyApeList}。敌方隐藏马：{EnemyHiddenList}。\n",
    "数据来源：{DataSource} · 仅供参考",
);

pub fn render_output(
    battlefield: &Battlefield,
    template: &str,
    data_source: &str,
    thresholds: &Thresholds,
) -> String {
    let ally_counts = ship_counts(&battlefield.allies);
    let enemy_counts = ship_counts(&battlefield.enemies);

    let unicum = |participant: &Participant| {
        participant
            .stats
            .weighted_winrate
            .known()
            .is_some_and(|winrate| winrate * 100.0 > thresholds.unicum_winrate_percent)
            && participant
                .stats
                .account
                .battles
                .known()
                .is_some_and(|battles| battles >= thresholds.unicum_battles)
    };
    let ape = |participant: &Participant| {
        participant
            .stats
            .weighted_winrate
            .known()
            .is_some_and(|winrate| winrate * 100.0 <= thresholds.ape_winrate_percent)
            && participant
                .stats
                .account
                .battles
                .known()
                .is_some_and(|battles| battles >= thresholds.ape_battles)
    };

    let mut context = BTreeMap::new();
    context.insert(
        "AllyAvgWeightedWinrate".into(),
        percent(battlefield.ally_aggregate.avg_weighted_winrate),
    );
    context.insert(
        "EnemyAvgWeightedWinrate".into(),
        percent(battlefield.enemy_aggregate.avg_weighted_winrate),
    );
    context.insert(
        "AllyAvgBattles".into(),
        battles(battlefield.ally_aggregate.avg_battles),
    );
    context.insert(
        "EnemyAvgBattles".into(),
        battles(battlefield.enemy_aggregate.avg_battles),
    );
    context.insert(
        "AllyUnicumList".into(),
        list(&battlefield.allies, &ally_counts, unicum),
    );
    context.insert(
        "AllyApeList".into(),
        list(&battlefield.allies, &ally_counts, ape),
    );
    context.insert(
        "AllyHiddenList".into(),
        list(&battlefield.allies, &ally_counts, |participant| {
            participant.is_hidden
        }),
    );
    context.insert(
        "EnemyUnicumList".into(),
        list(&battlefield.enemies, &enemy_counts, unicum),
    );
    context.insert(
        "EnemyApeList".into(),
        list(&battlefield.enemies, &enemy_counts, ape),
    );
    context.insert(
        "EnemyHiddenList".into(),
        list(&battlefield.enemies, &enemy_counts, |participant| {
            participant.is_hidden
        }),
    );
    context.insert("DataSource".into(), data_source.into());

    render(template, &context)
}

fn ship_counts(team: &[Participant]) -> BTreeMap<&str, usize> {
    let mut counts = BTreeMap::new();
    for participant in team {
        *counts.entry(participant.ship.name.as_str()).or_insert(0) += 1;
    }
    counts
}

fn list(
    team: &[Participant],
    counts: &BTreeMap<&str, usize>,
    predicate: impl Fn(&Participant) -> bool,
) -> String {
    let items: Vec<String> = team
        .iter()
        .filter(|participant| predicate(participant))
        .map(|participant| {
            let count = counts
                .get(participant.ship.name.as_str())
                .copied()
                .unwrap_or(0);
            if count <= 1 {
                participant.ship.name.clone()
            } else {
                format!("{}({})", participant.ship.name, participant.name)
            }
        })
        .collect();

    if items.is_empty() {
        "无".to_string()
    } else {
        items.join("、")
    }
}

fn percent(value: Option<f64>) -> String {
    value
        .map(|value| format!("{:.1}%", value * 100.0))
        .unwrap_or_else(|| "—".to_string())
}

fn battles(value: Option<f64>) -> String {
    value
        .map(|value| group_thousands(value.max(0.0).round() as u64))
        .unwrap_or_else(|| "—".to_string())
}

fn group_thousands(value: u64) -> String {
    let digits = value.to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, character) in digits.chars().rev().enumerate() {
        if index > 0 && index % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(character);
    }
    grouped.chars().rev().collect()
}

fn render(template: &str, context: &BTreeMap<String, String>) -> String {
    let mut output = String::with_capacity(template.len());
    let mut rest = template;

    while let Some(open) = rest.find('{') {
        output.push_str(&rest[..open]);
        let after_open = &rest[open + 1..];
        let Some(close) = after_open.find('}') else {
            output.push_str(&rest[open..]);
            return output;
        };
        let key = &after_open[..close];
        match context.get(key) {
            Some(value) => output.push_str(value),
            None => {
                output.push('{');
                output.push_str(key);
                output.push('}');
            }
        }
        rest = &after_open[close + 1..];
    }

    output.push_str(rest);
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::{Battle, Relation, Server, ShipClass, ShipInfo};
    use crate::stats::{AccountStats, PlayerStats, StatValue};

    fn participant(
        name: &str,
        relation: Relation,
        ship: &str,
        class: ShipClass,
        weighted: Option<f64>,
        battles: f64,
        hidden: bool,
    ) -> Participant {
        let mut participant = Participant::new(
            name,
            relation,
            ShipInfo {
                id: 1,
                name: ship.into(),
                class,
                tier: 10,
            },
            Server::Asia,
        );
        participant.is_hidden = hidden;
        participant.stats = if hidden {
            PlayerStats::hidden()
        } else {
            PlayerStats {
                account: AccountStats {
                    battles: StatValue::Known(battles),
                    winrate: weighted.map_or(StatValue::Unavailable, StatValue::Known),
                    ..AccountStats::default()
                },
                weighted_winrate: weighted.map_or(StatValue::Unavailable, StatValue::Known),
                ..PlayerStats::default()
            }
        };
        participant
    }

    fn sample_battlefield() -> Battlefield {
        Battlefield::from_battle(Battle {
            battle_type: "RandomBattle".into(),
            map_name: Some("断层线".into()),
            started_at: None,
            server: Server::Asia,
            participants: vec![
                participant(
                    "深海",
                    Relation::Ally,
                    "Yamato",
                    ShipClass::Battleship,
                    Some(0.589),
                    12480.0,
                    false,
                ),
                participant(
                    "冰河",
                    Relation::Ally,
                    "Petropavlovsk",
                    ShipClass::Cruiser,
                    Some(0.568),
                    9820.0,
                    false,
                ),
                participant(
                    "风铃",
                    Relation::Ally,
                    "Shimakaze",
                    ShipClass::Destroyer,
                    Some(0.474),
                    15320.0,
                    false,
                ),
                participant(
                    "隐者",
                    Relation::Ally,
                    "U-2501",
                    ShipClass::Submarine,
                    None,
                    0.0,
                    true,
                ),
                participant(
                    "猫耳",
                    Relation::Enemy,
                    "Shimakaze",
                    ShipClass::Destroyer,
                    Some(0.459),
                    24310.0,
                    false,
                ),
                participant(
                    "雷霆",
                    Relation::Enemy,
                    "Yamato",
                    ShipClass::Battleship,
                    Some(0.571),
                    15360.0,
                    false,
                ),
            ],
        })
    }

    #[test]
    fn renders_team_averages_and_threshold_lists() {
        let battlefield = sample_battlefield();
        let output = render_output(
            &battlefield,
            DEFAULT_TEMPLATE,
            "WG Public",
            &Thresholds::default(),
        );

        assert!(output.contains("我方 加权 54.4% · 均场 12,540"));
        assert!(output.contains("敌方 加权 51.5% · 均场 19,835"));
        assert!(output.contains("我方上等马：Yamato"));
        assert!(output.contains("我方下等马：无"));
        assert!(output.contains("我方隐藏马：U-2501"));
        assert!(output.contains("敌方上等马：无"));
        assert!(output.contains("敌方下等马：Shimakaze"));
        assert!(output.contains("敌方隐藏马：无"));
        assert!(output.contains("数据来源：WG Public"));
    }

    #[test]
    fn duplicate_ship_names_include_the_player_name() {
        let counts = BTreeMap::from([("Shimakaze", 2usize)]);
        let team = vec![
            participant(
                "a",
                Relation::Ally,
                "Shimakaze",
                ShipClass::Destroyer,
                Some(0.50),
                1000.0,
                false,
            ),
            participant(
                "b",
                Relation::Ally,
                "Shimakaze",
                ShipClass::Destroyer,
                Some(0.50),
                1000.0,
                false,
            ),
        ];
        assert_eq!(list(&team, &counts, |_| true), "Shimakaze(a)、Shimakaze(b)");
    }

    #[test]
    fn unknown_tags_are_left_for_debugging() {
        let context = BTreeMap::new();
        assert_eq!(render("a {Missing} b", &context), "a {Missing} b");
        assert_eq!(render("unterminated {", &context), "unterminated {");
    }

    #[test]
    fn groups_thousands() {
        assert_eq!(group_thousands(0), "0");
        assert_eq!(group_thousands(999), "999");
        assert_eq!(group_thousands(1_000), "1,000");
        assert_eq!(group_thousands(12_345_678), "12,345,678");
    }
}
