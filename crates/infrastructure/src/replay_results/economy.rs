//! Settlement economy: map `privateDataList` into the two columns shown on
//! the in-game "Credits and XP" page.
//!
//! The client computes every line with `ceil`; the base values live in
//! `privateDataList[7]` (`init_economics`), the multipliers and spending in
//! `[8]` (`common_economics`), and the per-currency bonus lists in `[9]`
//! (`subtotal_economics`). This module keeps the raw groups and derives the
//! displayed rows so the UI stays presentational.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Elite commander XP is paid out as a share of the commander XP total.
const ELITE_COMMANDER_EXP_SHARE: f64 = 0.05;

/// Credits/XP settlement data for one battle, including the two displayed
/// columns and the summary matching the player's premium status.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BattleEconomy {
    pub premium_type: u32,
    pub active_premium: bool,
    pub base_credits: f64,
    pub base_exp: f64,
    pub credit_penalty: f64,
    pub credit_compensation: f64,
    pub exp_penalty: f64,
    pub credits_bonus_ratio: f64,
    pub ship_exp_bonus_ratio: f64,
    pub free_exp_bonus_ratio: f64,
    pub crew_exp_bonus_ratio: f64,
    pub free_exp_factor: f64,
    pub premium_credits_factor: f64,
    pub premium_exp_factor: f64,
    pub columns: Vec<EconomyColumn>,
    /// Column matching the account's actual premium status, used by the
    /// personal page's "battle earnings" summary.
    pub personal: EconomySummary,
}

/// Totals for one economy column.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EconomySummary {
    pub credits: f64,
    pub ship_exp: f64,
    pub free_exp: f64,
    pub crew_exp: f64,
    pub elite_commander_exp: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EconomyColumn {
    pub premium: bool,
    pub credits_earned: f64,
    pub credits_bonus: f64,
    /// Earnings before spending (the client row above the expense list).
    pub credits_gross: f64,
    pub credit_bonus_lines: Vec<BonusLine>,
    pub expense_lines: Vec<ExpenseLine>,
    /// Negative total of all spending lines.
    pub expenses_total: f64,
    /// Earnings after spending (and after compensation).
    pub credits_net: f64,
    pub ship_exp_earned: f64,
    pub ship_exp_bonus: f64,
    pub ship_exp_total: f64,
    pub ship_bonus_lines: Vec<BonusLine>,
    /// Free XP is displayed as the green value next to the ship XP total.
    pub free_exp_total: f64,
    pub crew_exp_earned: f64,
    pub crew_exp_bonus: f64,
    pub crew_exp_total: f64,
    pub elite_commander_exp: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BonusLine {
    /// Client localization key for the row name. Clan/daily-win rows carry
    /// their own name; currency modifiers name the currency and put the
    /// percentage first (see `percent_first`).
    pub label_key: String,
    /// `true` renders `+N% <name>`, `false` renders `<name> +N%`.
    pub percent_first: bool,
    /// Display percentage (e.g. `40.0` for +40%).
    pub percent: f64,
    pub amount: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpenseLine {
    /// Client localization key for the row label.
    pub label_key: String,
    /// Positive discount percentage for the repair row (e.g. `15.0`).
    pub percent: Option<f64>,
    /// Negative amount as displayed (e.g. `-127500`).
    pub amount: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum BonusKind {
    Base,
    Mod,
    Sse,
}

#[derive(Clone, Debug, PartialEq)]
struct BonusPart {
    kind: BonusKind,
    name: Option<String>,
    value: f64,
}

#[derive(Clone, Copy, Debug)]
struct EconomyInput {
    premium_type: u32,
    base_credits: f64,
    credit_penalty: f64,
    exp_penalty: f64,
    base_exp: f64,
    credit_compensation: f64,
    repair_credits: f64,
    repair_factor: f64,
    ammo_credits: f64,
    camo_credits: f64,
    signals_credits: f64,
    boost_credits: f64,
    free_exp_factor: f64,
    premium_credits_factor: f64,
    premium_exp_factor: f64,
}

impl BattleEconomy {
    pub(super) fn parse(value: &Value) -> Option<Self> {
        let private = value.get("privateDataList")?.as_array()?;
        let init = private.get(7)?.as_array()?;
        let premium_type = array_u32(private, 4).unwrap_or_default();
        let common = private.get(8).and_then(Value::as_array);
        let subtotal = private.get(9).and_then(Value::as_array);

        let input = EconomyInput {
            premium_type,
            // The client folds the credit penalty/compensation and the exp
            // penalty into the base before applying factors and bonuses.
            base_credits: array_number(init, 0) - array_number(init, 1) + array_number(init, 4),
            credit_penalty: array_number(init, 1),
            exp_penalty: array_number(init, 2),
            base_exp: array_number(init, 3) - array_number(init, 2),
            credit_compensation: array_number(init, 4),
            repair_credits: common.map(|list| array_number(list, 1)).unwrap_or_default(),
            repair_factor: common
                .map(|list| array_number(list, 2))
                .filter(|factor| *factor > 0.0)
                .unwrap_or(1.0),
            ammo_credits: common.map(|list| array_number(list, 4)).unwrap_or_default(),
            camo_credits: common.map(|list| array_number(list, 5)).unwrap_or_default(),
            signals_credits: common.map(|list| array_number(list, 9)).unwrap_or_default(),
            boost_credits: common
                .map(|list| array_number(list, 11))
                .unwrap_or_default(),
            free_exp_factor: common.map(|list| array_number(list, 21)).unwrap_or(0.0),
            premium_credits_factor: common
                .map(|list| array_number(list, 24))
                .filter(|factor| *factor > 0.0)
                .unwrap_or(1.5),
            premium_exp_factor: common
                .map(|list| array_number(list, 25))
                .filter(|factor| *factor > 0.0)
                .unwrap_or(1.65),
        };

        let credits_parts = subtotal
            .map(|list| bonus_parts(list, 3))
            .unwrap_or_default();
        let free_exp_parts = subtotal
            .map(|list| bonus_parts(list, 1))
            .unwrap_or_default();
        let ship_exp_parts = subtotal
            .map(|list| bonus_parts(list, 2))
            .unwrap_or_default();
        let crew_exp_parts = subtotal
            .map(|list| bonus_parts(list, 4))
            .unwrap_or_default();

        let columns = vec![
            build_column(
                &input,
                &credits_parts,
                &ship_exp_parts,
                &free_exp_parts,
                &crew_exp_parts,
                false,
            ),
            build_column(
                &input,
                &credits_parts,
                &ship_exp_parts,
                &free_exp_parts,
                &crew_exp_parts,
                true,
            ),
        ];
        let active_index = usize::from(input.premium_type != 0);
        let active = columns.get(active_index)?;
        let personal = EconomySummary {
            credits: active.credits_gross,
            ship_exp: active.ship_exp_total,
            free_exp: active.free_exp_total,
            crew_exp: active.crew_exp_total,
            elite_commander_exp: active.elite_commander_exp,
        };

        Some(Self {
            premium_type,
            active_premium: input.premium_type != 0,
            base_credits: input.base_credits,
            base_exp: input.base_exp,
            credit_penalty: input.credit_penalty,
            credit_compensation: input.credit_compensation,
            exp_penalty: input.exp_penalty,
            credits_bonus_ratio: sum_ratio(&credits_parts),
            ship_exp_bonus_ratio: sum_ratio(&ship_exp_parts),
            free_exp_bonus_ratio: sum_ratio(&free_exp_parts),
            crew_exp_bonus_ratio: sum_ratio(&crew_exp_parts),
            free_exp_factor: input.free_exp_factor,
            premium_credits_factor: input.premium_credits_factor,
            premium_exp_factor: input.premium_exp_factor,
            columns,
            personal,
        })
    }
}

fn build_column(
    input: &EconomyInput,
    credits_parts: &[BonusPart],
    ship_exp_parts: &[BonusPart],
    free_exp_parts: &[BonusPart],
    crew_exp_parts: &[BonusPart],
    premium: bool,
) -> EconomyColumn {
    let credits_factor = if premium {
        input.premium_credits_factor
    } else {
        1.0
    };
    let exp_factor = if premium {
        input.premium_exp_factor
    } else {
        1.0
    };

    // Credits: the premium multiplier applies to the earned value, and every
    // bonus percentage is then applied to the multiplied value.
    let credits_earned = ceil(input.base_credits * credits_factor);
    let credit_bonus_lines = bonus_lines(credits_parts, "IDS_CURRENCY_CREDITS", credits_earned);
    let credits_bonus = bonus_total(&credit_bonus_lines);
    let credits_gross = credits_earned + credits_bonus;
    let expense_lines = expense_lines(input);
    let expenses_total = expense_lines.iter().map(|line| line.amount).sum::<f64>();
    let credits_net = credits_gross + expenses_total;

    // Ship XP: earned, then itemized bonuses (the client shows +100% and the
    // clan supply row separately), then total.
    let ship_exp_earned = ceil(input.base_exp * exp_factor);
    let ship_bonus_lines = bonus_lines(
        ship_exp_parts,
        "IDS_BATTLE_STATS_EXPERIENCE",
        ship_exp_earned,
    );
    let ship_exp_bonus = bonus_total(&ship_bonus_lines);
    let ship_exp_total = ship_exp_earned + ship_exp_bonus;

    // Free XP: the client applies the free-XP factor and then all free-XP
    // bonuses to the already-ceiled ship XP earned value, with one final ceil.
    let free_exp_total =
        ceil(ship_exp_earned * input.free_exp_factor * (1.0 + sum_ratio(free_exp_parts)));

    // Commander XP: the same earned/bonus split as ship XP.
    let crew_exp_earned = ceil(input.base_exp * exp_factor);
    let crew_bonus_lines = bonus_lines(
        crew_exp_parts,
        "IDS_BATTLE_STATS_CREW_POINTS",
        crew_exp_earned,
    );
    let crew_exp_bonus = bonus_total(&crew_bonus_lines);
    let crew_exp_total = crew_exp_earned + crew_exp_bonus;
    let elite_commander_exp = ceil(crew_exp_total * ELITE_COMMANDER_EXP_SHARE);

    EconomyColumn {
        premium,
        credits_earned,
        credits_bonus,
        credits_gross,
        credit_bonus_lines,
        expense_lines,
        expenses_total,
        credits_net,
        ship_exp_earned,
        ship_exp_bonus,
        ship_exp_total,
        ship_bonus_lines,
        free_exp_total,
        crew_exp_earned,
        crew_exp_bonus,
        crew_exp_total,
        elite_commander_exp,
    }
}

fn bonus_parts(subtotal: &[Value], index: usize) -> Vec<BonusPart> {
    let Some(entry) = subtotal.get(index) else {
        return Vec::new();
    };
    let mut parts = Vec::new();
    for (key, kind) in [
        ("mod", BonusKind::Mod),
        ("sse", BonusKind::Sse),
        ("base", BonusKind::Base),
    ] {
        let Some(list) = entry.get(key).and_then(Value::as_array) else {
            continue;
        };
        for item in list {
            let Some(array) = item.as_array() else {
                continue;
            };
            let Some(value) = array.get(1).and_then(Value::as_f64) else {
                continue;
            };
            if value == 0.0 {
                continue;
            }
            let name = array.first().and_then(Value::as_str).map(str::to_string);
            parts.push(BonusPart { kind, name, value });
        }
    }
    parts
}

/// Build the bonus rows. The client collapses all
/// `mod`/`sse` percentages into one row for the currency, and shows clan
/// supply bonuses separately (their own row).
fn bonus_lines(parts: &[BonusPart], currency_key: &str, base: f64) -> Vec<BonusLine> {
    // Each subtotal entry is one displayed row and is rounded on its own; the
    // client does not combine percentages before the ceil.
    parts
        .iter()
        .map(|part| {
            let (label_key, percent_first) = match (part.kind, part.name.as_deref()) {
                (BonusKind::Base, Some("CLAN_SUPPLY_BONUS")) => ("IDS_CLAN_SUPPLY_BONUS", false),
                (BonusKind::Base, Some("FIRST_WIN")) => ("IDS_FIRST_WIN", false),
                _ => (currency_key, true),
            };
            BonusLine {
                label_key: label_key.into(),
                percent_first,
                percent: round_percent(part.value),
                amount: ceil(base * part.value),
            }
        })
        .collect()
}

fn bonus_total(lines: &[BonusLine]) -> f64 {
    lines.iter().map(|line| line.amount).sum()
}

fn expense_lines(input: &EconomyInput) -> Vec<ExpenseLine> {
    let mut lines = Vec::new();
    if input.repair_credits > 0.0 {
        lines.push(ExpenseLine {
            label_key: "IDS_AUTO_SERVICE".into(),
            percent: Some(round_percent(1.0 - input.repair_factor)),
            amount: -ceil(input.repair_credits),
        });
    }
    if input.ammo_credits > 0.0 {
        lines.push(ExpenseLine {
            label_key: "IDS_BATTLE_STATS_REAMMUNITION".into(),
            percent: None,
            amount: -ceil(input.ammo_credits),
        });
    }
    if input.camo_credits > 0.0 {
        lines.push(ExpenseLine {
            label_key: "IDS_CAMOUFLAGE".into(),
            percent: None,
            amount: -ceil(input.camo_credits),
        });
    }
    if input.signals_credits > 0.0 {
        lines.push(ExpenseLine {
            label_key: "IDS_SIGNALS".into(),
            percent: None,
            amount: -ceil(input.signals_credits),
        });
    }
    if input.boost_credits > 0.0 {
        lines.push(ExpenseLine {
            label_key: "IDS_AUTOREPLENISHMENT_ECOBOOSTS_PBS".into(),
            percent: None,
            amount: -ceil(input.boost_credits),
        });
    }
    lines
}

fn sum_ratio(parts: &[BonusPart]) -> f64 {
    parts.iter().map(|part| part.value).sum()
}

fn round_percent(ratio: f64) -> f64 {
    (ratio * 100.0).round()
}

/// The client rounds each displayed line up. Values are decimal products of
/// integer bases and rational factors, so a value that is a hair above an
/// integer is a binary floating-point artifact, not a real fraction; treat it
/// as that integer before taking the ceiling.
fn ceil(value: f64) -> f64 {
    let rounded = value.round();
    if (value - rounded).abs() < 1e-9 {
        rounded
    } else {
        value.ceil()
    }
}

fn array_number(array: &[Value], index: usize) -> f64 {
    array.get(index).and_then(Value::as_f64).unwrap_or_default()
}

fn array_u32(array: &[Value], index: usize) -> Option<u32> {
    array
        .get(index)
        .and_then(Value::as_u64)
        .map(|value| value as u32)
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn estuary_private_data() -> Value {
        let mut common = vec![json!(0); 32];
        common[0] = json!([
            ["IDS_SSE_REPAIR_DISCOUNT", 0.0, true, 0],
            ["IDS_CLAN_SUPPLY_REPAIR_DISCOUNT", -0.15, true, 0]
        ]);
        common[1] = json!(127500);
        common[2] = json!(0.85);
        common[3] = json!([[180, 54000], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0], [0, 0]]);
        common[4] = json!(54000);
        common[21] = json!(0.1);
        common[24] = json!(1.5);
        common[25] = json!(1.65);

        json!({
            "privateDataList": [
                1, 0, 0, 0, 2, 0, 0,
                [155242, 0, 0, 830, 0],
                common,
                [
                    {"base": [], "mod": [], "sse": []},
                    {
                        "base": [["CLAN_SUPPLY_BONUS", 0.5, true, 0]],
                        "mod": [[4250922928_u64, 6.0, true, 0]],
                        "sse": []
                    },
                    {
                        "base": [["CLAN_SUPPLY_BONUS", 0.05, true, 0]],
                        "mod": [[4272943024_u64, 1.0, true, 0]],
                        "sse": []
                    },
                    {
                        "base": [],
                        "mod": [[4282380208_u64, 0.4, true, 0]],
                        "sse": []
                    },
                    {
                        "base": [["CLAN_SUPPLY_BONUS", 0.15, true, 0]],
                        "mod": [[4261408688_u64, 2.0, true, 0]],
                        "sse": []
                    },
                    {"base": [], "mod": [], "sse": []}
                ]
            ]
        })
    }

    #[test]
    fn matches_the_estuary_screenshot() {
        let economy = BattleEconomy::parse(&estuary_private_data()).expect("economy");
        assert_eq!(economy.premium_type, 2);
        assert!(economy.active_premium);
        assert_eq!(economy.columns.len(), 2);

        let none = &economy.columns[0];
        assert!(!none.premium);
        assert_eq!(none.credits_earned, 155242.0);
        assert_eq!(none.credits_bonus, 62097.0);
        assert_eq!(none.credits_gross, 217339.0);
        assert_eq!(none.expenses_total, -181500.0);
        assert_eq!(none.credits_net, 35839.0);
        assert_eq!(none.ship_exp_earned, 830.0);
        assert_eq!(none.ship_exp_bonus, 872.0);
        assert_eq!(none.ship_exp_total, 1702.0);
        assert_eq!(none.free_exp_total, 623.0);
        assert_eq!(none.crew_exp_earned, 830.0);
        assert_eq!(none.crew_exp_bonus, 1785.0);
        assert_eq!(none.crew_exp_total, 2615.0);
        assert_eq!(none.elite_commander_exp, 131.0);

        let premium = &economy.columns[1];
        assert!(premium.premium);
        assert_eq!(premium.credits_earned, 232863.0);
        assert_eq!(premium.credits_bonus, 93146.0);
        assert_eq!(premium.credits_gross, 326009.0);
        assert_eq!(premium.expenses_total, -181500.0);
        assert_eq!(premium.credits_net, 144509.0);
        assert_eq!(premium.ship_exp_earned, 1370.0);
        assert_eq!(premium.ship_exp_bonus, 1439.0);
        assert_eq!(premium.ship_exp_total, 2809.0);
        assert_eq!(premium.free_exp_total, 1028.0);
        assert_eq!(premium.crew_exp_earned, 1370.0);
        assert_eq!(premium.crew_exp_bonus, 2946.0);
        assert_eq!(premium.crew_exp_total, 4316.0);
        assert_eq!(premium.elite_commander_exp, 216.0);

        assert_eq!(
            premium.credit_bonus_lines,
            vec![BonusLine {
                label_key: "IDS_CURRENCY_CREDITS".into(),
                percent_first: true,
                percent: 40.0,
                amount: 93146.0
            }]
        );
        assert_eq!(
            premium.ship_bonus_lines,
            vec![
                BonusLine {
                    label_key: "IDS_BATTLE_STATS_EXPERIENCE".into(),
                    percent_first: true,
                    percent: 100.0,
                    amount: 1370.0
                },
                BonusLine {
                    label_key: "IDS_CLAN_SUPPLY_BONUS".into(),
                    percent_first: false,
                    percent: 5.0,
                    amount: 69.0
                }
            ]
        );
        assert_eq!(
            premium.expense_lines,
            vec![
                ExpenseLine {
                    label_key: "IDS_AUTO_SERVICE".into(),
                    percent: Some(15.0),
                    amount: -127500.0
                },
                ExpenseLine {
                    label_key: "IDS_BATTLE_STATS_REAMMUNITION".into(),
                    percent: None,
                    amount: -54000.0
                }
            ]
        );
        assert_eq!(
            economy.personal,
            EconomySummary {
                credits: 326009.0,
                ship_exp: 2809.0,
                free_exp: 1028.0,
                crew_exp: 4316.0,
                elite_commander_exp: 216.0
            }
        );
    }

    #[test]
    fn folds_credit_and_exp_penalties_into_the_base() {
        let mut value = estuary_private_data();
        value["privateDataList"][7][0] = json!(1000);
        value["privateDataList"][7][1] = json!(100);
        value["privateDataList"][7][2] = json!(50);
        value["privateDataList"][7][3] = json!(500);
        value["privateDataList"][7][4] = json!(25);
        let economy = BattleEconomy::parse(&value).expect("economy");
        assert_eq!(economy.base_credits, 925.0);
        assert_eq!(economy.base_exp, 450.0);
        assert_eq!(economy.columns[0].credits_earned, 925.0);
        assert_eq!(economy.columns[0].ship_exp_earned, 450.0);
        assert_eq!(economy.credit_penalty, 100.0);
        assert_eq!(economy.credit_compensation, 25.0);
        assert_eq!(economy.exp_penalty, 50.0);
    }

    #[test]
    fn labels_daily_win_and_clan_supply_rows() {
        let parts = vec![
            BonusPart {
                kind: BonusKind::Mod,
                name: None,
                value: 1.0,
            },
            BonusPart {
                kind: BonusKind::Base,
                name: Some("CLAN_SUPPLY_BONUS".into()),
                value: 0.05,
            },
            BonusPart {
                kind: BonusKind::Base,
                name: Some("FIRST_WIN".into()),
                value: 0.5,
            },
        ];
        let lines = bonus_lines(&parts, "IDS_BATTLE_STATS_EXPERIENCE", 1000.0);
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0].label_key, "IDS_BATTLE_STATS_EXPERIENCE");
        assert!(lines[0].percent_first);
        assert_eq!(lines[0].amount, 1000.0);
        assert_eq!(lines[1].label_key, "IDS_CLAN_SUPPLY_BONUS");
        assert!(!lines[1].percent_first);
        assert_eq!(lines[1].amount, 50.0);
        assert_eq!(lines[2].label_key, "IDS_FIRST_WIN");
        assert_eq!(lines[2].amount, 500.0);
    }

    #[test]
    fn free_xp_uses_ship_earned_and_a_single_ceil() {
        let mut value = estuary_private_data();
        // Siegfried vector: exp 1809, free +100% mod + 50% clan.
        value["privateDataList"][7][3] = json!(1809);
        value["privateDataList"][9][1]["mod"] = json!([[4250922928_u64, 1.0, true, 0]]);
        value["privateDataList"][9][1]["base"] = json!([["CLAN_SUPPLY_BONUS", 0.5, true, 0]]);
        let economy = BattleEconomy::parse(&value).expect("economy");
        assert_eq!(economy.columns[0].ship_exp_earned, 1809.0);
        assert_eq!(economy.columns[0].free_exp_total, 453.0);
        assert_eq!(economy.columns[1].ship_exp_earned, 2985.0);
        assert_eq!(economy.columns[1].free_exp_total, 747.0);
    }

    #[test]
    fn ceil_ignores_binary_noise_but_keeps_real_fractions() {
        assert_eq!(ceil(984.0000000000001), 984.0);
        assert_eq!(ceil(973.0000000000001), 973.0);
        assert_eq!(ceil(984.5), 985.0);
        assert_eq!(ceil(984.0000001), 985.0);
    }

    #[test]
    fn ceil_is_used_for_each_display_line() {
        // 155242 * 0.4 = 62096.8 -> 62097; 232863 * 0.4 = 93145.2 -> 93146.
        let economy = BattleEconomy::parse(&estuary_private_data()).expect("economy");
        assert_eq!(economy.columns[0].credits_bonus, 62097.0);
        assert_eq!(economy.columns[1].credits_bonus, 93146.0);
    }
}
