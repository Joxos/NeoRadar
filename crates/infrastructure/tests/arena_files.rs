//! Integration tests for arena/replay-file discovery and parsing.

use std::fs;
use std::io::Write;

use neoradar_infrastructure::arena::{ArenaError, read_arena_info};
use tempfile::tempdir;

const JSON: &str = r#"{"matchGroup":"RandomBattle","mapName":"Thunder","dateTime":"01.02.2026 12:34:56","vehicles":[{"id":1001,"name":"Alpha","relation":"1","shipId":"3540001"}]}"#;

#[test]
fn reads_plain_json_with_sharing_friendly_utf8() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("tempArenaInfo.json");
    fs::write(&path, JSON).unwrap();

    let arena = read_arena_info(&path).unwrap();
    assert_eq!(arena.match_group.as_deref(), Some("RandomBattle"));
    assert_eq!(arena.vehicles.len(), 1);
}

#[test]
fn reads_the_replay_container_until_the_declared_length() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("battle.wowsreplay");
    let json = JSON.as_bytes();

    let mut file = fs::File::create(&path).unwrap();
    file.write_all(&[0x12, 0x32, 0x34, 0x11]).unwrap();
    file.write_all(&[0, 0, 0, 0]).unwrap();
    file.write_all(&(json.len() as u32).to_le_bytes()).unwrap();
    file.write_all(json).unwrap();
    file.write_all(b"trailing-binary-payload").unwrap();
    file.flush().unwrap();
    drop(file);

    let arena = read_arena_info(&path).unwrap();
    assert_eq!(arena.vehicles.len(), 1);
    assert_eq!(arena.map_name.as_deref(), Some("Thunder"));
}

#[test]
fn rejects_unknown_headers() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("broken.json");
    fs::write(&path, "not-json").unwrap();

    let error = read_arena_info(&path).unwrap_err();
    assert!(matches!(error, ArenaError::InvalidHeader));
}

#[test]
fn rejects_truncated_replay_payloads() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("broken.wowsreplay");
    let mut file = fs::File::create(&path).unwrap();
    file.write_all(&[0x12, 0x32, 0x34, 0x11, 0, 0, 0, 0])
        .unwrap();
    file.write_all(&40u32.to_le_bytes()).unwrap();
    file.write_all(b"{}").unwrap();
    file.flush().unwrap();
    drop(file);

    assert!(read_arena_info(&path).is_err());
}

#[cfg(windows)]
#[test]
fn reads_while_the_game_holds_a_write_handle() {
    use std::fs::OpenOptions;
    use std::os::windows::fs::OpenOptionsExt;

    let directory = tempdir().unwrap();
    let path = directory.path().join("tempArenaInfo.json");
    fs::write(&path, JSON).unwrap();

    let _writer = OpenOptions::new()
        .read(true)
        .write(true)
        .share_mode(0x0000_0007)
        .open(&path)
        .unwrap();

    let arena = read_arena_info(&path).unwrap();
    assert_eq!(arena.vehicles.len(), 1);
}
