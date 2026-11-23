//! Diagnostic probe for ship metadata served from an extracted asset bundle.
//!
//! usage: ship_catalog_probe <bundle-dir>   (or set NEORADAR_GAME_ASSETS)

use std::path::PathBuf;

use neoradar_domain::ShipNameLanguage;
use neoradar_infrastructure::ShipCatalog;

fn main() {
    let root = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("NEORADAR_GAME_ASSETS").map(PathBuf::from))
        .expect("usage: ship_catalog_probe <bundle-dir>");
    let catalog = ShipCatalog::from_bundle(&root).expect("ship catalog");
    println!("ships: {}", catalog.len());
    for id in [4_292_851_696, 3_550_361_584, 4_281_251_536] {
        if let Some(ship) = catalog.lookup(id, ShipNameLanguage::ZhCn) {
            let english = catalog
                .lookup(id, ShipNameLanguage::EnUs)
                .map(|ship| ship.name)
                .unwrap_or_default();
            println!(
                "{}: {} / {} {:?} tier {} {}",
                id, ship.name, english, ship.class, ship.tier, ship.nation
            );
        } else {
            println!("{id}: missing");
        }
    }
}
