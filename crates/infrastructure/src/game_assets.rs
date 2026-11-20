//! The single owner of game-install unpacking.
//!
//! Every game-owned image and table the UI needs (per-ship silhouettes,
//! ribbon/achievement/stat icons, class icons, localized achievement names)
//! is requested through [`GameAssets::snapshot`]. The app never stores game
//! assets: they are read from the client's `res_packages` at runtime and cross
//! the UI boundary as the unified [`GameAssetsDto`] representation.
//!
//! Sources inside the client (all paths are virtual paths inside the
//! `gui.idx`/`system_data.idx` + `res_packages` pair):
//! - `gui/ship_icons/<index>.png` / `gui/ship_dead_icons/<index>.png` — the
//!   team-score and detailed-report ship silhouettes (sunk variant included).
//! - `gui/fla/minimap/ship_icons/minimap_*.svg` — ship-class icons.
//! - `gui/ribbons/ribbon_*.png` — battle-performance ribbons.
//! - `gui/achievements/icon_achievement.png` — the fixed achievement icon
//!   (laurel wreath around an anchor), `icon_achievement_<uiName>.png` per
//!   achievement.
//! - `gui/service_kit/battle_results/icon_stat_{frag,avia,exp,achievement}.png`
//!   — team-score header icons.
//! - `content/GameParams.data` — `id -> index` (ships) and `id -> uiName`
//!   (achievements) tables.
//! - `res/texts/<locale>/LC_MESSAGES/global.mo` — localized achievement names.

use std::collections::{BTreeMap, HashMap};
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use base64::Engine as _;
use pickled::object::DictObject;
use pickled::value::{Dict, HashableValue, Shared, Value};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use wowsunpack::data::idx::{self, IdxFile};
use wowsunpack::data::pkg::PkgFileLoader;

use neoradar_domain::ShipClass;

use crate::game_data;
use crate::ship_catalog::{CatalogEntry, ShipCatalog};

/// Errors surfaced while opening a game install or unpacking an asset.
#[derive(Debug, Error)]
pub enum GameAssetsError {
    #[error("游戏目录无效：{0}")]
    BadRoot(String),
    #[error("游戏资产解包失败：{0}")]
    Unpack(String),
}

/// One unpacked game asset in the app's unified representation.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameAsset {
    pub mime: String,
    /// Base64 payload; game bytes never touch the disk.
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
    /// achievement id -> localized name from the client's `global.mo`
    pub achievement_names: BTreeMap<String, String>,
    /// achievement id -> `IDS_ACHIEVEMENT_TYPE_*` label (e.g. 英勇成就)
    pub achievement_types: BTreeMap<String, String>,
    /// achievement id -> the tooltip's condition description
    pub achievement_descriptions: BTreeMap<String, String>,
    /// achievement id -> the tooltip's battle-restriction line
    pub achievement_restrictions: BTreeMap<String, String>,
    /// Mastery badge sign (`Sign_1`, ...) -> `gui/mastery_system/<sign>_big.png`
    pub mastery_icons: BTreeMap<String, GameAsset>,
    /// `p<grade>`/`d<grade>` -> `gui/ship_achievements/excellence_mark*/big/mark_<grade>.png`
    pub moe_icons: BTreeMap<String, GameAsset>,
    /// Localized tooltip strings (keys listed in `TOOLTIP_TEXT_KEYS`).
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

/// Tooltip strings of the MoE/mastery badges
/// (`TooltipMarkOfExcellencePersonal`/`TooltipMastery` templates).
const TOOLTIP_TEXT_KEYS: &[&str] = &[
    "IDS_EXCELLENCE_MARK_SUBHEADER",
    "IDS_EXCELLENCE_MARK_HEADER_MARK_1",
    "IDS_EXCELLENCE_MARK_HEADER_MARK_2",
    "IDS_EXCELLENCE_MARK_HEADER_MARK_3",
    "IDS_EXCELLENCE_MARK_OBTAINED",
    "IDS_EXCELLENCE_MARK_RESTRICTIONS",
    "IDS_MARK_OF_EXCELLENCE_STATUS_OBTAINED",
    "IDS_MARK_OF_EXCELLENCE_STATUS_NOT_OBTAINED",
    "IDS_MARK_OF_EXCELLENCE_RECEIVE_DATE",
    "IDS_MARK_OF_EXCELLENCE_STATUS_QUALIFICATION_HEADER",
    "IDS_MARK_OF_EXCELLENCE_STATUS_QUALIFICATION_SUBHEADER",
    "IDS_MASTERY_GRADE_SUBHEADER",
    "IDS_MASTERY_GRADE_HEADER_NO_SIGN",
    "IDS_MASTERY_GRADE_HEADER_SIGN_1",
    "IDS_MASTERY_GRADE_HEADER_SIGN_2",
    "IDS_MASTERY_GRADE_HEADER_SIGN_3",
    "IDS_MASTERY_GRADE_HEADER_SIGN_M",
    "IDS_MASTERY_GRADE_BATTLE_CONDITION",
    "IDS_MASTERY_SYSTEM_DESCRIPTION",
    "IDS_MASTERY_STATUS_OBTAINED",
];

/// `RIBBON_MAIN_CALIBER` -> `gui/ribbons/ribbon_main_caliber.png`
fn ribbon_icon_path(key: &str) -> Option<String> {
    let name = key.strip_prefix("RIBBON_")?.to_ascii_lowercase();
    Some(format!("gui/ribbons/ribbon_{name}.png"))
}

/// `id -> index` (ships) and `id -> achievement meta` (achievements) from
/// GameParams; the meta feeds the client's `AchievementTooltip` template.
#[derive(Default)]
struct ParamsTables {
    ship_index: HashMap<i64, String>,
    ships: HashMap<i64, ShipMeta>,
    achievements: HashMap<i64, AchMeta>,
}

#[derive(Default)]
struct ShipMeta {
    index: String,
    name: String,
    species: String,
    nation: String,
    tier: u8,
}

#[derive(Default)]
struct AchMeta {
    ui_name: String,
    /// `IDS_ACHIEVEMENT_TYPE_*` key part, e.g. `honorable`.
    ui_type: String,
    /// Localization key of the battle-restriction line.
    restriction_ids: String,
    /// Localization key of the multiplicity line.
    multiple_ids: String,
    hide_multiplicity: bool,
    /// `constants` block used by `%(name)s` placeholders in descriptions.
    constants: HashMap<String, String>,
}

fn int_of(value: &Value) -> Option<i64> {
    match value {
        Value::I64(value) => Some(*value),
        Value::Int(value) => value.to_string().parse().ok(),
        _ => None,
    }
}

fn string_of(value: &Value) -> Option<String> {
    match value {
        Value::String(value) => Some(value.inner().clone()),
        _ => None,
    }
}

/// The `state` dictionary of a plain dict or of a `copy_reg._reconstructor`
/// object (how GameParams stores its entries).
fn dict_of(value: &Value) -> Option<Shared<Dict>> {
    match value {
        Value::Dict(dict) => Some(dict.clone()),
        Value::Object(object) => {
            let object = object.inner();
            let dict = object.as_any().downcast_ref::<DictObject>()?;
            Some(Shared::new(dict.state().clone()))
        }
        _ => None,
    }
}

fn field<'a>(dict: &'a Dict, name: &str) -> Option<&'a Value> {
    dict.get(&HashableValue::String(name.to_string().into()))
}

fn parse_game_params(data: Vec<u8>) -> Result<ParamsTables, GameAssetsError> {
    // GameParams.data is a zlib stream stored byte-reversed (the client's
    // `%bin.Z` container); the pickle then holds `copy_reg._reconstructor`
    // objects, so the reconstructor/recursive replacements are required.
    let mut reversed = data;
    reversed.reverse();
    let mut decompressed = flate2::read::ZlibDecoder::new(std::io::Cursor::new(reversed));
    let value = pickled::value_from_reader(
        &mut decompressed,
        pickled::DeOptions::default()
            .replace_unresolved_globals()
            .replace_recursive_structures()
            .replace_reconstructor_objects_structures()
            .decode_strings(),
    )
    .map_err(|error| GameAssetsError::Unpack(error.to_string()))?;

    // Modern builds wrap the table as `{"": {name: param}}`, older ones store
    // it flat or as the first element of a list/tuple.
    let root = match &value {
        Value::List(list) => list.inner().first().and_then(dict_of),
        Value::Tuple(tuple) => tuple.inner().first().and_then(dict_of),
        other => dict_of(other),
    }
    .ok_or_else(|| GameAssetsError::Unpack("GameParams 参数表缺失".into()))?;
    let wrapped = field(&root.inner(), "").and_then(dict_of);
    let params = wrapped.unwrap_or(root);

    let mut tables = ParamsTables::default();
    for (_key, param) in params.inner().iter() {
        let Some(param) = dict_of(param) else {
            continue;
        };
        let param = param.inner();
        let kind = field(&param, "typeinfo")
            .and_then(dict_of)
            .and_then(|info| field(&info.inner(), "type").and_then(string_of))
            .unwrap_or_default();
        let id = field(&param, "id").and_then(int_of).unwrap_or(0);
        let index = field(&param, "index")
            .and_then(string_of)
            .unwrap_or_default();
        let ui_name = field(&param, "uiName")
            .and_then(string_of)
            .unwrap_or_default();
        match kind.as_str() {
            "Ship" if id != 0 && !index.is_empty() => {
                let typeinfo = field(&param, "typeinfo").and_then(dict_of);
                let species = typeinfo
                    .as_ref()
                    .and_then(|info| field(&info.inner(), "species").and_then(string_of))
                    .unwrap_or_default();
                let nation = typeinfo
                    .as_ref()
                    .and_then(|info| field(&info.inner(), "nation").and_then(string_of))
                    .or_else(|| field(&param, "nation").and_then(string_of))
                    .unwrap_or_default();
                let tier = field(&param, "level")
                    .and_then(int_of)
                    .unwrap_or(0)
                    .clamp(0, u8::MAX as i64) as u8;
                let name = field(&param, "name")
                    .and_then(string_of)
                    .unwrap_or_default();
                tables.ship_index.insert(id, index.clone());
                tables.ships.insert(
                    id,
                    ShipMeta {
                        index,
                        name,
                        species,
                        nation,
                        tier,
                    },
                );
            }
            "Achievement" if id != 0 => {
                let constants = field(&param, "constants")
                    .and_then(dict_of)
                    .map(|dict| {
                        dict.inner()
                            .iter()
                            .filter_map(|(key, value)| {
                                let key = match key {
                                    HashableValue::String(key) => key.inner().clone(),
                                    _ => return None,
                                };
                                Some((key, format_constant(value)?))
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                let meta = AchMeta {
                    ui_name: if ui_name.is_empty() { index } else { ui_name },
                    ui_type: field(&param, "uiType")
                        .and_then(string_of)
                        .unwrap_or_default(),
                    restriction_ids: field(&param, "uiRestrictionIDS")
                        .and_then(string_of)
                        .unwrap_or_default(),
                    multiple_ids: field(&param, "multipleIDS")
                        .and_then(string_of)
                        .unwrap_or_default(),
                    hide_multiplicity: field(&param, "uiHideMultiplicity")
                        .map(|value| matches!(value, Value::Bool(true)))
                        .unwrap_or(false),
                    constants,
                };
                tables.achievements.insert(id, meta);
            }
            _ => {}
        }
    }
    Ok(tables)
}

/// The unpacked game install: parsed indices plus the two game tables. Opened
/// once per game root (fairly expensive — GameParams must be deserialized) and
/// cached; each [`GameAssets::snapshot`] then reads only the requested blobs.
/// The package reader is guarded by a mutex because the underlying unpacker is
/// not `Sync`.
pub struct GameAssets {
    root: PathBuf,
    idx_files: Vec<IdxFile>,
    params: ParamsTables,
    localization: HashMap<String, String>,
    localization_en: HashMap<String, String>,
    cache: Mutex<HashMap<String, Option<GameAsset>>>,
}

fn read_file(
    tree: &idx::FileNode,
    pkgs: &PkgFileLoader,
    path: &str,
) -> Result<Vec<u8>, GameAssetsError> {
    let node = tree
        .find(path)
        .map_err(|error| GameAssetsError::Unpack(format!("{path}: {error:?}")))?;
    let mut out = Vec::new();
    node.read_file(pkgs, &mut out)
        .map_err(|error| GameAssetsError::Unpack(format!("{path}: {error:?}")))?;
    Ok(out)
}

impl GameAssets {
    /// Reads the client's idx/pkg pair and the two game tables.
    pub fn open(game_root: &Path) -> Result<GameAssets, GameAssetsError> {
        if game_root.as_os_str().is_empty() {
            return Err(GameAssetsError::BadRoot("未设置游戏目录".into()));
        }
        let build = game_data::client_build(game_root);
        let build_dir = game_data::locate_build(game_root, build.as_deref()).ok_or_else(|| {
            GameAssetsError::BadRoot(format!("{} 下没有可用的构建目录", game_root.display()))
        })?;

        let mut idx_files = Vec::new();
        for name in ["gui.idx", "system_data.idx"] {
            let bytes = std::fs::read(build_dir.join("idx").join(name))
                .map_err(|error| GameAssetsError::Unpack(format!("{name}: {error}")))?;
            let mut cursor = Cursor::new(bytes.as_slice());
            idx_files.push(
                idx::parse(&mut cursor)
                    .map_err(|error| GameAssetsError::Unpack(error.to_string()))?,
            );
        }

        let tree = idx::build_file_tree(&idx_files);
        let pkgs = PkgFileLoader::new(game_root.join("res_packages"));
        let params = parse_game_params(read_file(&tree, &pkgs, "content/GameParams.data")?)?;

        let res = build_dir.join("res");
        let localization = game_data::find_localization_file(&res)
            .and_then(|path| std::fs::read(path).ok())
            .and_then(|bytes| game_data::parse_mo(&bytes))
            .map(|entries| entries.into_iter().collect())
            .unwrap_or_default();
        let localization_en = game_data::find_localization_file_for(&res, "en_us")
            .or_else(|| game_data::find_localization_file_for(&res, "en"))
            .and_then(|path| std::fs::read(path).ok())
            .and_then(|bytes| game_data::parse_mo(&bytes))
            .map(|entries| entries.into_iter().collect())
            .unwrap_or_default();

        Ok(GameAssets {
            root: game_root.to_path_buf(),
            idx_files,
            params,
            localization,
            localization_en,
            cache: Mutex::new(HashMap::new()),
        })
    }

    /// Build a ship lookup table from the already-parsed GameParams tables.
    /// Names come from `IDS_<index>` in the client localization catalogs.
    pub fn ship_catalog(&self) -> ShipCatalog {
        let entries = self.params.ships.iter().filter_map(|(id, meta)| {
            if meta.index.is_empty() {
                return None;
            }
            let key = format!("IDS_{}", meta.index);
            let zh = self
                .localization
                .get(&key)
                .or_else(|| self.localization_en.get(&key))
                .cloned()
                .unwrap_or_else(|| meta.name.clone());
            let en = self
                .localization_en
                .get(&key)
                .or_else(|| self.localization.get(&key))
                .cloned()
                .unwrap_or_else(|| meta.name.clone());
            Some(CatalogEntry {
                id: *id,
                name_zh_cn: zh,
                name_en_us: en,
                nation: meta.nation.to_ascii_lowercase(),
                class: class_from_species(&meta.species),
                tier: meta.tier,
            })
        });
        ShipCatalog::from_entries(entries)
    }

    fn asset(
        &self,
        tree: &idx::FileNode,
        pkgs: &PkgFileLoader,
        path: &str,
        mime: &str,
    ) -> Option<GameAsset> {
        let mut cache = self.cache.lock().unwrap_or_else(|error| error.into_inner());
        if let Some(hit) = cache.get(path) {
            return hit.clone();
        }
        let asset = read_file(tree, pkgs, path).ok().map(|bytes| GameAsset {
            mime: mime.to_string(),
            data: base64::engine::general_purpose::STANDARD.encode(bytes),
        });
        cache.insert(path.to_string(), asset.clone());
        asset
    }

    /// Build the unified representation for one battle's assets. Missing
    /// individual assets are omitted instead of failing the snapshot.
    pub fn snapshot(&self, request: &GameAssetsRequest) -> GameAssetsDto {
        let tree = idx::build_file_tree(&self.idx_files);
        let pkgs = PkgFileLoader::new(self.root.join("res_packages"));
        let mut dto = GameAssetsDto::default();
        for (code, path) in CLASS_ICON_FILES {
            if let Some(asset) = self.asset(&tree, &pkgs, path, SVG) {
                dto.class_icons.insert(code.to_string(), asset);
            }
        }
        for (kind, path) in TEAM_ICON_FILES {
            if let Some(asset) = self.asset(&tree, &pkgs, path, PNG) {
                dto.team_icons.insert(kind.to_string(), asset);
            }
        }
        dto.achievement_icon = self.asset(&tree, &pkgs, ACHIEVEMENT_ICON, PNG);

        for &id in &request.ship_ids {
            let Some(index) = self.params.ship_index.get(&id) else {
                continue;
            };
            let key = id.to_string();
            if let Some(asset) =
                self.asset(&tree, &pkgs, &format!("gui/ship_icons/{index}.png"), PNG)
            {
                dto.ship_icons.insert(key.clone(), asset);
            }
            if let Some(asset) = self.asset(
                &tree,
                &pkgs,
                &format!("gui/ship_dead_icons/{index}.png"),
                PNG,
            ) {
                dto.ship_dead_icons.insert(key, asset);
            }
        }
        for &id in &request.achievement_ids {
            let Some(meta) = self.params.achievements.get(&id) else {
                continue;
            };
            let key = id.to_string();
            if let Some(asset) = self.asset(
                &tree,
                &pkgs,
                &format!("gui/achievements/icon_achievement_{}.png", meta.ui_name),
                PNG,
            ) {
                dto.achievement_icons.insert(key.clone(), asset);
            }
            if let Some(name) = self
                .localization
                .get(&format!("IDS_ACHIEVEMENT_{}", meta.ui_name))
            {
                dto.achievement_names.insert(key.clone(), name.clone());
            }
            if let Some(kind) = self.localization.get(&format!(
                "IDS_ACHIEVEMENT_TYPE_{}",
                meta.ui_type.to_uppercase()
            )) {
                dto.achievement_types.insert(key.clone(), kind.clone());
            }
            if let Some(description) = self
                .localization
                .get(&format!("IDS_ACHIEVEMENT_DESCRIPTION_{}", meta.ui_name))
            {
                dto.achievement_descriptions.insert(
                    key.clone(),
                    render_placeholders(description, &meta.constants),
                );
            }
            // The client's tooltip joins the restriction and multiplicity lines.
            let restriction = [
                meta.restriction_ids.as_str(),
                if meta.hide_multiplicity {
                    ""
                } else {
                    meta.multiple_ids.as_str()
                },
            ]
            .iter()
            .filter_map(|key| self.localization.get(*key))
            .map(|text| render_placeholders(text, &meta.constants))
            .collect::<Vec<_>>()
            .join(" ");
            if !restriction.is_empty() {
                dto.achievement_restrictions.insert(key, restriction);
            }
        }
        for key in &request.ribbon_keys {
            if let Some(path) = ribbon_icon_path(key) {
                if let Some(asset) = self.asset(&tree, &pkgs, &path, PNG) {
                    dto.ribbon_icons.insert(key.clone(), asset);
                }
            }
        }
        for sign in &request.mastery_signs {
            let path = format!("gui/mastery_system/{}_big.png", sign.to_lowercase());
            if let Some(asset) = self.asset(&tree, &pkgs, &path, PNG) {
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
                    &tree,
                    &pkgs,
                    &format!(
                        "gui/ship_achievements/{dir}/big/{}_{}.png",
                        base,
                        mark.nation.to_lowercase()
                    ),
                    PNG,
                )
                .or_else(|| {
                    self.asset(
                        &tree,
                        &pkgs,
                        &format!("gui/ship_achievements/{dir}/big/{base}.png"),
                        PNG,
                    )
                });
            if let Some(asset) = asset {
                let key = format!("{}{}", if mark.division { "d" } else { "p" }, mark.grade);
                dto.moe_icons.insert(key, asset);
            }
        }
        for key in TOOLTIP_TEXT_KEYS {
            if let Some(text) = self.localization.get(*key) {
                dto.texts.insert((*key).to_string(), text.clone());
            }
        }
        dto
    }
}

fn class_from_species(value: &str) -> ShipClass {
    match value.to_ascii_lowercase().as_str() {
        "battleship" | "bb" => ShipClass::Battleship,
        "cruiser" | "ca" | "cl" => ShipClass::Cruiser,
        "destroyer" | "dd" => ShipClass::Destroyer,
        "aircarrier" | "carrier" | "cv" => ShipClass::Carrier,
        "submarine" | "ss" => ShipClass::Submarine,
        _ => ShipClass::Unknown,
    }
}

fn format_constant(value: &Value) -> Option<String> {
    match value {
        Value::String(value) => Some(value.inner().clone()),
        Value::I64(value) => Some(value.to_string()),
        Value::Int(value) => Some(value.to_string()),
        Value::F64(value) => Some(format_number(*value)),
        Value::Bool(value) => Some(value.to_string()),
        _ => None,
    }
}

fn format_number(value: f64) -> String {
    if !value.is_finite() {
        return value.to_string();
    }
    if value.fract() == 0.0 {
        return (value as i64).to_string();
    }
    value.to_string()
}

/// Render the client's Python-style `%(name)s` description placeholders from
/// the achievement's `constants` block.
fn render_placeholders(text: &str, constants: &HashMap<String, String>) -> String {
    let mut output = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("%(") {
        output.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find(')') else {
            output.push_str("%(");
            rest = after;
            continue;
        };
        let name = &after[..end];
        let mut chars = after[end + 1..].chars();
        let Some(kind) = chars.next() else {
            output.push_str("%(");
            rest = after;
            continue;
        };
        if kind != 's' && kind != 'd' {
            output.push_str("%(");
            rest = after;
            continue;
        }
        match placeholder_value(name, constants) {
            Some(value) => output.push_str(&value),
            None => output.push_str(&rest[start..start + 2 + end + 2]),
        }
        rest = &after[end + 1 + kind.len_utf8()..];
    }
    output.push_str(rest);
    output
}

fn placeholder_value(name: &str, constants: &HashMap<String, String>) -> Option<String> {
    if let Some(value) = constants.get(name) {
        return Some(value.clone());
    }
    let base = name.strip_suffix("_percent")?;
    let raw = constants.get(base)?;
    let value = raw.parse::<f64>().ok()?;
    let percent = if value <= 1.0 { value * 100.0 } else { value };
    Some(format!("{}%", format_number(percent)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_ribbon_keys_to_client_icons() {
        assert_eq!(
            ribbon_icon_path("RIBBON_MAIN_CALIBER").as_deref(),
            Some("gui/ribbons/ribbon_main_caliber.png")
        );
        assert_eq!(ribbon_icon_path("MAIN_CALIBER"), None);
    }

    #[test]
    fn default_assets_are_empty() {
        let dto = GameAssetsDto::default();
        assert!(dto.ship_icons.is_empty());
        assert!(dto.achievement_icon.is_none());
    }

    #[test]
    fn renders_python_placeholders_from_achievement_constants() {
        let constants = HashMap::from([
            ("victimsCount".to_string(), "6".to_string()),
            ("damageRatio".to_string(), "0.2".to_string()),
        ]);
        assert_eq!(
            render_placeholders(
                "至少对%(victimsCount)s艘敌方舰船造成伤害，每艘至少%(damageRatio_percent)s。",
                &constants
            ),
            "至少对6艘敌方舰船造成伤害，每艘至少20%。"
        );
        assert_eq!(
            render_placeholders("未知 %(missing)s 占位符", &constants),
            "未知 %(missing)s 占位符"
        );
    }
}
