//! Turns a game install into the asset bundle the app reads.
//!
//! Ported from the old runtime unpacker: it opens `gui.idx`/`system_data.idx`
//! plus `res_packages`, parses `GameParams.data` and the client's `global.mo`,
//! mirrors the GUI files the UI uses, and writes `manifest.json` next to them.

use std::collections::{BTreeMap, HashMap};
use std::io::Cursor;
use std::path::Path;

use neoradar_domain::ShipClass;
use neoradar_game_assets::manifest::{
    AchievementRecord, BundleManifest, MANIFEST_FILE, SCHEMA, ShipRecord,
};
use pickled::object::DictObject;
use pickled::value::{Dict, HashableValue, Shared, Value};
use thiserror::Error;
use wowsunpack::data::idx::{self, FileNode};
use wowsunpack::data::pkg::PkgFileLoader;

use crate::game_data;

/// Recorded in `manifest.json` so the bundle can be traced back to this tool.
pub(crate) const GENERATED_BY: &str = "cargo run -p neoradar-asset-extractor";

/// Localization families mirrored into `manifest.texts`: battle-result rows
/// (including the killed-by family), ribbon labels and map names.
const TEXT_PREFIXES: &[&str] = &[
    "IDS_BATTLE_STATS_",
    "IDS_RIBBON_RIBBON_",
    "IDS_RIBBON_SUBRIBBON_",
    "IDS_SPACES/",
];

/// Individual keys outside those families that the settlement pages print.
const TEXT_KEYS: &[&str] = &[
    // Result header / battle-type names.
    "IDS_ADECK_RESULT_POSITIVE",
    "IDS_ADECK_RESULT_NEGATIVE",
    "IDS_BATTLE_FINISHED",
    "IDS_RANDOMBATTLE",
    "IDS_COOPERATIVEBATTLE",
    "IDS_RANKEDBATTLE",
    "IDS_CLANBATTLE",
    "IDS_BRAWLBATTLE",
    "IDS_EVENTBATTLE",
    // Ship classes.
    "IDS_BATTLESHIP",
    "IDS_CRUISER",
    "IDS_DESTROYER",
    "IDS_AIRCARRIER",
    "IDS_SUBMARINE",
    // Personal page.
    "IDS_BATTLE_START_TIME",
    "IDS_TOTAL_DAMAGE",
    "IDS_BATTLE_EFFICIENCY",
    // Economy page.
    "IDS_CURRENCY_CREDITS",
    "IDS_CURRENCY_FREE_XP",
    "IDS_MODIFIERS",
    "IDS_SPENT_PER_BATTLE",
    "IDS_TOTAL",
    "IDS_AUTO_SERVICE",
    "IDS_WITHOUT_PREM",
    "IDS_WITH_PREM_WOWS",
    // Detailed report rows that live outside `IDS_BATTLE_STATS_*`.
    "IDS_MAIN_CALIBER",
    "IDS_SECONDARY_CALIBER",
    "IDS_BATTLEHINT_TYPE_AP",
    "IDS_BATTLEHINT_TYPE_CS",
    "IDS_SHOTS",
    "IDS_BOMBS",
    "IDS_ROCKETS",
    "IDS_TORPEDOES",
    "IDS_ADDITIONAL",
    "IDS_AIR_DEFENSE",
    "IDS_FIGHTER",
    "IDS_DAMAGED_MODULES",
    "IDS_RECEIVED_AIRPLANES_KILLED",
    "IDS_DESTROYED_ENEMY_SHIPS_RESULT_SCREEN",
    "IDS_SHIPS_DAMAGED",
    // Team page.
    "IDS_ALLY_TEAM",
    "IDS_MY_ACHIEVEMENTS",
    "IDS_PLAYERS_ACHIEVEMENTS",
    "IDS_ACHIEVEMENT_TYPE_COMMON",
    // Damage sources shared with the detailed report.
    "IDS_SHIP_PARAM_LASER",
    "IDS_SHIP_PARAM_WAVE_AMMO",
    "IDS_NAVAL_MINES",
    "IDS_EVENT",
    // Economy bonus/expense rows.
    "IDS_CLAN_SUPPLY_BONUS",
    "IDS_FIRST_WIN",
    "IDS_AUTO_SERVICE",
    "IDS_CAMOUFLAGE",
    "IDS_SIGNALS",
    "IDS_AUTOREPLENISHMENT_ECOBOOSTS_PBS",
];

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

/// Client directories mirrored into the bundle as a whole.
const MIRRORED_DIRS: &[&str] = &[
    "gui/ship_icons",
    "gui/ship_dead_icons",
    "gui/ribbons",
    "gui/achievements",
    "gui/mastery_system",
    "gui/ship_achievements",
];

/// Client directories where only some files are needed.
const MIRRORED_PREFIX_DIRS: &[(&str, &[&str])] = &[
    ("gui/fla/minimap/ship_icons", &["minimap_"]),
    ("gui/service_kit/battle_results", &["icon_stat_"]),
];

/// Errors surfaced while reading the install or writing the bundle.
#[derive(Debug, Error)]
pub(crate) enum ExtractError {
    #[error("游戏目录无效：{0}")]
    BadRoot(String),
    #[error("游戏数据解包失败：{0}")]
    Unpack(String),
    #[error("游戏资产写入失败：{0}")]
    Write(String),
}

/// What one extraction produced.
#[derive(Debug, Clone)]
pub(crate) struct Summary {
    pub client_build: Option<String>,
    pub locale: String,
    pub ships: usize,
    pub achievements: usize,
    pub texts: usize,
    pub files: usize,
    pub bytes: u64,
}

/// Reads the install at `game_root` and writes the bundle to `out`.
pub(crate) fn extract(game_root: &Path, out: &Path) -> Result<Summary, ExtractError> {
    if game_root.as_os_str().is_empty() {
        return Err(ExtractError::BadRoot("未设置游戏目录".into()));
    }
    let build = game_data::client_build(game_root);
    let build_dir = game_data::locate_build(game_root, build.as_deref()).ok_or_else(|| {
        ExtractError::BadRoot(format!("{} 下没有可用的构建目录", game_root.display()))
    })?;

    let mut idx_files = Vec::new();
    for name in ["gui.idx", "system_data.idx"] {
        let bytes = std::fs::read(build_dir.join("idx").join(name))
            .map_err(|error| ExtractError::Unpack(format!("{name}: {error}")))?;
        let mut cursor = Cursor::new(bytes.as_slice());
        idx_files.push(
            idx::parse(&mut cursor).map_err(|error| ExtractError::Unpack(error.to_string()))?,
        );
    }

    let tree = idx::build_file_tree(&idx_files);
    let pkgs = PkgFileLoader::new(game_root.join("res_packages"));
    let params = parse_game_params(read_virtual(&tree, &pkgs, "content/GameParams.data")?)?;

    let res = build_dir.join("res");
    let (locale, localization) = game_data::find_localization_file(&res)
        .and_then(|(locale, path)| {
            let entries = game_data::parse_mo(&std::fs::read(path).ok()?)?;
            Some((
                locale.to_string(),
                entries.into_iter().collect::<HashMap<_, _>>(),
            ))
        })
        .unwrap_or_else(|| ("zh_cn".to_string(), HashMap::new()));
    let localization_en = game_data::find_localization_file_for(&res, "en_us")
        .or_else(|| game_data::find_localization_file_for(&res, "en"))
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|bytes| game_data::parse_mo(&bytes))
        .map(|entries| entries.into_iter().collect::<HashMap<_, _>>())
        .unwrap_or_default();

    // A stale bundle must not leave icons of ships that were removed.
    let gui = out.join("gui");
    if gui.is_dir() {
        std::fs::remove_dir_all(&gui)
            .map_err(|error| ExtractError::Write(format!("{}: {error}", gui.display())))?;
    }
    let mut stats = Stats::default();
    for directory in MIRRORED_DIRS {
        mirror(&tree, &pkgs, out, directory, &[], &mut stats);
    }
    for (directory, prefixes) in MIRRORED_PREFIX_DIRS {
        mirror(&tree, &pkgs, out, directory, prefixes, &mut stats);
    }

    let mut ships = BTreeMap::new();
    for (id, meta) in &params.ships {
        let key = format!("IDS_{}", meta.index);
        let zh = localization
            .get(&key)
            .or_else(|| localization_en.get(&key))
            .cloned()
            .unwrap_or_else(|| meta.name.clone());
        let en = localization_en
            .get(&key)
            .or_else(|| localization.get(&key))
            .cloned()
            .unwrap_or_else(|| meta.name.clone());
        ships.insert(
            id.to_string(),
            ShipRecord {
                index: meta.index.clone(),
                name_zh_cn: zh,
                name_en_us: en,
                nation: meta.nation.to_ascii_lowercase(),
                class: class_from_species(&meta.species).code().to_string(),
                tier: meta.tier,
            },
        );
    }

    let mut achievements = BTreeMap::new();
    for (id, meta) in &params.achievements {
        let name = localization
            .get(&format!("IDS_ACHIEVEMENT_{}", meta.ui_name))
            .cloned()
            .unwrap_or_default();
        achievements.insert(
            id.to_string(),
            AchievementRecord {
                ui_name: meta.ui_name.clone(),
                name,
            },
        );
    }

    let mut texts = BTreeMap::new();
    for (key, text) in &localization {
        if TEXT_PREFIXES.iter().any(|prefix| key.starts_with(prefix)) {
            texts.insert(key.clone(), text.clone());
        }
    }
    for key in TOOLTIP_TEXT_KEYS.iter().chain(TEXT_KEYS) {
        if let Some(text) = localization.get(*key) {
            texts.insert((*key).to_string(), text.clone());
        }
    }

    let manifest = BundleManifest {
        schema: SCHEMA,
        generated_by: GENERATED_BY.to_string(),
        client_build: build.clone(),
        locale: locale.clone(),
        ships,
        achievements,
        texts,
    };
    write_manifest(out, &manifest)?;

    Ok(Summary {
        client_build: build,
        locale,
        ships: manifest.ships.len(),
        achievements: manifest.achievements.len(),
        texts: manifest.texts.len(),
        files: stats.files,
        bytes: stats.bytes,
    })
}

fn write_manifest(out: &Path, manifest: &BundleManifest) -> Result<(), ExtractError> {
    std::fs::create_dir_all(out)
        .map_err(|error| ExtractError::Write(format!("{}: {error}", out.display())))?;
    let mut json = serde_json::to_string_pretty(manifest)
        .map_err(|error| ExtractError::Write(error.to_string()))?;
    json.push('\n');
    let path = out.join(MANIFEST_FILE);
    std::fs::write(&path, json)
        .map_err(|error| ExtractError::Write(format!("{}: {error}", path.display())))
}

#[derive(Default)]
struct Stats {
    files: usize,
    bytes: u64,
}

/// Copies `virtual_dir` (recursively) to `<out>/<virtual_dir>`.
fn mirror(
    tree: &FileNode,
    pkgs: &PkgFileLoader,
    out: &Path,
    virtual_dir: &str,
    name_prefixes: &[&str],
    stats: &mut Stats,
) {
    let Ok(node) = tree.find(virtual_dir) else {
        return;
    };
    copy_children(&node, pkgs, out, virtual_dir, name_prefixes, stats);
}

fn copy_children(
    node: &FileNode,
    pkgs: &PkgFileLoader,
    out: &Path,
    virtual_prefix: &str,
    name_prefixes: &[&str],
    stats: &mut Stats,
) {
    for (name, child) in node.children() {
        let virtual_path = format!("{virtual_prefix}/{name}");
        if !child.is_file() {
            copy_children(child, pkgs, out, &virtual_path, name_prefixes, stats);
            continue;
        }
        if !name_prefixes.is_empty() && !name_prefixes.iter().any(|prefix| name.starts_with(prefix))
        {
            continue;
        }
        let mut bytes = Vec::new();
        if child.read_file(pkgs, &mut bytes).is_err() {
            continue;
        }
        let target = out.join(&virtual_path);
        let Some(parent) = target.parent() else {
            continue;
        };
        if std::fs::create_dir_all(parent).is_err() || std::fs::write(&target, &bytes).is_err() {
            continue;
        }
        stats.files += 1;
        stats.bytes += bytes.len() as u64;
    }
}

fn read_virtual(
    tree: &FileNode,
    pkgs: &PkgFileLoader,
    path: &str,
) -> Result<Vec<u8>, ExtractError> {
    let node = tree
        .find(path)
        .map_err(|error| ExtractError::Unpack(format!("{path}: {error:?}")))?;
    let mut out = Vec::new();
    node.read_file(pkgs, &mut out)
        .map_err(|error| ExtractError::Unpack(format!("{path}: {error:?}")))?;
    Ok(out)
}

/// `id -> index`, names and class data (ships) plus icon `uiName` (achievements).
#[derive(Default)]
struct ParamsTables {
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

fn class_from_species(value: &str) -> ShipClass {
    ShipClass::from_code(match value.to_ascii_lowercase().as_str() {
        "battleship" | "bb" => "BB",
        "cruiser" | "ca" | "cl" => "CA",
        "destroyer" | "dd" => "DD",
        "aircarrier" | "carrier" | "cv" => "CV",
        "submarine" | "ss" => "SS",
        _ => "??",
    })
}

fn parse_game_params(data: Vec<u8>) -> Result<ParamsTables, ExtractError> {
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
    .map_err(|error| ExtractError::Unpack(error.to_string()))?;

    // Modern builds wrap the table as `{"": {name: param}}`, older ones store
    // it flat or as the first element of a list/tuple.
    let root = match &value {
        Value::List(list) => list.inner().first().and_then(dict_of),
        Value::Tuple(tuple) => tuple.inner().first().and_then(dict_of),
        other => dict_of(other),
    }
    .ok_or_else(|| ExtractError::Unpack("GameParams 参数表缺失".into()))?;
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
                tables.achievements.insert(
                    id,
                    AchMeta {
                        ui_name: if ui_name.is_empty() { index } else { ui_name },
                    },
                );
            }
            _ => {}
        }
    }
    Ok(tables)
}
