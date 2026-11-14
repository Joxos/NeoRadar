use std::path::Path;

use neoradar_application::BattleIntake;
use neoradar_infrastructure::{SampleBattleSource, SampleStatsProvider};
use neoradar_lib::BattlefieldDto;

fn main() {
    let runtime = tokio::runtime::Runtime::new().expect("tokio runtime");
    let stats = SampleStatsProvider::new().expect("sample stats fixture");
    let intake = BattleIntake::new(SampleBattleSource, stats, "Fixture");
    let loaded = runtime
        .block_on(intake.load(Path::new("sample://battle")))
        .expect("sample battle");
    let dto = BattlefieldDto::from_loaded(&loaded, "Fixture");

    let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("../public/sample-battle.json");
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).expect("create public directory");
    }
    let json = serde_json::to_string_pretty(&dto).expect("serialize sample dto");
    std::fs::write(&target, json).expect("write sample battle json");
    println!("wrote {}", target.display());
}
