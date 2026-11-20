//! Diagnostic helper: print settlement JSON for one or more replays.

use std::path::Path;

use neoradar_infrastructure::read_battle_results;

fn main() {
    let path = std::env::args()
        .nth(1)
        .expect("usage: replay_results <path-to-wowsreplay>");
    let results = read_battle_results(Path::new(&path)).expect("battle results");
    println!(
        "winner={:?} duration={:?} start={:?} finish={:?} players={}",
        results.winner_team_id,
        results.duration_sec,
        results.start_time,
        results.finish_reason,
        results.players.len()
    );
    for player in results.players.iter().take(8) {
        println!(
            "team={} account={} name={} ship={} division={:?} damage={} kills={} exp={} raw={} planes={} alive={}",
            player.team_id,
            player.account_id,
            player.name,
            player.ship_id,
            player.division_id,
            player.damage,
            player.kills,
            player.exp,
            player.raw_exp,
            player.planes_killed,
            player.is_alive
        );
    }
    if std::env::args().any(|arg| arg == "--json") {
        println!(
            "{}",
            serde_json::to_string_pretty(&results).expect("serialize results")
        );
    }
}
