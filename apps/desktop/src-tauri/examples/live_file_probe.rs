use std::sync::Arc;

use neoradar_application::BattleIntake;
use neoradar_domain::ShipNameLanguage;
use neoradar_infrastructure::{FileBattleSource, Settings, ShipCatalog, resolve_server};
use neoradar_lib::BattlefieldDto;
use neoradar_providers::{
    ReqwestTransport, TransportOptions, WG_PUBLIC_APP_ID, WgOptions, WgPublicProvider,
};

fn main() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");

    let root = std::env::temp_dir().join("neoradar-live-file-probe");
    let replay_dir = root.join("replays").join("20261115_probe");
    std::fs::create_dir_all(&replay_dir).expect("replay dir");
    std::fs::create_dir_all(root.join("profile")).expect("profile dir");
    let arena = r#"{
        "matchGroup": "RandomBattle",
        "mapName": "Thunder",
        "dateTime": "15.11.2026 02:00:00",
        "vehicles": [
            {"id": 1001, "name": "test00110", "relation": "0", "shipId": "4281251536"}
        ]
    }"#;
    let arena_path = replay_dir.join("tempArenaInfo.json");
    std::fs::write(&arena_path, arena).expect("arena");
    std::fs::write(
        root.join("profile").join("clientrunner.log"),
        "Selected realm: asia\n",
    )
    .expect("log");

    let settings = Settings {
        game_path: root.to_string_lossy().to_string(),
        server: "auto".into(),
        api_type: "wg".into(),
        ..Settings::default()
    };
    let server = resolve_server(&settings.server, &settings.game_path).expect("server");
    let catalog = Arc::new(ShipCatalog::bundled().expect("catalog"));
    let source = FileBattleSource::new(server, catalog, ShipNameLanguage::ZhCn);
    let transport = Arc::new(
        ReqwestTransport::new(&TransportOptions {
            delay_ms: 120,
            ..TransportOptions::default()
        })
        .expect("transport"),
    );
    let provider = WgPublicProvider::new(
        transport,
        WgOptions {
            app_id: WG_PUBLIC_APP_ID.to_string(),
            secondary_server: None,
            weighting: settings.weighting(),
        },
    );
    let intake = BattleIntake::new(source, provider, "WG Public")
        .with_template(settings.output_template.clone())
        .with_thresholds(settings.thresholds())
        .with_chunking(settings.output_chunk);

    let loaded = runtime
        .block_on(intake.load(&arena_path))
        .expect("live file load");
    let dto = BattlefieldDto::from_loaded(&loaded, "WG Public");
    let player = &dto.allies[0];
    println!(
        "player={} ship={} class={} tier={} battles={:?} winrate={:?} weighted={:?}",
        player.name,
        player.ship.name,
        player.ship.class,
        player.ship.tier,
        player.stats.account.battles,
        player.stats.account.winrate,
        player.stats.weighted_winrate
    );
    println!("--- output ---\n{}", dto.output_text);
    assert_eq!(player.ship.class, "CA");
    assert!(player.ship.tier > 0);
    assert!(matches!(
        player.stats.account.battles.state.as_str(),
        "known"
    ));
}
