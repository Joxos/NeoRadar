//! Probes an extracted game-asset bundle:
//! `cargo run -p neoradar-infrastructure --example game_assets_probe -- <bundle dir>`
//! (`NEORADAR_GAME_ASSETS` is used when the argument is omitted).

use std::path::PathBuf;

use neoradar_infrastructure::{GameAssetStore, GameAssetsRequest, MoeAssetRequest};

fn main() {
    let root = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("NEORADAR_GAME_ASSETS").map(PathBuf::from))
        .expect("usage: game_assets_probe <bundle dir>");
    let store = GameAssetStore::open(&root).expect("open bundle");
    let manifest = store.manifest().expect("manifest");
    println!(
        "build: {:?} locale: {} ships: {} achievements: {} texts: {}",
        manifest.client_build,
        manifest.locale,
        manifest.ships.len(),
        manifest.achievements.len(),
        manifest.texts.len()
    );

    let ship_ids: Vec<i64> = ["4179572688", "3445536208"]
        .iter()
        .filter_map(|id| {
            manifest
                .ships
                .contains_key(*id)
                .then(|| id.parse().ok())
                .flatten()
        })
        .collect();
    let achievement_ids: Vec<i64> = manifest
        .achievements
        .keys()
        .take(2)
        .filter_map(|id| id.parse().ok())
        .collect();
    let dto = store.snapshot(&GameAssetsRequest {
        ship_ids: ship_ids.clone(),
        achievement_ids,
        ribbon_keys: vec!["RIBBON_FRAG".into(), "RIBBON_MAIN_CALIBER".into()],
        mastery_signs: vec!["Sign_1".into(), "No_Sign".into()],
        moe_marks: vec![MoeAssetRequest {
            division: false,
            grade: 2,
            nation: "usa".into(),
        }],
    });

    println!(
        "class icons: {:?}",
        dto.class_icons.keys().collect::<Vec<_>>()
    );
    println!(
        "team icons: {:?}",
        dto.team_icons.keys().collect::<Vec<_>>()
    );
    println!(
        "ribbon icons: {:?}",
        dto.ribbon_icons.keys().collect::<Vec<_>>()
    );
    println!(
        "ship icons: {:?}",
        dto.ship_icons.keys().collect::<Vec<_>>()
    );
    println!(
        "dead icons: {:?}",
        dto.ship_dead_icons.keys().collect::<Vec<_>>()
    );
    println!("achievement icon: {}", dto.achievement_icon.is_some());
    println!(
        "achievement icons: {:?}",
        dto.achievement_icons.keys().collect::<Vec<_>>()
    );
    println!("achievement names: {:?}", dto.achievement_names);
    println!(
        "mastery icons: {:?}",
        dto.mastery_icons.keys().collect::<Vec<_>>()
    );
    println!("moe icons: {:?}", dto.moe_icons.keys().collect::<Vec<_>>());
    println!(
        "texts: {:?}",
        dto.texts
            .iter()
            .take(4)
            .map(|(key, value)| format!("{key}={value}"))
            .collect::<Vec<_>>()
    );

    let catalog = store.ship_catalog();
    println!("ship catalog: {} ships", catalog.len());
    for id in &ship_ids {
        println!(
            "  {id} -> {:?}",
            catalog.lookup(*id, neoradar_domain::ShipNameLanguage::ZhCn)
        );
    }
}
