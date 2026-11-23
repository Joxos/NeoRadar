//! `manifest.json` of an extracted game-asset bundle.
//!
//! Everything the app needs that is not a file: ship metadata (id -> client
//! file index + localized names + class/tier/nation), achievement id -> icon
//! `uiName` and localized name, and the localized strings the settlement pages
//! print. Icons and other blobs live next to it under `gui/...`, mirroring the
//! client's virtual paths.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub const MANIFEST_FILE: &str = "manifest.json";
/// Bumped when the layout below changes incompatibly.
pub const SCHEMA: u32 = 1;

/// One ship from `content/GameParams.data`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShipRecord {
    /// Client index used by `gui/ship_icons/<index>.png` and
    /// `gui/ship_dead_icons/<index>.png`.
    pub index: String,
    pub name_zh_cn: String,
    pub name_en_us: String,
    pub nation: String,
    /// WG class code (`BB`/`CA`/`DD`/`CV`/`SS`/`??`).
    pub class: String,
    pub tier: u8,
}

/// One achievement from `content/GameParams.data`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AchievementRecord {
    /// `uiName`; the icon is `gui/achievements/icon_achievement_<uiName>.png`.
    pub ui_name: String,
    pub name: String,
}

/// Contents of `manifest.json`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BundleManifest {
    pub schema: u32,
    /// Command that produced the bundle, for provenance.
    pub generated_by: String,
    /// `bin/<build>` directory name from `game_info.xml`, when readable.
    pub client_build: Option<String>,
    /// Locale of the client catalog the strings came from.
    pub locale: String,
    /// Ship id (decimal string) -> record.
    pub ships: BTreeMap<String, ShipRecord>,
    /// Achievement id (decimal string) -> record.
    pub achievements: BTreeMap<String, AchievementRecord>,
    /// Localization key -> client string (tooltips and the killed-by family).
    pub texts: BTreeMap<String, String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_with_camel_case_fields_and_string_keys() {
        let manifest = BundleManifest {
            schema: SCHEMA,
            generated_by: "cargo run -p neoradar-asset-extractor".into(),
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
            texts: BTreeMap::new(),
        };

        let json = serde_json::to_value(&manifest).expect("serialize");
        assert_eq!(json["ships"]["4179572688"]["nameZhCn"], "TestShip");
        assert_eq!(json["ships"]["4179572688"]["index"], "PBSB110");
        assert_eq!(
            json["achievements"]["4288865200"]["uiName"],
            "PVE_ACHIEVEMENT"
        );
        assert_eq!(json["schema"], SCHEMA);
        let parsed: BundleManifest = serde_json::from_value(json).expect("deserialize");
        assert_eq!(parsed, manifest);
    }
}
