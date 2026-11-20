//! Diagnostic probe for runtime ship metadata.
//!
//! usage: ship_catalog_probe <game-root>

use std::path::Path;

use neoradar_domain::ShipNameLanguage;
use neoradar_infrastructure::ShipCatalog;

fn main() {
    let root = std::env::args()
        .nth(1)
        .expect("usage: ship_catalog_probe <game-root>");
    let catalog = ShipCatalog::from_game(Path::new(&root)).expect("ship catalog");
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
