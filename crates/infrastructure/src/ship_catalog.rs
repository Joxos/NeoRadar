//! Bundled ship id → localized name/class/tier/nation catalog.
//!
//! `resources/ships.json` is compiled into the binary, so unknown ids never
//! require a network request. Unknown entries fall back to `#<id>`.

use std::collections::HashMap;

use serde::Deserialize;
use thiserror::Error;

use neoradar_domain::{ShipClass, ShipInfo, ShipNameLanguage};

const BUNDLED_CATALOG: &str = include_str!("../resources/ships.json");

/// Errors from loading the bundled catalog JSON.
#[derive(Debug, Error)]
pub enum CatalogError {
    #[error("ship catalog is not valid JSON: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Deserialize)]
struct CatalogFile {
    ships: HashMap<String, CatalogShip>,
}

#[derive(Debug, Deserialize)]
struct CatalogShip {
    #[serde(rename = "name_zh-cn", default)]
    name_zh_cn: String,
    #[serde(rename = "name_en-us", default)]
    name_en_us: String,
    #[serde(default)]
    nation: String,
    #[serde(default)]
    tier: u8,
    #[serde(rename = "type", default)]
    ship_type: String,
}

/// One resolved ship entry in the bundled catalog.
#[derive(Clone, Debug)]
pub struct CatalogEntry {
    pub id: i64,
    pub name_zh_cn: String,
    pub name_en_us: String,
    pub nation: String,
    pub class: ShipClass,
    pub tier: u8,
}

/// Read-only ship id lookup table compiled into the binary.
#[derive(Clone, Debug)]
pub struct ShipCatalog {
    entries: HashMap<i64, CatalogEntry>,
}

impl ShipCatalog {
    /// Load the catalog shipped in `resources/ships.json`.
    pub fn bundled() -> Result<Self, CatalogError> {
        Self::from_json(BUNDLED_CATALOG)
    }

    /// Parse a catalog JSON document; non-numeric ids are skipped.
    pub fn from_json(text: &str) -> Result<Self, CatalogError> {
        let file: CatalogFile = serde_json::from_str(text)?;
        let mut entries = HashMap::with_capacity(file.ships.len());
        for (id, ship) in file.ships {
            let Ok(id) = id.parse::<i64>() else {
                continue;
            };
            entries.insert(
                id,
                CatalogEntry {
                    id,
                    name_zh_cn: ship.name_zh_cn,
                    name_en_us: ship.name_en_us,
                    nation: ship.nation,
                    class: class_from_type(&ship.ship_type),
                    tier: ship.tier,
                },
            );
        }
        Ok(Self { entries })
    }

    /// Look up a ship, preferring Chinese for `Auto` and falling back to the
    /// other language or `#<id>` when the name is missing.
    pub fn lookup(&self, id: i64, language: ShipNameLanguage) -> Option<ShipInfo> {
        let entry = self.entries.get(&id)?;
        let name = match language {
            ShipNameLanguage::Auto | ShipNameLanguage::ZhCn => {
                first_non_empty(&entry.name_zh_cn, &entry.name_en_us)
            }
            ShipNameLanguage::EnUs => first_non_empty(&entry.name_en_us, &entry.name_zh_cn),
        };
        Some(ShipInfo {
            id,
            name: if name.is_empty() {
                format!("#{id}")
            } else {
                name
            },
            class: entry.class,
            tier: entry.tier,
            nation: entry.nation.clone(),
        })
    }
}

fn first_non_empty(primary: &str, fallback: &str) -> String {
    if !primary.trim().is_empty() {
        primary.to_string()
    } else {
        fallback.to_string()
    }
}

fn class_from_type(value: &str) -> ShipClass {
    match value.trim().to_ascii_lowercase().as_str() {
        "battleship" | "bb" => ShipClass::Battleship,
        "cruiser" | "ca" | "cl" => ShipClass::Cruiser,
        "destroyer" | "dd" => ShipClass::Destroyer,
        "aircarrier" | "carrier" | "cv" => ShipClass::Carrier,
        "submarine" | "ss" => ShipClass::Submarine,
        _ => ShipClass::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookup_returns_localized_name_class_and_tier() {
        let catalog = ShipCatalog::bundled().expect("catalog");
        let ship = catalog
            .lookup(3248404240, ShipNameLanguage::ZhCn)
            .expect("Statenland");
        assert_eq!(ship.name, "斯塔滕兰");
        assert_eq!(ship.class, ShipClass::Cruiser);
        assert_eq!(ship.tier, 8);

        let english = catalog
            .lookup(3248404240, ShipNameLanguage::EnUs)
            .expect("Statenland");
        assert_eq!(english.name, "Statenland");
    }

    #[test]
    fn unknown_ship_is_none() {
        let catalog = ShipCatalog::bundled().expect("catalog");
        assert!(catalog.lookup(1, ShipNameLanguage::ZhCn).is_none());
    }
}
