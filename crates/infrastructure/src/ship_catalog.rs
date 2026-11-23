//! Ship metadata served from the extracted game-asset bundle.
//!
//! There is no bundled ship list in the repository: `apps/asset-extractor`
//! writes `manifest.json` from `content/GameParams.data` plus the client's
//! `global.mo`, and [`ShipCatalog::from_manifest`] turns it into this lookup
//! table. Without a bundle the catalog is empty and callers fall back to
//! `#<id>` / [`ShipClass::Unknown`].

use std::collections::HashMap;

use neoradar_domain::{ShipClass, ShipInfo, ShipNameLanguage};
use neoradar_game_assets::{AssetBundle, BundleError, BundleManifest};

/// One resolved ship entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogEntry {
    pub id: i64,
    pub name_zh_cn: String,
    pub name_en_us: String,
    pub nation: String,
    pub class: ShipClass,
    pub tier: u8,
}

/// Runtime ship id lookup table.
#[derive(Clone, Debug, Default)]
pub struct ShipCatalog {
    entries: HashMap<i64, CatalogEntry>,
}

impl ShipCatalog {
    /// Empty catalog used when no asset bundle is available.
    pub fn empty() -> Self {
        Self::default()
    }

    /// Opens an extracted bundle directory and builds the catalog from it.
    pub fn from_bundle(directory: impl AsRef<std::path::Path>) -> Result<Self, BundleError> {
        let bundle = AssetBundle::open(directory)?;
        Ok(Self::from_manifest(bundle.manifest()))
    }

    /// Build the catalog from the extracted bundle manifest.
    pub fn from_manifest(manifest: &BundleManifest) -> Self {
        let entries =
            neoradar_game_assets::catalog_entries(manifest).map(|(id, record)| CatalogEntry {
                id,
                name_zh_cn: record.name_zh_cn.clone(),
                name_en_us: record.name_en_us.clone(),
                nation: record.nation.clone(),
                class: ShipClass::from_code(&record.class),
                tier: record.tier,
            });
        Self::from_entries(entries)
    }

    /// Build a catalog from explicit entries (tests and generated fixtures).
    pub fn from_entries(entries: impl IntoIterator<Item = CatalogEntry>) -> Self {
        Self {
            entries: entries.into_iter().map(|entry| (entry.id, entry)).collect(),
        }
    }

    /// Number of resolved ships.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether no ship metadata is available (missing bundle or empty test).
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    use neoradar_game_assets::manifest::{BundleManifest, SCHEMA, ShipRecord};

    fn entry(id: i64, zh: &str, en: &str) -> CatalogEntry {
        CatalogEntry {
            id,
            name_zh_cn: zh.into(),
            name_en_us: en.into(),
            nation: "usa".into(),
            class: ShipClass::Cruiser,
            tier: 8,
        }
    }

    #[test]
    fn lookup_returns_localized_name_class_and_tier() {
        let catalog = ShipCatalog::from_entries([entry(3248404240, "TestShip", "TestShipEN")]);
        let ship = catalog
            .lookup(3248404240, ShipNameLanguage::ZhCn)
            .expect("Statenland");
        assert_eq!(ship.name, "TestShip");
        assert_eq!(ship.class, ShipClass::Cruiser);
        assert_eq!(ship.tier, 8);

        let english = catalog
            .lookup(3248404240, ShipNameLanguage::EnUs)
            .expect("Statenland");
        assert_eq!(english.name, "TestShipEN");
    }

    #[test]
    fn unknown_ship_is_none() {
        let catalog = ShipCatalog::empty();
        assert!(catalog.lookup(1, ShipNameLanguage::ZhCn).is_none());
    }

    #[test]
    fn builds_from_the_bundle_manifest() {
        let manifest = BundleManifest {
            schema: SCHEMA,
            generated_by: "test".into(),
            client_build: Some("13533442".into()),
            locale: "zh_cn".into(),
            ships: BTreeMap::from([(
                "4179572688".to_string(),
                ShipRecord {
                    index: "PBSB110".into(),
                    name_zh_cn: "TestShip".into(),
                    name_en_us: "TestShipEN".into(),
                    nation: "uk".into(),
                    class: "BB".into(),
                    tier: 10,
                },
            )]),
            achievements: BTreeMap::new(),
            texts: BTreeMap::new(),
        };

        let catalog = ShipCatalog::from_manifest(&manifest);
        let ship = catalog
            .lookup(4179572688, ShipNameLanguage::ZhCn)
            .expect("Conqueror");
        assert_eq!(ship.name, "TestShip");
        assert_eq!(ship.class, ShipClass::Battleship);
        assert_eq!(ship.tier, 10);
        assert_eq!(catalog.len(), 1);
    }
}
