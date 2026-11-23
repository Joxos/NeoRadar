use std::path::Path;
use std::sync::Arc;

use neoradar_application::BattleIntake;
use neoradar_domain::{Server, ShipNameLanguage};
use neoradar_infrastructure::{FileBattleSource, ShipCatalog, read_battle_results};
use neoradar_lib::{BattleResultsDto, BattlefieldDto};
use neoradar_providers::{ReqwestTransport, TransportOptions, VortexProvider};

/// Regenerate the checked-in test fixtures from a real replay.
///
/// The battle roster comes from the replay metadata, while account/ship
/// statistics and clan tags come from the live Vortex API. No rows are
/// synthesized. Usage:
///
/// ```text
/// cargo run -p neoradar --example generate_sample -- <path-to.wowsreplay>
/// ```
fn main() {
    let replay = std::env::args()
        .nth(1)
        .expect("usage: generate_sample <path-to.wowsreplay>");
    let replay = Path::new(&replay);
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");

    // Ship names come from the asset bundle extracted by
    // `cargo run -p neoradar-asset-extractor`; regenerate it first.
    let catalog = Arc::new(
        ShipCatalog::from_bundle(
            std::env::var("NEORADAR_GAME_ASSETS")
                .expect("set NEORADAR_GAME_ASSETS to apps/desktop/game-assets"),
        )
        .expect("catalog"),
    );
    let source = FileBattleSource::new(Server::Cn, catalog.clone(), ShipNameLanguage::ZhCn);
    let transport = Arc::new(
        ReqwestTransport::new(&TransportOptions {
            delay_ms: 100,
            timeout: std::time::Duration::from_secs(20),
            ..TransportOptions::default()
        })
        .expect("transport"),
    );
    let provider = VortexProvider::new(transport);
    let intake = BattleIntake::new(source, provider);
    let battlefield = runtime
        .block_on(intake.load(replay))
        .expect("load real replay");
    let battle = BattlefieldDto::from_battlefield(&battlefield, "Vortex");

    let public = Path::new(env!("CARGO_MANIFEST_DIR")).join("../public");
    std::fs::create_dir_all(&public).expect("public directory");
    std::fs::write(
        public.join("sample-battle.json"),
        serde_json::to_string_pretty(&battle).expect("serialize battle"),
    )
    .expect("write battle sample");

    let results = read_battle_results(replay).expect("read replay results");
    let results =
        BattleResultsDto::from_results(results, Some(&battle), &catalog, ShipNameLanguage::ZhCn);
    std::fs::write(
        public.join("sample-results.json"),
        serde_json::to_string_pretty(&results).expect("serialize results"),
    )
    .expect("write results sample");

    println!(
        "wrote fixtures: {}/{} players, map={:?}, source={}",
        battle.allies.len(),
        battle.enemies.len(),
        battle.map_name,
        battle.data_source
    );
    println!(
        "results: winner={:?} won={:?} players={}",
        results.winner_team_id,
        results.won,
        results.players.len()
    );
}
