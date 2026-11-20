//! Read `tempArenaInfo.json` and the JSON header of a `.wowsreplay`.
//!
//! The game writes one of two on-disk shapes: a plain JSON file, or a replay
//! container whose header contains a length-prefixed JSON payload. Both are
//! normalized into [`ArenaInfo`], then mapped to a domain battle.

use std::fs::OpenOptions;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use chrono::NaiveDateTime;
use serde::Deserialize;
use thiserror::Error;

use neoradar_domain::{Battle, Participant, Relation, Server, ShipInfo};

const MAX_JSON_BYTES: usize = 16 * 1024 * 1024;
const REPLAY_MAGIC: [u8; 4] = [0x12, 0x32, 0x34, 0x11];

/// Errors from reading or parsing the arena/replay header.
#[derive(Debug, Error)]
pub enum ArenaError {
    #[error("cannot read battle file: {0}")]
    Io(#[from] std::io::Error),
    #[error("battle file is not valid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("battle file header is invalid")]
    InvalidHeader,
    #[error("battle file is larger than the safety limit")]
    TooLarge,
}

/// Decoded `tempArenaInfo.json` payload.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArenaInfo {
    #[serde(default)]
    pub match_group: Option<String>,
    #[serde(default)]
    pub map_name: Option<String>,
    #[serde(default)]
    pub date_time: Option<String>,
    #[serde(default)]
    pub vehicles: Vec<Vehicle>,
}

/// One vehicle entry in `tempArenaInfo.json`.
#[derive(Debug, Deserialize)]
pub struct Vehicle {
    #[serde(default)]
    pub id: Option<Flexible>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub relation: Option<Flexible>,
    #[serde(default, rename = "shipId")]
    pub ship_id: Option<Flexible>,
}

/// `tempArenaInfo.json` is not consistent about numbers vs strings.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Flexible {
    Int(i64),
    Str(String),
}

impl Flexible {
    /// Parse a numeric value whether the client wrote a number or a string.
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Int(value) => Some(*value),
            Self::Str(value) => value.trim().parse().ok(),
        }
    }

    /// Convert a numeric or string value to its string form.
    pub fn as_string(&self) -> Option<String> {
        match self {
            Self::Int(value) => Some(value.to_string()),
            Self::Str(value) => Some(value.clone()),
        }
    }
}

/// Parse an arena JSON string.
pub fn parse_arena_info(text: &str) -> Result<ArenaInfo, ArenaError> {
    Ok(serde_json::from_str(text)?)
}

/// Read either a plain `tempArenaInfo.json` or the JSON header of a replay.
pub fn read_arena_info(path: &Path) -> Result<ArenaInfo, ArenaError> {
    let mut file = open_shared(path)?;
    let mut head = [0u8; 4];
    let read = file.read(&mut head)?;
    if read == 0 {
        return Err(ArenaError::InvalidHeader);
    }

    if head[0] == b'{' {
        file.seek(SeekFrom::Start(0))?;
        let mut text = String::new();
        file.read_to_string(&mut text)?;
        return parse_arena_info(&text);
    }

    if head != REPLAY_MAGIC {
        return Err(ArenaError::InvalidHeader);
    }

    // The replay container starts with: magic (4) + reserved zeroes (4) +
    // little-endian JSON length (4) + JSON payload. Newer game builds append
    // binary data after the JSON, so only read the declared length.
    file.seek(SeekFrom::Start(8))?;
    let mut length_bytes = [0u8; 4];
    file.read_exact(&mut length_bytes)?;
    let length = u32::from_le_bytes(length_bytes) as usize;
    if length == 0 || length > MAX_JSON_BYTES {
        return Err(ArenaError::TooLarge);
    }

    file.seek(SeekFrom::Start(12))?;
    let mut buffer = vec![0u8; length];
    file.read_exact(&mut buffer)?;
    let text = String::from_utf8(buffer).map_err(|_| ArenaError::InvalidHeader)?;
    parse_arena_info(&text)
}

fn open_shared(path: &Path) -> std::io::Result<std::fs::File> {
    let mut options = OpenOptions::new();
    options.read(true);

    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE: the game may be
        // replacing the file while we read it.
        options.share_mode(0x0000_0007);
    }

    options.open(path)
}

/// Find the newest `tempArenaInfo.json` below the replay directory.
pub fn latest_arena_file(replay_dir: &Path) -> Option<(std::path::PathBuf, std::time::SystemTime)> {
    let mut best = None;
    visit_replay_dir(replay_dir, &mut best);
    best
}

/// Find the newest completed `.wowsreplay` below the replay directory.
/// `temp.wowsreplay` is deliberately ignored: the game uses it while a battle
/// is still being recorded.
pub fn latest_completed_replay(
    replay_dir: &Path,
) -> Option<(std::path::PathBuf, std::time::SystemTime)> {
    let mut best = None;
    visit_completed_replays(replay_dir, &mut best);
    best
}

fn visit_completed_replays(
    directory: &Path,
    best: &mut Option<(std::path::PathBuf, std::time::SystemTime)>,
) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            visit_completed_replays(&path, best);
            continue;
        }
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if !name.to_ascii_lowercase().ends_with(".wowsreplay")
            || name.eq_ignore_ascii_case("temp.wowsreplay")
            || path.with_extension("wowsreplay.temp").is_file()
        {
            continue;
        }
        let Ok(modified) = entry.metadata().and_then(|metadata| metadata.modified()) else {
            continue;
        };
        if best.as_ref().is_none_or(|(_, current)| modified > *current) {
            *best = Some((path, modified));
        }
    }
}

fn visit_replay_dir(
    directory: &Path,
    best: &mut Option<(std::path::PathBuf, std::time::SystemTime)>,
) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            visit_replay_dir(&path, best);
            continue;
        }
        let is_arena_info = path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.eq_ignore_ascii_case("tempArenaInfo.json"));
        if !is_arena_info {
            continue;
        }
        let Ok(modified) = entry.metadata().and_then(|metadata| metadata.modified()) else {
            continue;
        };
        if best.as_ref().is_none_or(|(_, current)| modified > *current) {
            *best = Some((path, modified));
        }
    }
}

/// Convert decoded arena metadata into a domain battle.
///
/// Operation/convoy bots (`id <= 30`) are filtered out because the game writes
/// them as fake participants with no real ship.
pub fn battle_from_arena(arena: ArenaInfo, server: Server) -> Battle {
    let started_at = arena
        .date_time
        .as_deref()
        .and_then(|value| NaiveDateTime::parse_from_str(value, "%d.%m.%Y %H:%M:%S").ok());

    let participants = arena
        .vehicles
        .into_iter()
        .filter_map(|vehicle| {
            let vehicle_id = vehicle
                .id
                .as_ref()
                .and_then(Flexible::as_i64)
                .unwrap_or_default();
            // The game writes id <= 30 for operation/convoy bots.
            if vehicle_id <= 30 {
                return None;
            }

            let name = vehicle.name?;
            if name.trim().is_empty() {
                return None;
            }

            let relation = vehicle
                .relation
                .as_ref()
                .and_then(Flexible::as_string)
                .and_then(|value| Relation::from_arena(&value))?;
            let ship_id = vehicle
                .ship_id
                .as_ref()
                .and_then(Flexible::as_i64)
                .unwrap_or_default();

            Some(Participant::new(
                name,
                relation,
                ShipInfo::unknown(ship_id),
                server,
            ))
        })
        .collect();

    Battle {
        battle_type: arena
            .match_group
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| "Unknown".to_string()),
        map_name: arena.map_name,
        started_at,
        server,
        participants,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{
        "matchGroup": "RandomBattle",
        "mapName": "Thunder",
        "dateTime": "01.02.2026 12:34:56",
        "vehicles": [
            {"id": 1001, "name": "Alpha", "relation": "0", "shipId": "3540001"},
            {"id": 1002, "name": "Bravo", "relation": "1", "shipId": 3540002},
            {"id": 20, "name": "Bot", "relation": "2", "shipId": 1},
            {"id": 1003, "name": "Charlie", "relation": "2", "shipId": "3540003"}
        ]
    }"#;

    #[test]
    fn maps_arena_info_to_a_battle_and_excludes_vehicles_below_31() {
        let arena = parse_arena_info(SAMPLE).unwrap();
        let battle = battle_from_arena(arena, Server::Asia);
        assert_eq!(battle.battle_type, "RandomBattle");
        assert_eq!(battle.participants.len(), 3);
        assert!(battle.participants[0].relation.is_ally());
        assert!(!battle.participants[2].relation.is_ally());
        assert_eq!(battle.participants[0].ship.id, 3540001);
        assert!(battle.started_at.is_some());
    }

    #[test]
    fn accepts_string_and_number_ids() {
        let arena = parse_arena_info(
            r#"{"matchGroup":"x","vehicles":[
                {"id":"1001","name":"A","relation":1,"shipId":"42"}
            ]}"#,
        )
        .unwrap();
        let battle = battle_from_arena(arena, Server::Eu);
        assert_eq!(battle.participants.len(), 1);
        assert_eq!(battle.participants[0].ship.id, 42);
        assert_eq!(battle.participants[0].relation, Relation::Ally);
    }

    #[test]
    fn finds_the_newest_completed_replay_and_ignores_temp() {
        let directory = tempfile::tempdir().unwrap();
        let replay_dir = directory.path().join("replays");
        std::fs::create_dir_all(&replay_dir).unwrap();
        std::fs::write(replay_dir.join("20260101_120000_A.wowsreplay"), b"old").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(30));
        std::fs::write(replay_dir.join("20260101_130000_B.wowsreplay"), b"new").unwrap();
        std::fs::write(replay_dir.join("temp.wowsreplay"), b"in progress").unwrap();

        let (path, _) = latest_completed_replay(&replay_dir).expect("completed replay");
        assert!(path.ends_with("20260101_130000_B.wowsreplay"));
    }

    #[test]
    fn ignores_a_replay_that_still_has_a_temp_companion() {
        let directory = tempfile::tempdir().unwrap();
        let replay = directory.path().join("20260101_120000_A.wowsreplay");
        std::fs::write(&replay, b"incomplete").unwrap();
        std::fs::write(
            replay.with_extension("wowsreplay.temp"),
            b"game is still finalizing",
        )
        .unwrap();

        assert!(latest_completed_replay(directory.path()).is_none());
    }

    #[test]
    fn finds_the_newest_nested_arena_file() {
        let directory = tempfile::tempdir().unwrap();
        let older_dir = directory.path().join("replays").join("older");
        let newer_dir = directory.path().join("replays").join("newer");
        std::fs::create_dir_all(&older_dir).unwrap();
        std::fs::create_dir_all(&newer_dir).unwrap();
        let older = older_dir.join("tempArenaInfo.json");
        let newer = newer_dir.join("tempArenaInfo.json");
        std::fs::write(&older, SAMPLE).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(30));
        std::fs::write(&newer, SAMPLE).unwrap();
        std::fs::write(newer_dir.join("ignore.txt"), "not a replay").unwrap();

        let (found, _) = latest_arena_file(&directory.path().join("replays")).unwrap();
        assert_eq!(found, newer);
    }
}
