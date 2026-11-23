//! Settlement data extracted from a completed `.wowsreplay`.
//!
//! The replay container is parsed by `wows_replays`; the packet stream contains
//! one JSON object with `commonList` / `playersPublicInfo`. The `PUBLIC_*`
//! indices below are client-build-specific and are the first thing to check
//! after a game update.

use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

mod economy;

pub use economy::{BattleEconomy, BonusLine, EconomyColumn, EconomySummary, ExpenseLine};

/// Field positions in the compact `playersPublicInfo` arrays, taken from the
/// client constants published for the current CN build (15.10.0.x). They are
/// intentionally centralized: a future game update can change them.
const PUBLIC_ACCOUNT_ID: usize = 0;
const PUBLIC_NAME: usize = 1;
const PUBLIC_CLAN_TAG: usize = 3;
const PUBLIC_TEAM_ID: usize = 6;
const PUBLIC_SHIP_ID: usize = 7;
const PUBLIC_PREBATTLE_ID: usize = 8;
const PUBLIC_ACHIEVEMENTS: usize = 10;
const PUBLIC_MAX_HEALTH: usize = 15;
const PUBLIC_REMAINED_HP: usize = 20;
const PUBLIC_IS_ALIVE: usize = 21;
const PUBLIC_LIFE_TIME_SEC: usize = 22;
const PUBLIC_DISTANCE: usize = 23;
const PUBLIC_KILLS: usize = 32;
const PUBLIC_SHOTS_MAIN_AP: usize = 35;
const PUBLIC_SHOTS_MAIN_CS: usize = 36;
const PUBLIC_SHOTS_MAIN_HE: usize = 37;
const PUBLIC_SHOTS_ATBA_AP: usize = 38;
const PUBLIC_SHOTS_ATBA_CS: usize = 39;
const PUBLIC_SHOTS_ATBA_HE: usize = 40;
const PUBLIC_SHOTS_TPD: usize = 44;
const PUBLIC_SHOTS_DBOMB: usize = 63;
const PUBLIC_SHOTS_DBOMB_AIRSUPPORT: usize = 49;
const PUBLIC_SHOTS_ADBOMB: usize = 62;
const PUBLIC_HITS_MAIN_AP: usize = 68;
const PUBLIC_HITS_MAIN_CS: usize = 69;
const PUBLIC_HITS_MAIN_HE: usize = 70;
const PUBLIC_HITS_ATBA_AP: usize = 71;
const PUBLIC_HITS_ATBA_CS: usize = 72;
const PUBLIC_HITS_ATBA_HE: usize = 73;
const PUBLIC_HITS_TPD: usize = 77;
const PUBLIC_HITS_BOMB: usize = 78;
const PUBLIC_HITS_TBOMB: usize = 82;
const PUBLIC_HITS_FIRE: usize = 87;
const PUBLIC_HITS_FLOOD: usize = 88;
const PUBLIC_HITS_DBOMB: usize = 89;
const PUBLIC_HITS_ROCKET: usize = 90;
const PUBLIC_HITS_SKIP: usize = 94;
const PUBLIC_HITS_DBOMB_AIRSUPPORT: usize = 98;
const PUBLIC_HITS_MISSILE: usize = 101;
const PUBLIC_HITS_PHASER_LASER: usize = 102;
const PUBLIC_HITS_PHASER_LASER_SPLASH: usize = 103;
const PUBLIC_RECEIVED_HITS_MAIN_AP: usize = 104;
const PUBLIC_RECEIVED_HITS_MAIN_CS: usize = 105;
const PUBLIC_RECEIVED_HITS_MAIN_HE: usize = 106;
const PUBLIC_RECEIVED_HITS_ATBA_AP: usize = 107;
const PUBLIC_RECEIVED_HITS_ATBA_CS: usize = 108;
const PUBLIC_RECEIVED_HITS_ATBA_HE: usize = 109;
const PUBLIC_RECEIVED_HITS_TPD: usize = 113;
const PUBLIC_RECEIVED_HITS_BOMB: usize = 114;
const PUBLIC_RECEIVED_HITS_TBOMB: usize = 118;
const PUBLIC_RECEIVED_HITS_FIRE: usize = 123;
const PUBLIC_RECEIVED_HITS_FLOOD: usize = 124;
const PUBLIC_RECEIVED_HITS_DBOMB: usize = 128;
const PUBLIC_RECEIVED_HITS_ROCKET: usize = 129;
const PUBLIC_RECEIVED_HITS_SKIP: usize = 133;
const PUBLIC_RECEIVED_HITS_MISSILE: usize = 138;
const PUBLIC_DAMAGE_MAIN_AP: usize = 160;
const PUBLIC_DAMAGE_MAIN_CS: usize = 161;
const PUBLIC_DAMAGE_MAIN_HE: usize = 162;
const PUBLIC_DAMAGE_ATBA_AP: usize = 163;
const PUBLIC_DAMAGE_ATBA_CS: usize = 164;
const PUBLIC_DAMAGE_ATBA_HE: usize = 165;
const PUBLIC_DAMAGE_TPD_NORMAL: usize = 169;
const PUBLIC_DAMAGE_TPD_DEEP: usize = 170;
const PUBLIC_DAMAGE_TPD_ALTER: usize = 171;
const PUBLIC_DAMAGE_BOMB: usize = 172;
const PUBLIC_DAMAGE_TBOMB: usize = 176;
const PUBLIC_DAMAGE_RAM: usize = 180;
const PUBLIC_DAMAGE_FIRE: usize = 181;
const PUBLIC_DAMAGE_FLOOD: usize = 182;
const PUBLIC_DAMAGE_DBOMB_DIRECT: usize = 183;
const PUBLIC_DAMAGE_DBOMB_SPLASH: usize = 184;
const PUBLIC_DAMAGE_ROCKET: usize = 186;
const PUBLIC_DAMAGE_SKIP: usize = 190;
const PUBLIC_DAMAGE_WAVE: usize = 194;
const PUBLIC_DAMAGE_CHARGE_LASER: usize = 195;
const PUBLIC_DAMAGE_PULSE_LASER: usize = 196;
const PUBLIC_DAMAGE_AXIS_LASER: usize = 197;
const PUBLIC_DAMAGE_PHASER_LASER: usize = 198;
const PUBLIC_DAMAGE_PHASER_LASER_SPLASH: usize = 199;
const PUBLIC_DAMAGE_EVENT_1: usize = 200;
const PUBLIC_DAMAGE_EVENT_2: usize = 201;
const PUBLIC_DAMAGE_EVENT_3: usize = 202;
const PUBLIC_DAMAGE_DBOMB_AIRSUPPORT: usize = 203;
const PUBLIC_DAMAGE_ADBOMB: usize = 204;
const PUBLIC_DAMAGE_MISSILE: usize = 205;
const PUBLIC_RECEIVED_DAMAGE_MAIN_AP: usize = 206;
const PUBLIC_RECEIVED_DAMAGE_MAIN_CS: usize = 207;
const PUBLIC_RECEIVED_DAMAGE_MAIN_HE: usize = 208;
const PUBLIC_RECEIVED_DAMAGE_TPD_NORMAL: usize = 209;
const PUBLIC_RECEIVED_DAMAGE_TPD_DEEP: usize = 210;
const PUBLIC_RECEIVED_DAMAGE_TPD_ALTER: usize = 211;
const PUBLIC_RECEIVED_DAMAGE_BOMB: usize = 212;
const PUBLIC_RECEIVED_DAMAGE_TBOMB: usize = 216;
const PUBLIC_RECEIVED_DAMAGE_RAM: usize = 220;
const PUBLIC_RECEIVED_DAMAGE_ATBA_AP: usize = 221;
const PUBLIC_RECEIVED_DAMAGE_ATBA_CS: usize = 222;
const PUBLIC_RECEIVED_DAMAGE_ATBA_HE: usize = 223;
const PUBLIC_RECEIVED_DAMAGE_FIRE: usize = 227;
const PUBLIC_RECEIVED_DAMAGE_FLOOD: usize = 228;
const PUBLIC_RECEIVED_DAMAGE_EVENT: usize = 229;
const PUBLIC_RECEIVED_DAMAGE_PHASER_LASER: usize = 232;
const PUBLIC_RECEIVED_DAMAGE_PHASER_LASER_SPLASH: usize = 233;
const PUBLIC_RECEIVED_DAMAGE_SEA_MINE: usize = 235;
const PUBLIC_RECEIVED_DAMAGE_SPECIAL: usize = 236;
const PUBLIC_RECEIVED_DAMAGE_DBOMB: usize = 237;
const PUBLIC_RECEIVED_DAMAGE_ROCKET: usize = 238;
const PUBLIC_RECEIVED_DAMAGE_SKIP: usize = 242;
const PUBLIC_RECEIVED_DAMAGE_DBOMB_AIRSUPPORT: usize = 246;
const PUBLIC_RECEIVED_DAMAGE_ADBOMB: usize = 247;
const PUBLIC_RECEIVED_DAMAGE_MISSILE: usize = 248;
const PUBLIC_RECEIVED_MODULE_BREAKS_ARTILLERY: usize = 284;
const PUBLIC_RECEIVED_MODULE_BREAKS_TORPEDO: usize = 285;
const PUBLIC_RECEIVED_MODULE_BREAKS_ATBA: usize = 286;
const PUBLIC_RECEIVED_MODULE_BREAKS_AIR_DEFENSE: usize = 287;
const PUBLIC_RECEIVED_MODULE_BREAKS_DEPTH_CHARGE: usize = 288;
const PUBLIC_PLANES_KILLED_BY_SHIP: usize = 292;
const PUBLIC_PLANES_KILLED_BY_PLANE: usize = 293;
const PUBLIC_PLANES_LOST: usize = 490;
const PUBLIC_RAW_EXP: usize = 415;
const PUBLIC_EXP: usize = 416;
const PUBLIC_INTERACTIONS: usize = 417;
const PUBLIC_KILLER_ACCOUNT: usize = 420;
const PUBLIC_KILLER_SHIP: usize = 421;
const PUBLIC_KILLER_WEAPON: usize = 422;
const PUBLIC_SCOUTING_DAMAGE: usize = 424;
const PUBLIC_CAPTURE_POINTS: usize = 426;
const PUBLIC_DROPPED_CAPTURE_POINTS: usize = 427;
const PUBLIC_AGRO_ART: usize = 428;
const PUBLIC_AGRO_TPD: usize = 429;
const PUBLIC_AGRO_AIR: usize = 430;
const PUBLIC_AGRO_DBOMB: usize = 431;
const PUBLIC_TEAM_CAPTURED_POINTS: usize = 432;
const PUBLIC_TEAM_DROPPED_POINTS: usize = 433;
const PUBLIC_DAMAGE_AIRDEFENSE: usize = 434;
const PUBLIC_DAMAGE_PLANES_BY_PLANE: usize = 435;
const PUBLIC_DAMAGE: usize = 438;
const PUBLIC_FIRST_PLANES_SPOTTED_BY_SHIP: usize = 28;
const PUBLIC_FIRST_PLANES_SPOTTED_BY_PLANE: usize = 29;
const PUBLIC_VICTORY_POINTS_START: usize = 443;
const PUBLIC_VICTORY_POINTS_END: usize = 477;

/// Positions in the compact `commonList` array.
const COMMON_START_DT: usize = 2;
const COMMON_WINNER_TEAM_ID: usize = 3;
const COMMON_FINISH_REASON: usize = 4;
const COMMON_DURATION_SEC: usize = 8;
const COMMON_GAME_MODE: usize = 12;

/// Interaction array indices (per-enemy matrix).
const INTERACTION_IS_KILLED: usize = 2;
const INTERACTION_HITS_START: usize = 3;
const INTERACTION_HITS_END: usize = 38;
/// Parent `damage_*` fields in the per-enemy matrix. The `_avia`, `_alt`,
/// `_airsupport` and `_manual` children are already counted by their parent;
/// `damage_adbomb` duplicates the airsupport depth bomb and shields are not
/// hull damage. Summing this list reproduces `public[438]` in all 30 samples.
const INTERACTION_DAMAGE_PARENTS: &[usize] = &[
    49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 65, 66, 70, 71, 72, 73, 74, 75, 76, 80, 84,
    85, 86, 87, 88, 89, 90, 91, 92, 94,
];

/// Ribbon counters appended after the victory-point block. Includes
/// `SHOT_DOWN_MISSILE` at 549 for completeness.
const RIBBONS: &[(usize, &str)] = &[
    (493, "RIBBON_MAIN_CALIBER"),
    (494, "RIBBON_TORPEDO"),
    (495, "RIBBON_BOMB"),
    (496, "RIBBON_PLANE"),
    (497, "RIBBON_CRIT"),
    (498, "RIBBON_FRAG"),
    (499, "RIBBON_BURN"),
    (500, "RIBBON_FLOOD"),
    (501, "RIBBON_CITADEL"),
    (502, "RIBBON_BASE_DEFENSE"),
    (503, "RIBBON_BASE_CAPTURE"),
    (504, "RIBBON_BASE_CAPTURE_ASSIST"),
    (505, "RIBBON_SUPPRESSED"),
    (506, "RIBBON_SECONDARY_CALIBER"),
    (507, "RIBBON_MAIN_CALIBER_OVER_PENETRATION"),
    (508, "RIBBON_MAIN_CALIBER_PENETRATION"),
    (509, "RIBBON_MAIN_CALIBER_NO_PENETRATION"),
    (510, "RIBBON_MAIN_CALIBER_RICOCHET"),
    (511, "RIBBON_BUILDING_KILL"),
    (512, "RIBBON_DETECTED"),
    (513, "RIBBON_BOMB_OVER_PENETRATION"),
    (514, "RIBBON_BOMB_PENETRATION"),
    (515, "RIBBON_BOMB_NO_PENETRATION"),
    (516, "RIBBON_BOMB_RICOCHET"),
    (517, "RIBBON_ROCKET"),
    (518, "RIBBON_ROCKET_PENETRATION"),
    (519, "RIBBON_ROCKET_NO_PENETRATION"),
    (520, "RIBBON_SPLANE"),
    (521, "RIBBON_BULGE"),
    (522, "RIBBON_BOMB_BULGE"),
    (523, "RIBBON_ROCKET_BULGE"),
    (524, "RIBBON_DBOMB"),
    (525, "RIBBON_ACOUSTIC_HIT"),
    (526, "RIBBON_DROP"),
    (527, "RIBBON_ROCKET_RICOCHET"),
    (528, "RIBBON_ROCKET_OVER_PENETRATION"),
    (529, "RIBBON_WAVE_KILL_TORPEDO"),
    (530, "RIBBON_WAVE_CUT_WAVE"),
    (531, "RIBBON_WAVE_HIT_VEHICLE"),
    (532, "RIBBON_ACOUSTIC_HIT_VEHICLE_NEW"),
    (533, "RIBBON_ACOUSTIC_HIT_VEHICLE_CURR"),
    (534, "RIBBON_ACOUSTIC_HIT_VEHICLE_BLOCK"),
    (535, "RIBBON_ACID"),
    (536, "RIBBON_DBOMB_FULL_DAMAGE"),
    (537, "RIBBON_DBOMB_PARTIAL_DAMAGE"),
    (538, "RIBBON_MINE"),
    (539, "RIBBON_DEMINING_MINE"),
    (540, "RIBBON_DEMINING_MINEFIELD"),
    (541, "RIBBON_TORPEDO_PHOTON_HIT"),
    (542, "RIBBON_TORPEDO_PHOTON_SPLASH"),
    (543, "RIBBON_AIM_PULSE_TORPEDO_PHOTON"),
    (544, "RIBBON_PHASER_LASER"),
    (545, "RIBBON_SHIELD_HIT"),
    (546, "RIBBON_SHIELD_REMOVED"),
    (547, "RIBBON_ASSIST"),
    (548, "RIBBON_MISSILE"),
    (549, "SHOT_DOWN_MISSILE"),
];

/// Parsed settlement data for one completed battle.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BattleResults {
    pub account_id: i64,
    pub winner_team_id: Option<u32>,
    pub duration_sec: Option<u32>,
    /// Battle start as a Unix timestamp (seconds).
    pub start_time: Option<i64>,
    pub finish_reason: Option<u32>,
    pub game_mode: Option<u32>,
    /// Replay metadata map path, e.g. `spaces/46_Estuary`.
    pub map_name: Option<String>,
    /// Replay metadata game type, e.g. `RandomBattle`.
    pub battle_type: Option<String>,
    pub players: Vec<BattleResultPlayer>,
    pub self_report: Option<SelfReport>,
    pub economy: Option<BattleEconomy>,
}

/// One player row in the public results table.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BattleResultPlayer {
    pub account_id: i64,
    pub name: String,
    pub clan_tag: Option<String>,
    pub team_id: u32,
    pub ship_id: i64,
    /// Non-zero pre-battle/division id shared by platoon members.
    pub division_id: Option<i64>,
    pub damage: f64,
    pub kills: f64,
    /// `exp` includes the win bonus in this client build.
    pub exp: f64,
    /// `raw_exp` is the pre-bonus value.
    pub raw_exp: f64,
    pub is_alive: bool,
    pub max_health: f64,
    pub remained_hp: f64,
    pub life_time_sec: f64,
    pub distance: f64,
    /// Capture / defense points (426 / 427 in 15.10).
    pub capture_points: f64,
    pub dropped_capture_points: f64,
    pub scouting_damage: f64,
    pub planes_killed: f64,
    pub achievements: Vec<BattleAchievement>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BattleAchievement {
    pub id: u64,
    pub count: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponReport {
    pub hits: f64,
    pub damage: f64,
    pub shots: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatteryReport {
    pub hits: f64,
    pub damage: f64,
    pub shots: f64,
    pub he: WeaponReport,
    pub ap: WeaponReport,
    pub sap: WeaponReport,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AirstrikeReport {
    pub hits: f64,
    pub damage: f64,
    pub bombs_released: f64,
    pub depth: WeaponReport,
    pub bombs: WeaponReport,
    pub torpedoes: WeaponReport,
    pub rockets: WeaponReport,
    pub skip: WeaponReport,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CounterReport {
    pub count: f64,
    pub damage: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DamageLine {
    /// Internal damage-source key (`missile`, `fire`, ...).
    /// Internal damage-source key (`missile`, `fire`, ...).
    pub key: String,
    /// Client localization key for the row label (empty when none exists).
    pub label_key: String,
    pub hits: f64,
    pub damage: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReceivedReport {
    pub total: f64,
    pub guns: BatteryReport,
    pub torpedoes: WeaponReport,
    pub bombs: WeaponReport,
    pub torpedo_bombs: WeaponReport,
    pub rockets: WeaponReport,
    pub skip_bombs: WeaponReport,
    pub depth_bombs: WeaponReport,
    pub fire: CounterReport,
    pub flood: CounterReport,
    pub ram_damage: f64,
    pub other: Vec<DamageLine>,
    pub modules: f64,
    pub aa_modules: f64,
    pub planes_lost: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InteractionReport {
    pub account_id: i64,
    pub damage: f64,
    pub hits: f64,
    pub killed: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KillerReport {
    pub account_id: i64,
    /// Per-battle vehicle entity id; the ship type id comes from the player row.
    pub vehicle_id: i64,
    /// Damage source id. The client prints it by looking up the
    /// `IDS_BATTLE_STATS_DAMAGED_BY_<weapon>` sentence, so the settlement page
    /// reads that string from the client (or from the generated
    /// `game-texts.json` snapshot shipped with a release); ids without a
    /// sentence fall back to the client's generic `_0`.
    pub weapon: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RibbonCount {
    /// `RIBBON_*` key; its label is `IDS_RIBBON_RIBBON_<key>` in the bundle.
    pub key: String,
    pub count: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelfReport {
    pub damage: f64,
    pub main_battery: BatteryReport,
    pub secondary: BatteryReport,
    pub torpedo: WeaponReport,
    pub airstrike: AirstrikeReport,
    pub fire: CounterReport,
    pub flood: CounterReport,
    pub ram_damage: f64,
    /// Everything not covered by the direct-fire groups above.
    pub other_damage: f64,
    /// The part of `other_damage` not explained by fire/flood/ram/extra.
    pub other_remainder: f64,
    pub extra_damage: Vec<DamageLine>,
    pub damage_to_planes: f64,
    pub damage_air_defense: f64,
    pub damage_planes_by_plane: f64,
    pub ships_killed: f64,
    pub ships_damaged: f64,
    pub planes_killed: f64,
    pub planes_killed_by_ship: f64,
    pub planes_killed_by_plane: f64,
    pub scouting_damage: f64,
    pub potential_damage: f64,
    pub planes_spotted: f64,
    pub capture_points: f64,
    pub team_capture_points: f64,
    pub defense_points: f64,
    pub team_defense_points: f64,
    pub victory_points: f64,
    pub life_time_sec: f64,
    pub distance: f64,
    pub received: ReceivedReport,
    pub ribbons: Vec<RibbonCount>,
    pub interactions: Vec<InteractionReport>,
    pub killer: Option<KillerReport>,
    pub achievements: Vec<BattleAchievement>,
}

/// Errors from reading or decoding a replay's settlement payload.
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
    if path
        .extension()
        .and_then(std::ffi::OsStr::to_str)
        .is_some_and(|extension| extension.eq_ignore_ascii_case("wowsreplay"))
        && path.with_extension("wowsreplay.temp").is_file()
    {
        return Err(ReplayResultsError::Replay(
            "回放尚未完成（仍存在 .wowsreplay.temp 临时文件）".into(),
        ));
    }

    let replay = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        wows_replays::ReplayFile::from_file(path)
    }))
    .map_err(|_| ReplayResultsError::Replay("replay parser panicked".into()))?
    .map_err(|error| ReplayResultsError::Replay(error.to_string()))?;

    let value = extract_results_json(&replay.packet_data).ok_or(ReplayResultsError::Missing)?;
    let meta = serde_json::from_str::<Value>(&replay.raw_meta).unwrap_or(Value::Null);
    map_results(&value, &meta)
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

fn map_results(value: &Value, meta: &Value) -> Result<BattleResults, ReplayResultsError> {
    let common = value.get("commonList").and_then(Value::as_array);
    let players = value
        .get("playersPublicInfo")
        .and_then(Value::as_object)
        .ok_or(ReplayResultsError::Missing)?;
    let account_id = value
        .get("accountDBID")
        .and_then(Value::as_i64)
        .unwrap_or_default();

    let mut mapped = Vec::with_capacity(players.len());
    for (key, value) in players {
        let Ok(array) = serde_json::from_value::<Vec<Value>>(value.clone()) else {
            continue;
        };
        mapped.push(map_player(&array, key));
    }

    let self_report = players
        .get(&account_id.to_string())
        .and_then(|value| serde_json::from_value::<Vec<Value>>(value.clone()).ok())
        .map(|array| map_self_report(&array));

    mapped.sort_by(|left, right| {
        left.team_id
            .cmp(&right.team_id)
            .then_with(|| right.damage.total_cmp(&left.damage))
    });

    Ok(BattleResults {
        account_id,
        winner_team_id: common
            .and_then(|array| array.get(COMMON_WINNER_TEAM_ID))
            .and_then(Value::as_u64)
            .map(|value| value as u32),
        duration_sec: common
            .and_then(|array| array.get(COMMON_DURATION_SEC))
            .and_then(Value::as_u64)
            .map(|value| value as u32),
        start_time: common
            .and_then(|array| array.get(COMMON_START_DT))
            .and_then(Value::as_i64),
        finish_reason: common
            .and_then(|array| array.get(COMMON_FINISH_REASON))
            .and_then(Value::as_u64)
            .map(|value| value as u32),
        game_mode: common
            .and_then(|array| array.get(COMMON_GAME_MODE))
            .and_then(Value::as_u64)
            .map(|value| value as u32),
        map_name: meta
            .get("mapName")
            .and_then(Value::as_str)
            .map(str::to_string),
        battle_type: meta
            .get("gameType")
            .and_then(Value::as_str)
            .map(str::to_string),
        players: mapped,
        self_report,
        economy: BattleEconomy::parse(value),
    })
}

fn map_player(array: &[Value], key: &str) -> BattleResultPlayer {
    let account_id = array
        .get(PUBLIC_ACCOUNT_ID)
        .and_then(Value::as_i64)
        .or_else(|| key.parse::<i64>().ok())
        .unwrap_or_default();
    let clan_tag = array
        .get(PUBLIC_CLAN_TAG)
        .and_then(Value::as_str)
        .filter(|tag| !tag.trim().is_empty())
        .map(str::to_string);

    let division_id = number_i64(array, PUBLIC_PREBATTLE_ID);

    BattleResultPlayer {
        account_id,
        name: array
            .get(PUBLIC_NAME)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        clan_tag,
        team_id: array
            .get(PUBLIC_TEAM_ID)
            .and_then(Value::as_u64)
            .unwrap_or_default() as u32,
        ship_id: number_i64(array, PUBLIC_SHIP_ID),
        division_id: (division_id > 0).then_some(division_id),
        damage: number(array, PUBLIC_DAMAGE),
        kills: number(array, PUBLIC_KILLS),
        exp: number(array, PUBLIC_EXP),
        raw_exp: number(array, PUBLIC_RAW_EXP),
        is_alive: truthy(array.get(PUBLIC_IS_ALIVE)),
        max_health: number(array, PUBLIC_MAX_HEALTH),
        remained_hp: number(array, PUBLIC_REMAINED_HP),
        life_time_sec: number(array, PUBLIC_LIFE_TIME_SEC),
        distance: number(array, PUBLIC_DISTANCE),
        capture_points: number(array, PUBLIC_CAPTURE_POINTS),
        dropped_capture_points: number(array, PUBLIC_DROPPED_CAPTURE_POINTS),
        scouting_damage: number(array, PUBLIC_SCOUTING_DAMAGE),
        planes_killed: number(array, PUBLIC_PLANES_KILLED_BY_SHIP)
            + number(array, PUBLIC_PLANES_KILLED_BY_PLANE),
        achievements: achievements(array),
    }
}

fn map_self_report(array: &[Value]) -> SelfReport {
    let main_battery = battery(
        array,
        (
            PUBLIC_HITS_MAIN_HE,
            PUBLIC_DAMAGE_MAIN_HE,
            PUBLIC_SHOTS_MAIN_HE,
        ),
        (
            PUBLIC_HITS_MAIN_AP,
            PUBLIC_DAMAGE_MAIN_AP,
            PUBLIC_SHOTS_MAIN_AP,
        ),
        (
            PUBLIC_HITS_MAIN_CS,
            PUBLIC_DAMAGE_MAIN_CS,
            PUBLIC_SHOTS_MAIN_CS,
        ),
    );
    let secondary = battery(
        array,
        (
            PUBLIC_HITS_ATBA_HE,
            PUBLIC_DAMAGE_ATBA_HE,
            PUBLIC_SHOTS_ATBA_HE,
        ),
        (
            PUBLIC_HITS_ATBA_AP,
            PUBLIC_DAMAGE_ATBA_AP,
            PUBLIC_SHOTS_ATBA_AP,
        ),
        (
            PUBLIC_HITS_ATBA_CS,
            PUBLIC_DAMAGE_ATBA_CS,
            PUBLIC_SHOTS_ATBA_CS,
        ),
    );
    let torpedo = WeaponReport {
        hits: number(array, PUBLIC_HITS_TPD),
        damage: number(array, PUBLIC_DAMAGE_TPD_NORMAL)
            + number(array, PUBLIC_DAMAGE_TPD_DEEP)
            + number(array, PUBLIC_DAMAGE_TPD_ALTER),
        shots: number(array, PUBLIC_SHOTS_TPD),
    };
    let airstrike = AirstrikeReport {
        depth: WeaponReport {
            hits: number(array, PUBLIC_HITS_DBOMB) + number(array, PUBLIC_HITS_DBOMB_AIRSUPPORT),
            damage: number(array, PUBLIC_DAMAGE_DBOMB_DIRECT)
                + number(array, PUBLIC_DAMAGE_DBOMB_SPLASH)
                + number(array, PUBLIC_DAMAGE_DBOMB_AIRSUPPORT)
                + number(array, PUBLIC_DAMAGE_ADBOMB),
            shots: number(array, PUBLIC_SHOTS_DBOMB) + number(array, PUBLIC_SHOTS_DBOMB_AIRSUPPORT),
        },
        bombs: WeaponReport {
            hits: number(array, PUBLIC_HITS_BOMB),
            damage: number(array, PUBLIC_DAMAGE_BOMB),
            shots: 0.0,
        },
        torpedoes: WeaponReport {
            hits: number(array, PUBLIC_HITS_TBOMB),
            damage: number(array, PUBLIC_DAMAGE_TBOMB),
            shots: 0.0,
        },
        rockets: WeaponReport {
            hits: number(array, PUBLIC_HITS_ROCKET),
            damage: number(array, PUBLIC_DAMAGE_ROCKET),
            shots: 0.0,
        },
        skip: WeaponReport {
            hits: number(array, PUBLIC_HITS_SKIP),
            damage: number(array, PUBLIC_DAMAGE_SKIP),
            shots: 0.0,
        },
        bombs_released: number(array, PUBLIC_SHOTS_DBOMB)
            + number(array, PUBLIC_SHOTS_DBOMB_AIRSUPPORT)
            + number(array, PUBLIC_SHOTS_ADBOMB),
        hits: 0.0,
        damage: 0.0,
    };
    let airstrike = finalize_airstrike(airstrike);
    let fire = CounterReport {
        count: number(array, PUBLIC_HITS_FIRE),
        damage: number(array, PUBLIC_DAMAGE_FIRE),
    };
    let flood = CounterReport {
        count: number(array, PUBLIC_HITS_FLOOD),
        damage: number(array, PUBLIC_DAMAGE_FLOOD),
    };
    let ram_damage = number(array, PUBLIC_DAMAGE_RAM);
    let extra_damage = extra_damage_lines(array);

    let damage = number(array, PUBLIC_DAMAGE);
    let direct = main_battery.damage + secondary.damage + torpedo.damage + airstrike.damage;
    let other_damage = (damage - direct).max(0.0);
    let extra_sum: f64 = extra_damage.iter().map(|line| line.damage).sum();
    let other_remainder =
        (other_damage - fire.damage - flood.damage - ram_damage - extra_sum).max(0.0);

    let interactions = interactions(array);
    let ships_damaged = interactions
        .iter()
        .filter(|interaction| interaction.damage > 0.0)
        .count() as f64;

    let damage_air_defense = number(array, PUBLIC_DAMAGE_AIRDEFENSE);
    let damage_planes_by_plane = number(array, PUBLIC_DAMAGE_PLANES_BY_PLANE);

    SelfReport {
        damage,
        main_battery,
        secondary,
        torpedo,
        airstrike,
        fire,
        flood,
        ram_damage,
        other_damage,
        other_remainder,
        extra_damage,
        damage_to_planes: damage_air_defense + damage_planes_by_plane,
        damage_air_defense,
        damage_planes_by_plane,
        ships_killed: number(array, PUBLIC_KILLS),
        ships_damaged,
        planes_killed: number(array, PUBLIC_PLANES_KILLED_BY_SHIP)
            + number(array, PUBLIC_PLANES_KILLED_BY_PLANE),
        planes_killed_by_ship: number(array, PUBLIC_PLANES_KILLED_BY_SHIP),
        planes_killed_by_plane: number(array, PUBLIC_PLANES_KILLED_BY_PLANE),
        scouting_damage: number(array, PUBLIC_SCOUTING_DAMAGE),
        potential_damage: number(array, PUBLIC_AGRO_ART)
            + number(array, PUBLIC_AGRO_TPD)
            + number(array, PUBLIC_AGRO_AIR)
            + number(array, PUBLIC_AGRO_DBOMB),
        planes_spotted: number(array, PUBLIC_FIRST_PLANES_SPOTTED_BY_SHIP)
            + number(array, PUBLIC_FIRST_PLANES_SPOTTED_BY_PLANE),
        capture_points: number(array, PUBLIC_CAPTURE_POINTS),
        team_capture_points: number(array, PUBLIC_TEAM_CAPTURED_POINTS),
        defense_points: number(array, PUBLIC_DROPPED_CAPTURE_POINTS),
        team_defense_points: number(array, PUBLIC_TEAM_DROPPED_POINTS),
        victory_points: sum_range(
            array,
            PUBLIC_VICTORY_POINTS_START,
            PUBLIC_VICTORY_POINTS_END,
        ),
        life_time_sec: number(array, PUBLIC_LIFE_TIME_SEC),
        distance: number(array, PUBLIC_DISTANCE),
        received: received_report(array),
        ribbons: ribbons(array),
        interactions,
        killer: killer(array),
        achievements: achievements(array),
    }
}

fn finalize_airstrike(mut airstrike: AirstrikeReport) -> AirstrikeReport {
    airstrike.hits = airstrike.depth.hits
        + airstrike.bombs.hits
        + airstrike.torpedoes.hits
        + airstrike.rockets.hits
        + airstrike.skip.hits;
    airstrike.damage = airstrike.depth.damage
        + airstrike.bombs.damage
        + airstrike.torpedoes.damage
        + airstrike.rockets.damage
        + airstrike.skip.damage;
    airstrike
}

fn battery(
    array: &[Value],
    he: (usize, usize, usize),
    ap: (usize, usize, usize),
    sap: (usize, usize, usize),
) -> BatteryReport {
    let he = WeaponReport {
        hits: number(array, he.0),
        damage: number(array, he.1),
        shots: number(array, he.2),
    };
    let ap = WeaponReport {
        hits: number(array, ap.0),
        damage: number(array, ap.1),
        shots: number(array, ap.2),
    };
    let sap = WeaponReport {
        hits: number(array, sap.0),
        damage: number(array, sap.1),
        shots: number(array, sap.2),
    };
    BatteryReport {
        hits: he.hits + ap.hits + sap.hits,
        damage: he.damage + ap.damage + sap.damage,
        shots: he.shots + ap.shots + sap.shots,
        he,
        ap,
        sap,
    }
}

fn received_report(array: &[Value]) -> ReceivedReport {
    let he = WeaponReport {
        hits: number(array, PUBLIC_RECEIVED_HITS_MAIN_HE)
            + number(array, PUBLIC_RECEIVED_HITS_ATBA_HE),
        damage: number(array, PUBLIC_RECEIVED_DAMAGE_MAIN_HE)
            + number(array, PUBLIC_RECEIVED_DAMAGE_ATBA_HE),
        shots: 0.0,
    };
    let ap = WeaponReport {
        hits: number(array, PUBLIC_RECEIVED_HITS_MAIN_AP)
            + number(array, PUBLIC_RECEIVED_HITS_ATBA_AP),
        damage: number(array, PUBLIC_RECEIVED_DAMAGE_MAIN_AP)
            + number(array, PUBLIC_RECEIVED_DAMAGE_ATBA_AP),
        shots: 0.0,
    };
    let sap = WeaponReport {
        hits: number(array, PUBLIC_RECEIVED_HITS_MAIN_CS)
            + number(array, PUBLIC_RECEIVED_HITS_ATBA_CS),
        damage: number(array, PUBLIC_RECEIVED_DAMAGE_MAIN_CS)
            + number(array, PUBLIC_RECEIVED_DAMAGE_ATBA_CS),
        shots: 0.0,
    };
    let guns = BatteryReport {
        hits: he.hits + ap.hits + sap.hits,
        damage: he.damage + ap.damage + sap.damage,
        shots: 0.0,
        he,
        ap,
        sap,
    };
    let torpedoes = WeaponReport {
        hits: number(array, PUBLIC_RECEIVED_HITS_TPD),
        damage: number(array, PUBLIC_RECEIVED_DAMAGE_TPD_NORMAL)
            + number(array, PUBLIC_RECEIVED_DAMAGE_TPD_DEEP)
            + number(array, PUBLIC_RECEIVED_DAMAGE_TPD_ALTER),
        shots: 0.0,
    };
    let bombs = WeaponReport {
        hits: number(array, PUBLIC_RECEIVED_HITS_BOMB),
        damage: number(array, PUBLIC_RECEIVED_DAMAGE_BOMB),
        shots: 0.0,
    };
    let torpedo_bombs = WeaponReport {
        hits: number(array, PUBLIC_RECEIVED_HITS_TBOMB),
        damage: number(array, PUBLIC_RECEIVED_DAMAGE_TBOMB),
        shots: 0.0,
    };
    let rockets = WeaponReport {
        hits: number(array, PUBLIC_RECEIVED_HITS_ROCKET),
        damage: number(array, PUBLIC_RECEIVED_DAMAGE_ROCKET),
        shots: 0.0,
    };
    let skip_bombs = WeaponReport {
        hits: number(array, PUBLIC_RECEIVED_HITS_SKIP),
        damage: number(array, PUBLIC_RECEIVED_DAMAGE_SKIP),
        shots: 0.0,
    };
    let depth_bombs = WeaponReport {
        hits: number(array, PUBLIC_RECEIVED_HITS_DBOMB),
        damage: number(array, PUBLIC_RECEIVED_DAMAGE_DBOMB)
            .max(number(array, PUBLIC_RECEIVED_DAMAGE_DBOMB_AIRSUPPORT))
            + number(array, PUBLIC_RECEIVED_DAMAGE_ADBOMB),
        shots: 0.0,
    };
    let fire = CounterReport {
        count: number(array, PUBLIC_RECEIVED_HITS_FIRE),
        damage: number(array, PUBLIC_RECEIVED_DAMAGE_FIRE),
    };
    let flood = CounterReport {
        count: number(array, PUBLIC_RECEIVED_HITS_FLOOD),
        damage: number(array, PUBLIC_RECEIVED_DAMAGE_FLOOD),
    };
    let ram_damage = number(array, PUBLIC_RECEIVED_DAMAGE_RAM);
    let other = received_other_lines(array);
    let other_sum: f64 = other.iter().map(|line| line.damage).sum();

    let total = guns.damage
        + torpedoes.damage
        + bombs.damage
        + torpedo_bombs.damage
        + rockets.damage
        + skip_bombs.damage
        + depth_bombs.damage
        + fire.damage
        + flood.damage
        + ram_damage
        + other_sum;

    ReceivedReport {
        total,
        guns,
        torpedoes,
        bombs,
        torpedo_bombs,
        rockets,
        skip_bombs,
        depth_bombs,
        fire,
        flood,
        ram_damage,
        other,
        modules: number(array, PUBLIC_RECEIVED_MODULE_BREAKS_ARTILLERY)
            + number(array, PUBLIC_RECEIVED_MODULE_BREAKS_TORPEDO)
            + number(array, PUBLIC_RECEIVED_MODULE_BREAKS_ATBA)
            + number(array, PUBLIC_RECEIVED_MODULE_BREAKS_AIR_DEFENSE)
            + number(array, PUBLIC_RECEIVED_MODULE_BREAKS_DEPTH_CHARGE),
        aa_modules: number(array, PUBLIC_RECEIVED_MODULE_BREAKS_AIR_DEFENSE),
        planes_lost: number(array, PUBLIC_PLANES_LOST),
    }
}

fn extra_damage_lines(array: &[Value]) -> Vec<DamageLine> {
    let mut lines = Vec::new();
    push_line(
        &mut lines,
        "missile",
        "IDS_BATTLE_STATS_MISSILES",
        number(array, PUBLIC_HITS_MISSILE),
        number(array, PUBLIC_DAMAGE_MISSILE),
    );
    let phaser_hits =
        number(array, PUBLIC_HITS_PHASER_LASER) + number(array, PUBLIC_HITS_PHASER_LASER_SPLASH);
    let phaser_damage = number(array, PUBLIC_DAMAGE_PHASER_LASER)
        + number(array, PUBLIC_DAMAGE_PHASER_LASER_SPLASH);
    push_line(
        &mut lines,
        "phaser",
        "IDS_SHIP_PARAM_LASER",
        phaser_hits,
        phaser_damage,
    );
    for (index, key, label) in [
        (PUBLIC_DAMAGE_WAVE, "wave", "IDS_SHIP_PARAM_WAVE_AMMO"),
        (
            PUBLIC_DAMAGE_CHARGE_LASER,
            "charge_laser",
            "IDS_SHIP_PARAM_LASER",
        ),
        (
            PUBLIC_DAMAGE_PULSE_LASER,
            "pulse_laser",
            "IDS_SHIP_PARAM_LASER",
        ),
        (
            PUBLIC_DAMAGE_AXIS_LASER,
            "axis_laser",
            "IDS_SHIP_PARAM_LASER",
        ),
        (PUBLIC_DAMAGE_EVENT_1, "event_1", "IDS_EVENT"),
        (PUBLIC_DAMAGE_EVENT_2, "event_2", "IDS_EVENT"),
        (PUBLIC_DAMAGE_EVENT_3, "event_3", "IDS_EVENT"),
    ] {
        push_line(&mut lines, key, label, 0.0, number(array, index));
    }
    lines
}

fn received_other_lines(array: &[Value]) -> Vec<DamageLine> {
    let mut lines = Vec::new();
    push_line(
        &mut lines,
        "missile",
        "IDS_BATTLE_STATS_MISSILES",
        number(array, PUBLIC_RECEIVED_HITS_MISSILE),
        number(array, PUBLIC_RECEIVED_DAMAGE_MISSILE),
    );
    let phaser_damage = number(array, PUBLIC_RECEIVED_DAMAGE_PHASER_LASER)
        + number(array, PUBLIC_RECEIVED_DAMAGE_PHASER_LASER_SPLASH);
    push_line(
        &mut lines,
        "phaser",
        "IDS_SHIP_PARAM_LASER",
        0.0,
        phaser_damage,
    );
    push_line(
        &mut lines,
        "sea_mine",
        "IDS_NAVAL_MINES",
        0.0,
        number(array, PUBLIC_RECEIVED_DAMAGE_SEA_MINE),
    );
    push_line(
        &mut lines,
        "special",
        "",
        0.0,
        number(array, PUBLIC_RECEIVED_DAMAGE_SPECIAL),
    );
    push_line(
        &mut lines,
        "event",
        "IDS_EVENT",
        0.0,
        number(array, PUBLIC_RECEIVED_DAMAGE_EVENT),
    );
    lines
}

fn push_line(lines: &mut Vec<DamageLine>, key: &str, label_key: &str, hits: f64, damage: f64) {
    if hits > 0.0 || damage > 0.0 {
        lines.push(DamageLine {
            key: key.into(),
            label_key: label_key.into(),
            hits,
            damage,
        });
    }
}

fn ribbons(array: &[Value]) -> Vec<RibbonCount> {
    RIBBONS
        .iter()
        .filter_map(|(index, key)| {
            let count = number(array, *index);
            (count > 0.0).then(|| RibbonCount {
                key: (*key).into(),

                count,
            })
        })
        .collect()
}

fn achievements(array: &[Value]) -> Vec<BattleAchievement> {
    array
        .get(PUBLIC_ACHIEVEMENTS)
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|entry| {
                    let entry = entry.as_array()?;
                    let id = entry.first()?.as_u64()?;
                    let count = entry.get(1).and_then(Value::as_f64).unwrap_or(1.0);
                    Some(BattleAchievement { id, count })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn interactions(array: &[Value]) -> Vec<InteractionReport> {
    let Some(object) = array.get(PUBLIC_INTERACTIONS).and_then(Value::as_object) else {
        return Vec::new();
    };
    let mut mapped = Vec::with_capacity(object.len());
    for (key, value) in object {
        let Ok(enemy) = serde_json::from_value::<Vec<Value>>(value.clone()) else {
            continue;
        };
        let Ok(account_id) = key.parse::<i64>() else {
            continue;
        };
        let damage: f64 = INTERACTION_DAMAGE_PARENTS
            .iter()
            .map(|index| number(&enemy, *index))
            .sum();
        let hits = sum_range(&enemy, INTERACTION_HITS_START, INTERACTION_HITS_END);
        if damage <= 0.0 {
            continue;
        }
        mapped.push(InteractionReport {
            account_id,
            damage,
            hits,
            killed: truthy(enemy.get(INTERACTION_IS_KILLED)),
        });
    }
    mapped.sort_by(|left, right| right.damage.total_cmp(&left.damage));
    mapped
}

fn killer(array: &[Value]) -> Option<KillerReport> {
    let account_id = number_i64(array, PUBLIC_KILLER_ACCOUNT);
    if account_id <= 0 {
        return None;
    }
    Some(KillerReport {
        account_id,
        vehicle_id: number_i64(array, PUBLIC_KILLER_SHIP),
        weapon: number(array, PUBLIC_KILLER_WEAPON) as u32,
    })
}

fn sum_range(array: &[Value], start: usize, end: usize) -> f64 {
    (start..=end).map(|index| number(array, index)).sum()
}

fn number(array: &[Value], index: usize) -> f64 {
    array.get(index).and_then(Value::as_f64).unwrap_or_default()
}

fn number_i64(array: &[Value], index: usize) -> i64 {
    array.get(index).and_then(Value::as_i64).unwrap_or_default()
}

fn truthy(value: Option<&Value>) -> bool {
    match value {
        Some(Value::Bool(value)) => *value,
        Some(Value::Number(value)) => value.as_f64().is_some_and(|value| value != 0.0),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn sample_results() -> Value {
        let mut player = vec![json!(0); 550];
        player[PUBLIC_ACCOUNT_ID] = json!(7047892805_i64);
        player[PUBLIC_NAME] = json!("TestPlayer");
        player[PUBLIC_CLAN_TAG] = json!("HHJD");
        player[PUBLIC_TEAM_ID] = json!(0);
        player[PUBLIC_SHIP_ID] = json!(4179539728_i64);
        player[PUBLIC_PREBATTLE_ID] = json!(586031);
        player[PUBLIC_IS_ALIVE] = json!(true);
        player[PUBLIC_KILLS] = json!(1);
        player[PUBLIC_RAW_EXP] = json!(938);
        player[PUBLIC_EXP] = json!(1407);
        player[PUBLIC_DAMAGE] = json!(48149);

        json!({
            "accountDBID": 7047892805_i64,
            "commonList": [4379051665482853_i64, 4093, 1794729118, 0, 13, 0, "regular", 35, 795, 0, "", 0, 7, "", {}, 0, 0, 0],
            "playersPublicInfo": { "7047892805": player }
        })
    }

    #[test]
    fn maps_common_and_player_fields() {
        let results = map_results(&sample_results(), &Value::Null).expect("results");
        assert_eq!(results.account_id, 7047892805);
        assert_eq!(results.winner_team_id, Some(0));
        assert_eq!(results.duration_sec, Some(795));
        assert_eq!(results.start_time, Some(1794729118));
        assert_eq!(results.finish_reason, Some(13));
        assert_eq!(results.game_mode, Some(7));
        assert_eq!(results.players.len(), 1);
        let player = &results.players[0];
        assert_eq!(player.account_id, 7047892805);
        assert_eq!(player.name, "TestPlayer");
        assert_eq!(player.clan_tag.as_deref(), Some("HHJD"));
        assert_eq!(player.team_id, 0);
        assert_eq!(player.ship_id, 4179539728);
        assert_eq!(player.division_id, Some(586031));
        assert_eq!(player.damage, 48149.0);
        assert_eq!(player.kills, 1.0);
        assert_eq!(player.exp, 1407.0);
        assert!(player.is_alive);
        assert!(results.self_report.is_some());
    }

    #[test]
    fn rejects_a_replay_that_is_still_being_finalized() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("battle.wowsreplay");
        std::fs::write(&path, b"not parsed").unwrap();
        std::fs::write(path.with_extension("wowsreplay.temp"), b"temp").unwrap();

        assert!(matches!(
            read_battle_results(&path),
            Err(ReplayResultsError::Replay(_))
        ));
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
