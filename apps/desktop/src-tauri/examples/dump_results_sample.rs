use std::path::Path;

use neoradar_domain::ShipNameLanguage;
use neoradar_infrastructure::{ShipCatalog, read_battle_results};
use neoradar_lib::BattleResultsDto;

fn main() {
    let path = std::env::args()
        .nth(1)
        .expect("usage: dump_results_sample <path-to-wowsreplay>");
    let catalog = ShipCatalog::bundled().expect("catalog");
    let results = read_battle_results(Path::new(&path)).expect("battle results");
    let mut dto = BattleResultsDto::from_results(results, None, &catalog, ShipNameLanguage::ZhCn);
    dto.won = Some(true);
    dto.self_team_id = Some(0);
    dto.map_name = Some("断层线".into());
    dto.battle_type = Some("RandomBattle".into());
    if let Some(player) = dto.players.iter_mut().find(|player| player.team_id == 0) {
        player.self_player = true;
    }

    let output = Path::new(env!("CARGO_MANIFEST_DIR")).join("../public/sample-results.json");
    std::fs::write(&output, serde_json::to_string_pretty(&dto).unwrap()).expect("write");
    println!("wrote {}", output.display());
    println!(
        "winner={:?} duration={:?} players={}",
        dto.winner_team_id,
        dto.duration_sec,
        dto.players.len()
    );
}
