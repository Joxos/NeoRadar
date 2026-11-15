use std::path::Path;

use neoradar_infrastructure::read_battle_results;

fn main() {
    let path = std::env::args()
        .nth(1)
        .expect("usage: replay_results <path-to-wowsreplay>");
    let results = read_battle_results(Path::new(&path)).expect("battle results");
    println!(
        "winner={:?} duration={:?} players={}",
        results.winner_team_id,
        results.duration_sec,
        results.players.len()
    );
    for player in results.players.iter().take(8) {
        println!(
            "team={} account={} name={} ship={} damage={} kills={} exp={} alive={}",
            player.team_id,
            player.account_id,
            player.name,
            player.ship_id,
            player.damage,
            player.kills,
            player.exp,
            player.is_alive
        );
    }
}
