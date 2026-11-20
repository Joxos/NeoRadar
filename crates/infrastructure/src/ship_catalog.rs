//! Runtime ship metadata read from the installed game client.
//!
//! There is no bundled ship list. The game's `GameParams.data` supplies id,
//! class, tier and nation; `res/texts/<locale>/LC_MESSAGES/global.mo` supplies
//! localized names (`IDS_<index>`). When the game install is unavailable or a
//! ship is unknown, callers fall back to `#<id>` / [`ShipClass::Unknown`].

use std::collections::HashMap;
use std::path::Path;

use thiserror::Error;

use neoradar_domain::{ShipClass, ShipInfo, ShipNameLanguage};

/// Errors from loading ship metadata out of a game install.
#[derive(Debug, Error)]
pub enum CatalogError {
    #[error("game data could not be read: {0}")]
    GameData(String),
}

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
    /// Empty catalog used before a game path is configured or after a failure.
    pub fn empty() -> Self {
        Self::default()
    }

    /// Build the catalog from the installed game client.
    ///
    /// Reuses the game-assets opener, which already parses `GameParams.data`
    /// and the localized `global.mo` catalogs.
    pub fn from_game(game_root: &Path) -> Result<Self, CatalogError> {
        let assets = crate::game_assets::GameAssets::open(game_root)
            .map_err(|error| CatalogError::GameData(error.to_string()))?;
        Ok(assets.ship_catalog())
    }

    /// Build a catalog from explicit entries (tests and generated fixtures).
    pub fn from_entries(entries: impl IntoIterator<Item = CatalogEntry>) -> Self {
        Self {
            entries: entries.into_iter().map(|entry| (entry.id, entry)).collect(),
        }
    }

    /// Number of ships resolved from the game client.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether no ship metadata is available (missing game data or empty test).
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
        let catalog = ShipCatalog::from_entries([entry(3248404240, "斯塔滕兰", "Statenland")]);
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
        let catalog = ShipCatalog::empty();
        assert!(catalog.lookup(1, ShipNameLanguage::ZhCn).is_none());
    }

    #[test]
    fn missing_game_data_is_reported_not_synthesized() {
        let directory = tempfile::tempdir().expect("tempdir");
        assert!(ShipCatalog::from_game(directory.path()).is_err());
    }
}
