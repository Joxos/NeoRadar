//! The single interface to game-owned assets.
//!
//! Nothing here reads the game install: `apps/asset-extractor` is the only
//! program that unpacks `res_packages`, and it mirrors the client's GUI files
//! plus the ship/achievement/text tables into one bundle directory
//! (`apps/desktop/game-assets`, shipped as a Tauri resource). The app consumes
//! that bundle through [`GameAssetStore`]:
//!
//! - [`GameAssetStore::ship_catalog`] — ship names, class, tier, nation;
//! - [`GameAssetStore::snapshot`] — the icons, achievement names and localized
//!   strings of one battle, as the unified [`GameAssetsDto`].
//!
//! A missing bundle degrades to empty data and `#<id>` ship names; the app
//! never synthesizes game art or game text.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::Mutex;

use base64::Engine as _;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use neoradar_game_assets::{AssetBundle, BundleManifest};

use crate::ship_catalog::ShipCatalog;

/// Errors from opening an extracted bundle.
#[derive(Debug, Error)]
pub enum GameAssetsError {
    #[error("游戏资产目录不可用：{0}")]
    Missing(String),
    #[error("游戏资产清单损坏：{0}")]
    Manifest(String),
}

/// One game-owned asset in the app's unified representation.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameAsset {
    pub mime: String,
    /// Base64 payload; game bytes cross the UI boundary only through the store.
    pub data: String,
}

/// Everything the UI needs from the game client for one battle.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameAssetsDto {
    /// ship id -> `gui/ship_icons/<index>.png`
    pub ship_icons: BTreeMap<String, GameAsset>,
    /// ship id -> `gui/ship_dead_icons/<index>.png`
    pub ship_dead_icons: BTreeMap<String, GameAsset>,
    /// class code (`BB`/`CA`/`DD`/`CV`/`SS`) -> minimap class SVG
    pub class_icons: BTreeMap<String, GameAsset>,
    /// `frag`/`avia`/`exp`/`achievement` -> team-score header icon
    pub team_icons: BTreeMap<String, GameAsset>,
    /// `RIBBON_*` key -> `gui/ribbons/ribbon_*.png`
    pub ribbon_icons: BTreeMap<String, GameAsset>,
    /// The fixed achievement icon (laurel wreath around an anchor).
    pub achievement_icon: Option<GameAsset>,
    /// achievement id -> `gui/achievements/icon_achievement_<uiName>.png`
    pub achievement_icons: BTreeMap<String, GameAsset>,
    /// achievement id -> localized name from the bundle manifest
    pub achievement_names: BTreeMap<String, String>,
    /// Mastery badge sign (`Sign_1`, ...) -> `gui/mastery_system/<sign>_big.png`
    pub mastery_icons: BTreeMap<String, GameAsset>,
    /// `p<grade>`/`d<grade>` -> `gui/ship_achievements/excellence_mark*/big/mark_<grade>.png`
    pub moe_icons: BTreeMap<String, GameAsset>,
    /// Localized strings from the bundle manifest (tooltips, killed-by family).
    pub texts: BTreeMap<String, String>,
}

/// The battle-scoped subset of assets the UI asks for.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameAssetsRequest {
    #[serde(default)]
    pub ship_ids: Vec<i64>,
    #[serde(default)]
    pub achievement_ids: Vec<i64>,
    #[serde(default)]
    pub ribbon_keys: Vec<String>,
    /// Mastery badge signs (`No_Sign`, `Sign_1`, ...).
    #[serde(default)]
    pub mastery_signs: Vec<String>,
    /// Marks of Excellence to fetch icons for.
    #[serde(default)]
    pub moe_marks: Vec<MoeAssetRequest>,
}

/// One Mark of Excellence image request (personal or division).
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MoeAssetRequest {
    pub division: bool,
    pub grade: i64,
    pub nation: String,
}

const CLASS_ICON_FILES: [(&str, &str); 5] = [
    ("BB", "gui/fla/minimap/ship_icons/minimap_battleship.svg"),
    ("CA", "gui/fla/minimap/ship_icons/minimap_cruiser.svg"),
    ("DD", "gui/fla/minimap/ship_icons/minimap_destroyer.svg"),
    ("CV", "gui/fla/minimap/ship_icons/minimap_aircarrier.svg"),
    ("SS", "gui/fla/minimap/ship_icons/minimap_submarine.svg"),
];

const TEAM_ICON_FILES: [(&str, &str); 4] = [
    ("frag", "gui/service_kit/battle_results/icon_stat_frag.png"),
    ("avia", "gui/service_kit/battle_results/icon_stat_avia.png"),
    ("exp", "gui/service_kit/battle_results/icon_stat_exp.png"),
    (
        "achievement",
        "gui/service_kit/battle_results/icon_stat_achievement.png",
    ),
];

const ACHIEVEMENT_ICON: &str = "gui/achievements/icon_achievement.png";
const PNG: &str = "image/png";
const SVG: &str = "image/svg+xml";

/// Game assets served from one extracted bundle directory.
pub struct GameAssetStore {
    bundle: Option<AssetBundle>,
    cache: Mutex<HashMap<String, Option<GameAsset>>>,
}

impl GameAssetStore {
    /// Opens the bundle written by `neoradar-asset-extractor`.
    pub fn open(directory: impl AsRef<Path>) -> Result<Self, GameAssetsError> {
        let bundle = AssetBundle::open(directory).map_err(|error| match error {
            neoradar_game_assets::BundleError::Missing(path) => GameAssetsError::Missing(path),
            neoradar_game_assets::BundleError::Read(message) => GameAssetsError::Manifest(message),
            neoradar_game_assets::BundleError::Schema(schema) => {
                GameAssetsError::Manifest(format!("unsupported schema {schema}"))
            }
        })?;
        Ok(Self {
            bundle: Some(bundle),
            cache: Mutex::new(HashMap::new()),
        })
    }

    /// Store used when no bundle was extracted or shipped.
    pub fn unavailable() -> Self {
        Self {
            bundle: None,
            cache: Mutex::new(HashMap::new()),
        }
    }

    pub fn is_available(&self) -> bool {
        self.bundle.is_some()
    }

    pub fn directory(&self) -> Option<&Path> {
        self.bundle.as_ref().map(AssetBundle::root)
    }

    pub fn manifest(&self) -> Option<&BundleManifest> {
        self.bundle.as_ref().map(AssetBundle::manifest)
    }

    /// Ship lookup table built from the bundle manifest.
    pub fn ship_catalog(&self) -> ShipCatalog {
        match self.manifest() {
            Some(manifest) => ShipCatalog::from_manifest(manifest),
            None => ShipCatalog::empty(),
        }
    }

    fn asset(&self, virtual_path: &str, mime: &str) -> Option<GameAsset> {
        let mut cache = self.cache.lock().unwrap_or_else(|error| error.into_inner());
        if let Some(hit) = cache.get(virtual_path) {
            return hit.clone();
        }
        let asset = self
            .bundle
            .as_ref()
            .and_then(|bundle| bundle.read(virtual_path))
            .map(|bytes| GameAsset {
                mime: mime.to_string(),
                data: base64::engine::general_purpose::STANDARD.encode(bytes),
            });
        cache.insert(virtual_path.to_string(), asset.clone());
        asset
    }

    /// Builds the unified representation for one battle's assets. Missing
    /// individual assets are omitted instead of failing the snapshot.
    pub fn snapshot(&self, request: &GameAssetsRequest) -> GameAssetsDto {
        let mut dto = GameAssetsDto::default();
        let Some(manifest) = self.manifest() else {
            return dto;
        };

        for (code, path) in CLASS_ICON_FILES {
            if let Some(asset) = self.asset(path, SVG) {
                dto.class_icons.insert(code.to_string(), asset);
            }
        }
        for (kind, path) in TEAM_ICON_FILES {
            if let Some(asset) = self.asset(path, PNG) {
                dto.team_icons.insert(kind.to_string(), asset);
            }
        }
        dto.achievement_icon = self.asset(ACHIEVEMENT_ICON, PNG);

        for &id in &request.ship_ids {
            let Some(record) = manifest.ships.get(&id.to_string()) else {
                continue;
            };
            let key = id.to_string();
            if let Some(asset) = self.asset(&format!("gui/ship_icons/{}.png", record.index), PNG) {
                dto.ship_icons.insert(key.clone(), asset);
            }
            if let Some(asset) =
                self.asset(&format!("gui/ship_dead_icons/{}.png", record.index), PNG)
            {
                dto.ship_dead_icons.insert(key, asset);
            }
        }

        for &id in &request.achievement_ids {
            let Some(record) = manifest.achievements.get(&id.to_string()) else {
                continue;
            };
            let key = id.to_string();
            if let Some(asset) = self.asset(
                &format!("gui/achievements/icon_achievement_{}.png", record.ui_name),
                PNG,
            ) {
                dto.achievement_icons.insert(key.clone(), asset);
            }
            if !record.name.is_empty() {
                dto.achievement_names.insert(key, record.name.clone());
            }
        }

        for key in &request.ribbon_keys {
            if let Some(path) = ribbon_icon_path(key) {
                if let Some(asset) = self.asset(&path, PNG) {
                    dto.ribbon_icons.insert(key.clone(), asset);
                }
            }
        }

        for sign in &request.mastery_signs {
            let path = format!("gui/mastery_system/{}_big.png", sign.to_lowercase());
            if let Some(asset) = self.asset(&path, PNG) {
                dto.mastery_icons.insert(sign.clone(), asset);
            }
        }

        for mark in &request.moe_marks {
            let dir = if mark.division {
                "excellence_mark_divisions"
            } else {
                "excellence_mark"
            };
            let base = format!("mark_{}", mark.grade);
            // The client appends the nation only for the max grade.
            let asset = self
                .asset(
                    &format!(
                        "gui/ship_achievements/{dir}/big/{base}_{}.png",
                        mark.nation.to_lowercase()
                    ),
                    PNG,
                )
                .or_else(|| {
                    self.asset(&format!("gui/ship_achievements/{dir}/big/{base}.png"), PNG)
                });
            if let Some(asset) = asset {
                let key = format!("{}{}", if mark.division { "d" } else { "p" }, mark.grade);
                dto.moe_icons.insert(key, asset);
            }
        }

        dto.texts = manifest.texts.clone();
        dto
    }
}

/// `RIBBON_MAIN_CALIBER` -> `gui/ribbons/ribbon_main_caliber.png`
fn ribbon_icon_path(key: &str) -> Option<String> {
    let name = key.strip_prefix("RIBBON_")?.to_ascii_lowercase();
    (!name.is_empty()).then(|| format!("gui/ribbons/ribbon_{name}.png"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use neoradar_game_assets::manifest::{AchievementRecord, SCHEMA, ShipRecord};

    fn write(path: &Path, bytes: &[u8]) {
        std::fs::create_dir_all(path.parent().expect("parent")).expect("dirs");
        std::fs::write(path, bytes).expect("file");
    }

    fn bundle() -> tempfile::TempDir {
        let directory = tempfile::tempdir().expect("tempdir");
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
            achievements: BTreeMap::from([(
                "4288865200".to_string(),
                AchievementRecord {
                    ui_name: "PVE_ACHIEVEMENT".into(),
                    name: "TestAchievement".into(),
                },
            )]),
            texts: BTreeMap::from([(
                "IDS_BATTLE_STATS_DAMAGED_BY_1".to_string(),
                "text-1".to_string(),
            )]),
        };
        std::fs::write(
            directory.path().join("manifest.json"),
            serde_json::to_vec(&manifest).expect("manifest"),
        )
        .expect("write manifest");
        write(
            &directory.path().join("gui/ship_icons/PBSB110.png"),
            b"ship",
        );
        write(
            &directory.path().join("gui/ship_dead_icons/PBSB110.png"),
            b"dead",
        );
        write(
            &directory.path().join("gui/ribbons/ribbon_frag.png"),
            b"ribbon",
        );
        write(
            &directory
                .path()
                .join("gui/achievements/icon_achievement_PVE_ACHIEVEMENT.png"),
            b"achievement",
        );
        write(
            &directory
                .path()
                .join("gui/achievements/icon_achievement.png"),
            b"base",
        );
        write(
            &directory
                .path()
                .join("gui/fla/minimap/ship_icons/minimap_battleship.svg"),
            b"<svg/>",
        );
        directory
    }

    #[test]
    fn serves_ships_ribbons_and_texts_from_the_bundle() {
        let directory = bundle();
        let store = GameAssetStore::open(directory.path()).expect("open");
        let dto = store.snapshot(&GameAssetsRequest {
            ship_ids: vec![4179572688, 1],
            achievement_ids: vec![4288865200],
            ribbon_keys: vec!["RIBBON_FRAG".into(), "RIBBON_MISSING".into()],
            mastery_signs: vec![],
            moe_marks: vec![],
        });

        assert!(dto.ship_icons.contains_key("4179572688"));
        assert!(dto.ship_dead_icons.contains_key("4179572688"));
        assert!(!dto.ship_icons.contains_key("1"));
        assert!(dto.ribbon_icons.contains_key("RIBBON_FRAG"));
        assert!(!dto.ribbon_icons.contains_key("RIBBON_MISSING"));
        assert_eq!(dto.achievement_names["4288865200"], "TestAchievement");
        assert!(dto.achievement_icons.contains_key("4288865200"));
        assert!(dto.class_icons.contains_key("BB"));
        assert_eq!(dto.texts["IDS_BATTLE_STATS_DAMAGED_BY_1"], "text-1");

        let decoded = base64::engine::general_purpose::STANDARD
            .decode(&dto.ship_icons["4179572688"].data)
            .expect("base64");
        assert_eq!(decoded, b"ship");
    }

    #[test]
    fn builds_the_ship_catalog_from_the_manifest() {
        let directory = bundle();
        let store = GameAssetStore::open(directory.path()).expect("open");
        let catalog = store.ship_catalog();
        let ship = catalog
            .lookup(4179572688, neoradar_domain::ShipNameLanguage::ZhCn)
            .expect("Conqueror");
        assert_eq!(ship.name, "TestShip");
        assert_eq!(ship.tier, 10);
        assert_eq!(ship.nation, "uk");
        assert_eq!(ship.class, neoradar_domain::ShipClass::Battleship);
    }

    #[test]
    fn degrades_to_empty_data_without_a_bundle() {
        let store = GameAssetStore::unavailable();
        assert!(!store.is_available());
        assert!(store.ship_catalog().is_empty());
        assert!(
            store
                .snapshot(&GameAssetsRequest {
                    ship_ids: vec![1],
                    ..GameAssetsRequest::default()
                })
                .ship_icons
                .is_empty()
        );
    }

    #[test]
    fn rejects_a_bundle_without_a_manifest() {
        let directory = tempfile::tempdir().expect("tempdir");
        assert!(matches!(
            GameAssetStore::open(directory.path()),
            Err(GameAssetsError::Missing(_))
        ));
    }
}
