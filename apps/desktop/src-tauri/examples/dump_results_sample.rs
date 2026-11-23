use std::path::Path;

use neoradar_domain::ShipNameLanguage;
use neoradar_infrastructure::{ShipCatalog, read_battle_results};
use neoradar_lib::BattleResultsDto;

/// Regenerate `sample-results.json` from a real replay.
///
/// The replay metadata supplies the map, game type and start time; the
/// settlement JSON supplies the self account, roster, detailed report and
/// economy. No fields are invented.
fn main() {
    let replay = std::env::args()
        .nth(1)
        .expect("usage: dump_results_sample <path-to.wowsreplay>");
    let public = Path::new(env!("CARGO_MANIFEST_DIR")).join("../public");
    let game_assets = std::env::var("NEORADAR_GAME_ASSETS")
        .expect("set NEORADAR_GAME_ASSETS to apps/desktop/game-assets");
    let catalog = ShipCatalog::from_bundle(game_assets).expect("catalog");
    let results = read_battle_results(Path::new(&replay)).expect("battle results");
    let dto = BattleResultsDto::from_results(results, None, &catalog, ShipNameLanguage::ZhCn);

    std::fs::write(
        public.join("sample-results.json"),
        serde_json::to_string_pretty(&dto).unwrap(),
    )
    .expect("write");
    println!(
        "wrote results: winner={:?} won={:?} duration={:?} players={} map={:?}",
        dto.winner_team_id,
        dto.won,
        dto.duration_sec,
        dto.players.len(),
        dto.map_name
    );
}
