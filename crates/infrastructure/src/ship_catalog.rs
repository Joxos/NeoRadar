//! Runtime ship metadata read from the installed game client.
//!
//! There is no bundled ship list. `GameParams.data` supplies id, class, tier and
//! nation; `res/texts/<locale>/LC_MESSAGES/global.mo` supplies localized names.
//! When the game install is unavailable or a ship is unknown, callers fall back
//! to `#<id>` / [`ShipClass::Unknown`].

use std::collections::HashMap;
use std::path::Path;

use thiserror::Error;

use neoradar_domain::{ShipClass, ShipInfo, ShipNameLanguage};
use wowsunpack::data::idx;
use wowsunpack::data::pkg::PkgFileLoader;
use wowsunpack::game_params::provider::GameMetadataProvider;
use wowsunpack::game_params::types::GameParamProvider;

use crate::game_data;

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
    /// This opens the same `idx` / `res_packages` data used by game assets and
    /// is intentionally done once per game path. It never falls back to a
    /// bundled ship list.
    pub fn from_game(game_root: &Path) -> Result<Self, CatalogError> {
        let build = game_data::client_build(game_root);
        let build_dir = game_data::locate_build(game_root, build.as_deref())
            .ok_or_else(|| CatalogError::GameData("no game build directory".into()))?;

        let mut idx_files = Vec::new();
        for name in ["gui.idx", "system_data.idx"] {
            let bytes = std::fs::read(build_dir.join("idx").join(name))
                .map_err(|error| CatalogError::GameData(format!("{name}: {error}")))?;
            let mut cursor = std::io::Cursor::new(bytes.as_slice());
            idx_files.push(
                idx::parse(&mut cursor)
                    .map_err(|error| CatalogError::GameData(error.to_string()))?,
            );
        }
        let tree = idx::build_file_tree(&idx_files);
        let pkgs = PkgFileLoader::new(game_root.join("res_packages"));
        let provider = GameMetadataProvider::from_pkg(&tree, &pkgs)
            .map_err(|error| CatalogError::GameData(error.to_string()))?;

        let (zh, en) = load_localizations(&build_dir.join("res"));

        let mut entries = HashMap::new();
        for param in provider.params() {
            let Some(vehicle) = param.data().vehicle_ref() else {
                continue;
            };
            let id = i64::from(param.id());
            let key = provider.param_localization_id(param.id());
            let fallback = param.name().to_string();
            let name_zh = key
                .and_then(|key| zh.get(key))
                .cloned()
                .or_else(|| en.get(key.unwrap_or_default()).cloned())
                .unwrap_or_else(|| fallback.clone());
            let name_en = key
                .and_then(|key| en.get(key))
                .cloned()
                .or_else(|| zh.get(key.unwrap_or_default()).cloned())
                .unwrap_or(fallback);
            let class = param
                .species()
                .map(|species| class_from_species(&format!("{species:?}")))
                .unwrap_or(ShipClass::Unknown);
            entries.insert(
                id,
                CatalogEntry {
                    id,
                    name_zh_cn: if name_zh.trim().is_empty() {
                        format!("#{id}")
                    } else {
                        name_zh
                    },
                    name_en_us: if name_en.trim().is_empty() {
                        format!("#{id}")
                    } else {
                        name_en
                    },
                    nation: param.nation().to_string(),
                    class,
                    tier: u8::try_from(vehicle.level()).unwrap_or(0),
                },
            );
        }
        Ok(Self { entries })
    }

    /// Build a catalog from explicit entries (tests and generated fixtures).
    pub fn from_entries(entries: impl IntoIterator<Item = CatalogEntry>) -> Self {
        Self {
            entries: entries.into_iter().map(|entry| (entry.id, entry)).collect(),
        }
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

fn load_localizations(res: &Path) -> (HashMap<String, String>, HashMap<String, String>) {
    let mut zh = HashMap::new();
    let mut en = HashMap::new();
    for (language, locale) in [("zh", "zh_cn"), ("zh", "zh"), ("en", "en"), ("en", "en_us")] {
        let path = res
            .join("texts")
            .join(locale)
            .join("LC_MESSAGES")
            .join("global.mo");
        if let Some(entries) = std::fs::read(path)
            .ok()
            .and_then(|bytes| game_data::parse_mo(&bytes))
        {
            let target = if language == "zh" { &mut zh } else { &mut en };
            for (key, value) in entries {
                target.entry(key).or_insert(value);
            }
        }
    }
    (zh, en)
}

fn class_from_species(value: &str) -> ShipClass {
    let value = value.to_ascii_lowercase();
    if value.contains("battleship") {
        ShipClass::Battleship
    } else if value.contains("cruiser") {
        ShipClass::Cruiser
    } else if value.contains("destroyer") {
        ShipClass::Destroyer
    } else if value.contains("aircarrier") || value.contains("carrier") {
        ShipClass::Carrier
    } else if value.contains("submarine") {
        ShipClass::Submarine
    } else {
        ShipClass::Unknown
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
    fn species_debug_names_map_to_domain_classes() {
        assert_eq!(
            class_from_species("Known(Battleship)"),
            ShipClass::Battleship
        );
        assert_eq!(class_from_species("Known(AirCarrier)"), ShipClass::Carrier);
        assert_eq!(class_from_species("Unknown"), ShipClass::Unknown);
    }

    #[test]
    fn missing_game_data_is_reported_not_synthesized() {
        let directory = tempfile::tempdir().expect("tempdir");
        assert!(ShipCatalog::from_game(directory.path()).is_err());
    }
}
