use std::path::Path;

use neoradar_domain::ShipNameLanguage;
use neoradar_infrastructure::{ShipCatalog, read_battle_results};
use neoradar_lib::{BattleResultsDto, BattlefieldDto};

/// Regenerate `sample-results.json` from a real replay.
///
/// The matching `sample-battle.json` is used for the map, battle type and the
/// self player, so no fields are invented. Regenerate the battle first with
/// `generate_sample`.
fn main() {
    let replay = std::env::args()
        .nth(1)
        .expect("usage: dump_results_sample <path-to.wowsreplay>");
    let public = Path::new(env!("CARGO_MANIFEST_DIR")).join("../public");
    let current: BattlefieldDto = serde_json::from_str(
        &std::fs::read_to_string(public.join("sample-battle.json")).expect("sample battle json"),
    )
    .expect("parse sample battle json");
    let catalog = ShipCatalog::bundled().expect("catalog");
    let results = read_battle_results(Path::new(&replay)).expect("battle results");
    let dto =
        BattleResultsDto::from_results(results, Some(&current), &catalog, ShipNameLanguage::ZhCn);

    std::fs::write(
        public.join("sample-results.json"),
        serde_json::to_string_pretty(&dto).unwrap(),
    )
    .expect("write");
    println!(
        "wrote results: winner={:?} won={:?} duration={:?} players={}",
        dto.winner_team_id,
        dto.won,
        dto.duration_sec,
        dto.players.len()
    );
}
