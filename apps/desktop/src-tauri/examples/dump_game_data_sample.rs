use std::path::Path;

use neoradar_infrastructure::scan_game_data;

fn main() {
    let game_path = std::env::args()
        .nth(1)
        .expect("usage: dump_game_data_sample <game-root>");
    let report = scan_game_data(Path::new(&game_path)).expect("game data");

    let output = Path::new(env!("CARGO_MANIFEST_DIR")).join("../public/sample-game-data.json");
    std::fs::write(&output, serde_json::to_string_pretty(&report).unwrap()).expect("write");
    println!("wrote {}", output.display());
    println!(
        "version={:?} build={:?} locale={:?} entries={} ships={} fields={}",
        report.client_version,
        report.build,
        report.locale,
        report.localization_entries,
        report.ship_names.len(),
        report.field_indices.len()
    );
    for ship in report.ship_names.iter().take(5) {
        println!("{} => {}", ship.key, ship.name);
    }
}
