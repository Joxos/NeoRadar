//! Probes the game-assets unpacker against a real install:
//! `cargo run -p neoradar-infrastructure --example game_assets_probe -- <game root>`

use neoradar_infrastructure::{GameAssets, GameAssetsRequest, MoeAssetRequest};

fn main() {
    let root = std::env::args()
        .nth(1)
        .expect("usage: game_assets_probe <game root>");
    let assets = GameAssets::open(std::path::Path::new(&root)).expect("open game assets");
    let dto = assets.snapshot(&GameAssetsRequest {
        ship_ids: vec![3_445_536_208, 3_550_361_584],
        achievement_ids: vec![4_288_865_200, 4_276_282_288],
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
        "achievement descriptions: {:?}",
        dto.achievement_descriptions
    );
    println!(
        "achievement restrictions: {:?}",
        dto.achievement_restrictions
    );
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
}
