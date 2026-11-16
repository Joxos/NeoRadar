//! Diagnostic helper: dump the full settlement JSON embedded in replays.
//!
//! usage: dump_results_json <replay-dir-or-file> <output-dir>

use std::path::{Path, PathBuf};

use serde_json::Value;

fn main() {
    let mut args = std::env::args().skip(1);
    let input = PathBuf::from(
        args.next()
            .expect("usage: dump_results_json <dir-or-file> <out>"),
    );
    let out_dir = PathBuf::from(
        args.next()
            .expect("usage: dump_results_json <dir-or-file> <out>"),
    );
    std::fs::create_dir_all(&out_dir).expect("create output dir");

    let mut files = Vec::new();
    if input.is_dir() {
        for entry in std::fs::read_dir(&input).expect("read dir") {
            let path = entry.expect("entry").path();
            if path.extension().and_then(|e| e.to_str()) == Some("wowsreplay") {
                files.push(path);
            }
        }
        files.sort();
    } else {
        files.push(input);
    }

    for path in files {
        let stem = path.file_stem().unwrap().to_string_lossy().to_string();
        let target = out_dir.join(format!("{stem}.json"));
        match dump_one(&path) {
            Ok((meta, results)) => {
                std::fs::write(&target, serde_json::to_string_pretty(&results).unwrap())
                    .expect("write json");
                let meta_target = out_dir.join(format!("{stem}.meta.json"));
                std::fs::write(meta_target, serde_json::to_string_pretty(&meta).unwrap())
                    .expect("write meta");
                println!(
                    "ok {} keys={:?}",
                    stem,
                    results
                        .as_object()
                        .map(|o| o.keys().cloned().collect::<Vec<_>>())
                );
            }
            Err(error) => println!("skip {stem}: {error}"),
        }
    }
}

fn dump_one(path: &Path) -> Result<(Value, Value), String> {
    let replay = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        wows_replays::ReplayFile::from_file(path)
    }))
    .map_err(|_| "panic".to_string())?
    .map_err(|e| e.to_string())?;

    let meta = serde_json::from_str::<Value>(&replay.raw_meta).map_err(|e| e.to_string())?;
    let results = extract_results_json(&replay.packet_data).ok_or("no results json")?;
    Ok((meta, results))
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
