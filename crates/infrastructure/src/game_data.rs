use std::path::{Path, PathBuf};

use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum GameDataError {
    #[error("game path is empty")]
    MissingPath,
    #[error("game_info.xml was not found under {0}")]
    MissingGameInfo(String),
    #[error("game data could not be read: {0}")]
    Io(#[from] std::io::Error),
    #[error("game localization is malformed")]
    Localization,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameShipName {
    pub key: String,
    pub name: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldIndex {
    pub name: String,
    pub index: usize,
    pub source: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameDataReport {
    pub game_path: String,
    pub client_version: Option<String>,
    pub build: Option<String>,
    pub locale: Option<String>,
    pub localization_file: Option<String>,
    pub localization_entries: usize,
    pub ship_names: Vec<GameShipName>,
    pub scripts_zip: Option<String>,
    pub field_indices: Vec<FieldIndex>,
    pub notes: Vec<String>,
}

/// Scan the loose, display-only data of a World of Warships install:
/// game_info.xml, the loose gettext localization and scripts.zip.
///
/// We deliberately do not rewrite the bundled ship catalog or the result-field
/// map. GameParams and icons live in `res_packages` and need a package
/// unpacker; the battle-results field indices come from wows-constants, not
/// from the install.
pub fn scan_game_data(game_path: &Path) -> Result<GameDataReport, GameDataError> {
    if game_path.as_os_str().is_empty() {
        return Err(GameDataError::MissingPath);
    }
    let info_path = game_path.join("game_info.xml");
    if !info_path.is_file() {
        return Err(GameDataError::MissingGameInfo(
            game_path.display().to_string(),
        ));
    }
    let info = std::fs::read_to_string(&info_path)?;
    let client_version = attribute(&info, "version", "client", "installed");
    let locale =
        element_text(&info, "content_localization").or_else(|| element_text(&info, "localization"));

    let build = client_build(game_path);
    let res = locate_res(game_path, build.as_deref());

    let (localization_file, localization_entries, ship_names) = res
        .as_deref()
        .and_then(find_localization_file)
        .map(|path| parse_localization(&path))
        .transpose()?
        .unwrap_or((None, 0, Vec::new()));

    let scripts_zip = res
        .as_deref()
        .map(|res| res.join("scripts.zip"))
        .filter(|path| path.is_file())
        .map(|path| path.display().to_string());

    let mut notes = vec![
        "船名读取自游戏本地化 global.mo；GameParams 中的舰种/等级/ID 映射由 game_assets 模块运行时解包。"
            .to_string(),
        "结算字段索引不是安装目录里的散装数据，当前仍使用内置 wows-constants；scripts.zip 是编译后的 pyc，未自动解析。"
            .to_string(),
        "这个页面仅展示扫描结果，不会改动内置船只目录或结算字段。".to_string(),
    ];
    if scripts_zip.is_none() {
        notes.push("未找到 res/scripts.zip。".to_string());
    }

    Ok(GameDataReport {
        game_path: game_path.display().to_string(),
        client_version,
        build,
        locale,
        localization_file,
        localization_entries,
        ship_names,
        scripts_zip,
        field_indices: field_indices(),
        notes,
    })
}

/// The client build number from `game_info.xml` (the `bin/<build>` directory).
pub(crate) fn client_build(game_path: &Path) -> Option<String> {
    let info = std::fs::read_to_string(game_path.join("game_info.xml")).ok()?;
    attribute(&info, "version", "client", "installed")
        .as_deref()
        .and_then(|version| version.rsplit('.').next())
        .filter(|value| value.chars().all(|character| character.is_ascii_digit()))
        .map(str::to_string)
}

/// The `bin/<build>` directory of the install (newest when the build is unknown).
pub(crate) fn locate_build(game_path: &Path, build: Option<&str>) -> Option<PathBuf> {
    if let Some(build) = build {
        let path = game_path.join("bin").join(build);
        if path.join("res").is_dir() {
            return Some(path);
        }
    }
    let bin = game_path.join("bin");
    let entries = std::fs::read_dir(bin).ok()?;
    let mut candidates: Vec<PathBuf> = entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name();
            let name = name.to_str()?;
            if !name.chars().all(|character| character.is_ascii_digit()) {
                return None;
            }
            let path = entry.path();
            path.join("res").is_dir().then_some(path)
        })
        .collect();
    candidates.sort();
    candidates.pop()
}

fn locate_res(game_path: &Path, build: Option<&str>) -> Option<PathBuf> {
    locate_build(game_path, build).map(|build| build.join("res"))
}

pub(crate) fn find_localization_file(res: &Path) -> Option<PathBuf> {
    let texts = res.join("texts");
    for locale in ["zh_cn", "zh", "en", "en_us"] {
        let path = texts.join(locale).join("LC_MESSAGES").join("global.mo");
        if path.is_file() {
            return Some(path);
        }
    }
    None
}

fn parse_localization(
    path: &Path,
) -> Result<(Option<String>, usize, Vec<GameShipName>), GameDataError> {
    let bytes = std::fs::read(path)?;
    let entries = parse_mo(&bytes)?;
    let mut ships: Vec<GameShipName> = entries
        .iter()
        .filter(|(key, _)| is_ship_name_key(key))
        .map(|(key, name)| GameShipName {
            key: key.clone(),
            name: name.clone(),
        })
        .collect();
    ships.sort_by(|left, right| left.key.cmp(&right.key));
    ships.dedup_by(|left, right| left.key == right.key);
    Ok((Some(path.display().to_string()), entries.len(), ships))
}

fn is_ship_name_key(key: &str) -> bool {
    let Some(rest) = key.strip_prefix("IDS_") else {
        return false;
    };
    rest.starts_with('P')
        && rest
            .chars()
            .all(|character| character.is_ascii_alphanumeric())
        && rest.ends_with(|character: char| character.is_ascii_digit())
        && rest.len() >= 6
}

/// Minimal GNU gettext `.mo` reader. The game's localization is UTF-8 while
/// its header may still advertise ASCII, so we decode the strings directly.
pub(crate) fn parse_mo(bytes: &[u8]) -> Result<Vec<(String, String)>, GameDataError> {
    if bytes.len() < 20 {
        return Err(GameDataError::Localization);
    }
    let magic = u32::from_le_bytes(
        bytes[0..4]
            .try_into()
            .map_err(|_| GameDataError::Localization)?,
    );
    let (little_endian, magic) = match magic {
        0x9504_12de => (true, magic),
        0xde12_0495 => (false, magic),
        _ => return Err(GameDataError::Localization),
    };
    let _ = magic;
    let count = read_u32(bytes, 8, little_endian).ok_or(GameDataError::Localization)? as usize;
    let originals = read_u32(bytes, 12, little_endian).ok_or(GameDataError::Localization)? as usize;
    let translations =
        read_u32(bytes, 16, little_endian).ok_or(GameDataError::Localization)? as usize;

    let mut entries = Vec::with_capacity(count);
    for index in 0..count {
        let original_table = originals + index * 8;
        let translation_table = translations + index * 8;
        let original_length = read_u32(bytes, original_table, little_endian)
            .ok_or(GameDataError::Localization)? as usize;
        let original_offset = read_u32(bytes, original_table + 4, little_endian)
            .ok_or(GameDataError::Localization)? as usize;
        let translation_length = read_u32(bytes, translation_table, little_endian)
            .ok_or(GameDataError::Localization)? as usize;
        let translation_offset = read_u32(bytes, translation_table + 4, little_endian)
            .ok_or(GameDataError::Localization)? as usize;

        let Some(key) = bytes.get(original_offset..original_offset + original_length) else {
            continue;
        };
        let Some(value) = bytes.get(translation_offset..translation_offset + translation_length)
        else {
            continue;
        };
        let key = String::from_utf8_lossy(key).to_string();
        let value = String::from_utf8_lossy(value).to_string();
        if !key.is_empty() && !value.is_empty() {
            entries.push((key, value));
        }
    }
    Ok(entries)
}

fn read_u32(bytes: &[u8], offset: usize, little_endian: bool) -> Option<u32> {
    let data: [u8; 4] = bytes.get(offset..offset + 4)?.try_into().ok()?;
    Some(if little_endian {
        u32::from_le_bytes(data)
    } else {
        u32::from_be_bytes(data)
    })
}

fn attribute(text: &str, element: &str, key: &str, attribute: &str) -> Option<String> {
    let element_open = format!("<{element}");
    let mut rest = text;
    while let Some(start) = rest.find(&element_open) {
        let after_name = start + element_open.len();
        let Some(next) = rest[after_name..].chars().next() else {
            break;
        };
        if next != '>' && !next.is_whitespace() {
            rest = &rest[after_name..];
            continue;
        }
        let end = rest[start..].find('>')? + start;
        let tag = &rest[start..=end];
        if attr_value(tag, "name").as_deref() == Some(key) {
            return attr_value(tag, attribute);
        }
        rest = &rest[end + 1..];
    }
    None
}

fn attr_value(tag: &str, attribute: &str) -> Option<String> {
    let marker = format!("{attribute}=\"");
    let start = tag.find(&marker)? + marker.len();
    let end = tag[start..].find('"')? + start;
    Some(tag[start..end].to_string())
}

fn element_text(text: &str, element: &str) -> Option<String> {
    let open = format!("<{element}");
    let mut search_from = 0usize;
    let start = loop {
        let relative = text[search_from..].find(&open)?;
        let candidate = search_from + relative;
        let after_name = candidate + open.len();
        let next = text[after_name..].chars().next()?;
        if next == '>' || next.is_whitespace() {
            break candidate;
        }
        search_from = after_name;
    };
    let open_end = text[start..].find('>')? + start;
    let content_start = open_end + 1;
    let close = format!("</{element}>");
    let end = text[content_start..].find(&close)? + content_start;
    Some(text[content_start..end].trim().to_string())
}

fn field_indices() -> Vec<FieldIndex> {
    let public = [
        ("account_id", 0),
        ("name", 1),
        ("clan_tag", 3),
        ("team_id", 6),
        ("ship_id", 7),
        ("max_health", 15),
        ("remained_hp", 20),
        ("is_alive", 21),
        ("life_time_sec", 22),
        ("distance", 23),
        ("capture_points", 24),
        ("dropped_capture_points", 25),
        ("kills", 32),
        ("raw_exp", 415),
        ("exp", 416),
        ("scouting_damage", 424),
        ("damage", 438),
    ];
    let common = [("winner_team_id", 3), ("duration_sec", 8)];
    let economy = [
        ("credits", 0),
        ("credits_penalty", 1),
        ("exp_penalty", 2),
        ("exp", 3),
        ("credits_compensation", 4),
    ];

    public
        .into_iter()
        .map(|(name, index)| FieldIndex {
            name: name.to_string(),
            index,
            source: "playersPublicInfo · 内置 wows-constants".to_string(),
        })
        .chain(common.into_iter().map(|(name, index)| FieldIndex {
            name: name.to_string(),
            index,
            source: "commonList · 内置 wows-constants".to_string(),
        }))
        .chain(economy.into_iter().map(|(name, index)| FieldIndex {
            name: name.to_string(),
            index,
            source: "privateDataList[7] · 内置 wows-constants".to_string(),
        }))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_game_ship_name_keys() {
        assert!(is_ship_name_key("IDS_PJSB918"));
        assert!(is_ship_name_key("IDS_PASA002"));
        assert!(!is_ship_name_key("IDS_PJSB918_DESCR"));
        assert!(!is_ship_name_key("IDS_ACHIEVEMENT_SHIPSMASTER_1"));
    }

    #[test]
    fn reads_the_complete_field_index_table() {
        let fields = field_indices();
        assert!(
            fields
                .iter()
                .any(|field| field.name == "damage" && field.index == 438)
        );
        assert!(
            fields
                .iter()
                .any(|field| field.name == "credits" && field.index == 0)
        );
        assert!(
            fields
                .iter()
                .any(|field| field.name == "duration_sec" && field.index == 8)
        );
    }

    #[test]
    fn parses_a_minimal_game_info_xml() {
        let text = r#"<game_info><version name="client" installed="15.10.0.0.13533442"/><content_localization realm="cn360">zh_cn</content_localization></game_info>"#;
        assert_eq!(
            attribute(text, "version", "client", "installed").as_deref(),
            Some("15.10.0.0.13533442")
        );
        assert_eq!(
            element_text(text, "content_localization").as_deref(),
            Some("zh_cn")
        );
    }
}
