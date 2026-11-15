use std::path::Path;

use serde::Serialize;
use serde_json::Value;
use thiserror::Error;

/// Field positions in the compact `playersPublicInfo` arrays, taken from the
/// client constants published for the current CN build (15.10.0.x). They are
/// intentionally centralized: a future game update can change them.
const PUBLIC_ACCOUNT_ID: usize = 0;
const PUBLIC_NAME: usize = 1;
const PUBLIC_CLAN_TAG: usize = 3;
const PUBLIC_TEAM_ID: usize = 6;
const PUBLIC_SHIP_ID: usize = 7;
const PUBLIC_IS_ALIVE: usize = 21;
const PUBLIC_LIFE_TIME_SEC: usize = 22;
const PUBLIC_KILLS: usize = 32;
const PUBLIC_MAX_HEALTH: usize = 15;
const PUBLIC_REMAINED_HP: usize = 20;
const PUBLIC_DISTANCE: usize = 23;
const PUBLIC_CAPTURE_POINTS: usize = 24;
const PUBLIC_DROPPED_CAPTURE_POINTS: usize = 25;
const PUBLIC_SCOUTING_DAMAGE: usize = 424;
const PUBLIC_RAW_EXP: usize = 415;
const PUBLIC_EXP: usize = 416;
const PUBLIC_DAMAGE: usize = 438;

/// Positions in the compact `commonList` array.
const COMMON_WINNER_TEAM_ID: usize = 3;
const COMMON_DURATION_SEC: usize = 8;

/// `privateDataList[7]` is the base economics array:
/// credits, credits penalty, exp penalty, exp, credits compensation.
const PRIVATE_INIT_ECONOMICS: usize = 7;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BattleResults {
    pub winner_team_id: Option<u32>,
    pub duration_sec: Option<u32>,
    pub players: Vec<BattleResultPlayer>,
    pub economy: Option<BattleEconomy>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BattleEconomy {
    pub credits: f64,
    pub credits_penalty: f64,
    pub exp_penalty: f64,
    pub exp: f64,
    pub credits_compensation: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BattleResultPlayer {
    pub account_id: i64,
    pub name: String,
    pub clan_tag: Option<String>,
    pub team_id: u32,
    pub ship_id: i64,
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

#[derive(Debug, Error)]
pub enum ReplayResultsError {
    #[error("replay could not be read: {0}")]
    Replay(String),
    #[error("replay does not contain battle results")]
    Missing,
    #[error("battle results are malformed: {0}")]
    Format(String),
}

/// Read the settlement payload embedded in a completed `.wowsreplay`.
///
/// The replay container is parsed by `wows_replays` (MIT). The packet stream
/// then contains one plain JSON object with `commonList` and
/// `playersPublicInfo`; extracting that object avoids the much heavier
/// entity/scene analyzer.
pub fn read_battle_results(path: &Path) -> Result<BattleResults, ReplayResultsError> {
    if !path.is_file() {
        return Err(ReplayResultsError::Replay(format!(
            "file not found: {}",
            path.display()
        )));
    }

    let replay = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        wows_replays::ReplayFile::from_file(path)
    }))
    .map_err(|_| ReplayResultsError::Replay("replay parser panicked".into()))?
    .map_err(|error| ReplayResultsError::Replay(error.to_string()))?;

    let value = extract_results_json(&replay.packet_data).ok_or(ReplayResultsError::Missing)?;
    map_results(&value)
}

fn extract_results_json(packet_data: &[u8]) -> Option<Value> {
    let text = String::from_utf8_lossy(packet_data);
    let key = "\"playersPublicInfo\"";
    let key_position = text.find(key)?;
    let start_min = key_position.saturating_sub(300_000);

    let mut tried = 0usize;
    for start in (start_min..key_position).rev() {
        if text.as_bytes()[start] != b'{' {
            continue;
        }
        tried += 1;
        if tried > 20_000 {
            break;
        }
        let Some(end) = matching_brace(&text, start) else {
            continue;
        };
        if end <= key_position {
            continue;
        }
        let Ok(value) = serde_json::from_str::<Value>(&text[start..=end]) else {
            continue;
        };
        if value.get("playersPublicInfo").is_some() {
            return Some(value);
        }
    }
    None
}

fn matching_brace(text: &str, start: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;

    for (offset, byte) in bytes[start..].iter().enumerate() {
        let index = start + offset;
        if in_string {
            if escaped {
                escaped = false;
            } else if *byte == b'\\' {
                escaped = true;
            } else if *byte == b'"' {
                in_string = false;
            }
            continue;
        }
        match *byte {
            b'"' => in_string = true,
            b'{' => depth += 1,
            b'}' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(index);
                }
            }
            _ => {}
        }
    }
    None
}

fn map_results(value: &Value) -> Result<BattleResults, ReplayResultsError> {
    let common = value.get("commonList").and_then(Value::as_array);
    let players = value
        .get("playersPublicInfo")
        .and_then(Value::as_object)
        .ok_or(ReplayResultsError::Missing)?;

    let mut mapped = Vec::with_capacity(players.len());
    for (key, value) in players {
        let Ok(array) = serde_json::from_value::<Vec<Value>>(value.clone()) else {
            continue;
        };
        let account_id = array
            .get(PUBLIC_ACCOUNT_ID)
            .and_then(Value::as_i64)
            .or_else(|| key.parse::<i64>().ok())
            .unwrap_or_default();
        let name = array
            .get(PUBLIC_NAME)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let clan_tag = array
            .get(PUBLIC_CLAN_TAG)
            .and_then(Value::as_str)
            .filter(|tag| !tag.trim().is_empty())
            .map(str::to_string);

        mapped.push(BattleResultPlayer {
            account_id,
            name,
            clan_tag,
            team_id: array
                .get(PUBLIC_TEAM_ID)
                .and_then(Value::as_u64)
                .unwrap_or_default() as u32,
            ship_id: array
                .get(PUBLIC_SHIP_ID)
                .and_then(Value::as_i64)
                .unwrap_or_default(),
            damage: number(&array, PUBLIC_DAMAGE),
            kills: number(&array, PUBLIC_KILLS),
            exp: number(&array, PUBLIC_EXP),
            raw_exp: number(&array, PUBLIC_RAW_EXP),
            is_alive: array
                .get(PUBLIC_IS_ALIVE)
                .and_then(Value::as_bool)
                .unwrap_or_default(),
            max_health: number(&array, PUBLIC_MAX_HEALTH),
            remained_hp: number(&array, PUBLIC_REMAINED_HP),
            life_time_sec: number(&array, PUBLIC_LIFE_TIME_SEC),
            distance: number(&array, PUBLIC_DISTANCE),
            capture_points: number(&array, PUBLIC_CAPTURE_POINTS),
            dropped_capture_points: number(&array, PUBLIC_DROPPED_CAPTURE_POINTS),
            scouting_damage: number(&array, PUBLIC_SCOUTING_DAMAGE),
        });
    }

    let economy = value
        .get("privateDataList")
        .and_then(Value::as_array)
        .and_then(|list| list.get(PRIVATE_INIT_ECONOMICS))
        .and_then(Value::as_array)
        .map(|economics| BattleEconomy {
            credits: economics
                .first()
                .and_then(Value::as_f64)
                .unwrap_or_default(),
            credits_penalty: economics.get(1).and_then(Value::as_f64).unwrap_or_default(),
            exp_penalty: economics.get(2).and_then(Value::as_f64).unwrap_or_default(),
            exp: economics.get(3).and_then(Value::as_f64).unwrap_or_default(),
            credits_compensation: economics.get(4).and_then(Value::as_f64).unwrap_or_default(),
        });

    mapped.sort_by(|left, right| {
        left.team_id
            .cmp(&right.team_id)
            .then_with(|| right.damage.total_cmp(&left.damage))
    });

    Ok(BattleResults {
        winner_team_id: common
            .and_then(|array| array.get(COMMON_WINNER_TEAM_ID))
            .and_then(Value::as_u64)
            .map(|value| value as u32),
        duration_sec: common
            .and_then(|array| array.get(COMMON_DURATION_SEC))
            .and_then(Value::as_u64)
            .map(|value| value as u32),
        players: mapped,
        economy,
    })
}

fn number(array: &[Value], index: usize) -> f64 {
    array.get(index).and_then(Value::as_f64).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn sample_results() -> Value {
        let mut player = vec![json!(0); 439];
        player[PUBLIC_ACCOUNT_ID] = json!(7047892805_i64);
        player[PUBLIC_NAME] = json!("宝贝制造者");
        player[PUBLIC_CLAN_TAG] = json!("HHJD");
        player[PUBLIC_TEAM_ID] = json!(0);
        player[PUBLIC_SHIP_ID] = json!(4179539728_i64);
        player[PUBLIC_IS_ALIVE] = json!(true);
        player[PUBLIC_KILLS] = json!(1);
        player[PUBLIC_RAW_EXP] = json!(938);
        player[PUBLIC_EXP] = json!(1407);
        player[PUBLIC_DAMAGE] = json!(48149);

        json!({
            "commonList": [4379051665482853_i64, 4093, 1794729118, 0, 1, 0, "regular", 35, 795],
            "playersPublicInfo": { "7047892805": player }
        })
    }

    #[test]
    fn maps_common_and_player_fields() {
        let results = map_results(&sample_results()).expect("results");
        assert_eq!(results.winner_team_id, Some(0));
        assert_eq!(results.duration_sec, Some(795));
        assert_eq!(results.players.len(), 1);
        let player = &results.players[0];
        assert_eq!(player.account_id, 7047892805);
        assert_eq!(player.name, "宝贝制造者");
        assert_eq!(player.clan_tag.as_deref(), Some("HHJD"));
        assert_eq!(player.team_id, 0);
        assert_eq!(player.ship_id, 4179539728);
        assert_eq!(player.damage, 48149.0);
        assert_eq!(player.kills, 1.0);
        assert_eq!(player.exp, 1407.0);
        assert!(player.is_alive);
    }

    #[test]
    fn extracts_a_json_object_surrounded_by_packet_bytes() {
        let results = sample_results();
        let mut packet = b"\x12binary".to_vec();
        packet.extend_from_slice(results.to_string().as_bytes());
        packet.extend_from_slice(b"\x00trailing");
        let extracted = extract_results_json(&packet).expect("extracted");
        assert_eq!(extracted["commonList"][8], 795);
        assert_eq!(extracted["playersPublicInfo"]["7047892805"][438], 48149);
    }
}
