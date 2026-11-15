use std::collections::BTreeMap;

use crate::battlefield::Battlefield;

/// The general battle summary. Per-player detail is copied from the roster
/// context menu, so the battle-wide output deliberately stays short.
pub const DEFAULT_TEMPLATE: &str = concat!(
    "我方 账号 {AllyAvgAccountWinrate} · 单船 {AllyAvgShipWinrate}",
    "  ｜  ",
    "敌方 账号 {EnemyAvgAccountWinrate} · 单船 {EnemyAvgShipWinrate}\n",
    "账号场均 {AllyAvgBattles} / {EnemyAvgBattles}",
    "  ｜  单船场均伤害 {AllyAvgShipDmg} / {EnemyAvgShipDmg}\n",
    "数据来源：{DataSource} · 仅供参考",
);

pub fn render_output(battlefield: &Battlefield, template: &str, data_source: &str) -> String {
    let mut context = BTreeMap::new();
    context.insert(
        "AllyAvgAccountWinrate".into(),
        percent(battlefield.ally_aggregate.avg_account_winrate),
    );
    context.insert(
        "EnemyAvgAccountWinrate".into(),
        percent(battlefield.enemy_aggregate.avg_account_winrate),
    );
    context.insert(
        "AllyAvgWeightedWinrate".into(),
        percent(battlefield.ally_aggregate.avg_weighted_winrate),
    );
    context.insert(
        "EnemyAvgWeightedWinrate".into(),
        percent(battlefield.enemy_aggregate.avg_weighted_winrate),
    );
    context.insert(
        "AllyAvgShipWinrate".into(),
        percent(battlefield.ally_aggregate.avg_ship_winrate),
    );
    context.insert(
        "EnemyAvgShipWinrate".into(),
        percent(battlefield.enemy_aggregate.avg_ship_winrate),
    );
    context.insert(
        "AllyAvgShipDmg".into(),
        damage(battlefield.ally_aggregate.avg_ship_dmg),
    );
    context.insert(
        "EnemyAvgShipDmg".into(),
        damage(battlefield.enemy_aggregate.avg_ship_dmg),
    );
    context.insert(
        "AllyAvgBattles".into(),
        battles(battlefield.ally_aggregate.avg_battles),
    );
    context.insert(
        "EnemyAvgBattles".into(),
        battles(battlefield.enemy_aggregate.avg_battles),
    );
    context.insert("DataSource".into(), data_source.into());

    render(template, &context)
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

fn damage(value: Option<f64>) -> String {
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
    use crate::stats::{AccountStats, PlayerStats, ShipStats, StatValue};

    fn participant(
        name: &str,
        relation: Relation,
        ship: &str,
        class: ShipClass,
        winrate: Option<f64>,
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
                nation: "japan".into(),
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
                    winrate: winrate.map_or(StatValue::Unavailable, StatValue::Known),
                    ..AccountStats::default()
                },
                ship: ShipStats {
                    battles: StatValue::Known(100.0),
                    winrate: winrate.map_or(StatValue::Unavailable, StatValue::Known),
                    avg_dmg: StatValue::Known(60_000.0),
                },
                weighted_winrate: winrate.map_or(StatValue::Unavailable, StatValue::Known),
                ..PlayerStats::default()
            }
        };
        participant
    }

    use crate::battle::Participant;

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
    fn renders_account_and_ship_averages_without_tag_lists() {
        let battlefield = sample_battlefield();
        let output = render_output(&battlefield, DEFAULT_TEMPLATE, "WG Public");

        assert!(output.contains("我方 账号 57.9% · 单船 57.9%"));
        assert!(output.contains("敌方 账号 51.5% · 单船 51.5%"));
        assert!(output.contains("单船场均伤害 60,000 / 60,000"));
        assert!(output.contains("数据来源：WG Public"));
        assert!(!output.contains("上等马"));
        assert!(!output.contains("下等马"));
        assert!(!output.contains("隐藏马"));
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
