//! Diagnostic helper: print replay packet-stream statistics.
//!
//! usage: replay_stream_stats <path-to-wowsreplay>

use std::collections::BTreeMap;
use std::path::Path;

fn main() {
    let path = std::env::args()
        .nth(1)
        .expect("usage: replay_stream_stats <replay>");
    let replay = wows_replays::ReplayFile::from_file(Path::new(&path)).expect("replay");
    let data = &replay.packet_data;
    println!("packet_data bytes: {}", data.len());

    let mut count: BTreeMap<u32, u64> = BTreeMap::new();
    let mut bytes: BTreeMap<u32, u64> = BTreeMap::new();
    let mut offset = 0usize;
    let mut packets = 0u64;
    let mut settlement = None;

    while offset + 12 <= data.len() {
        let size = u32::from_le_bytes(data[offset..offset + 4].try_into().unwrap()) as usize;
        let kind = u32::from_le_bytes(data[offset + 4..offset + 8].try_into().unwrap());
        let clock = f32::from_le_bytes(data[offset + 8..offset + 12].try_into().unwrap());
        let start = offset + 12;
        let end = start.saturating_add(size).min(data.len());
        let payload = &data[start..end];

        *count.entry(kind).or_default() += 1;
        *bytes.entry(kind).or_default() += size as u64;
        packets += 1;

        if kind == 0x22 && payload.windows(19).any(|w| w == b"\"playersPublicInfo\"") {
            settlement = Some((
                packets,
                size,
                clock,
                payload
                    .windows(19)
                    .position(|w| w == b"\"playersPublicInfo\""),
            ));
        }

        offset = end;
        if size == 0 && kind == 0 {
            break;
        }
    }

    println!("packets: {} consumed {} / {}", packets, offset, data.len());
    if let Some((n, size, clock, at)) = settlement {
        println!("settlement packet: #{n} size={size} clock={clock:.1}s json_key_at={at:?}");
    }

    let mut entries: Vec<_> = count.iter().collect();
    entries.sort_by_key(|(_, c)| std::cmp::Reverse(**c));
    println!("top packet types by count:");
    for (kind, c) in entries.iter().take(20) {
        println!("  0x{kind:02x} count={c} bytes={}", bytes[kind]);
    }
}
