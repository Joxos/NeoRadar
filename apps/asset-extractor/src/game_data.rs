//! Locate the active game build and read the client's localization catalogs.
//!
//! Only the extractor app needs this; the desktop app reads the extracted
//! bundle instead.

use std::path::{Path, PathBuf};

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

/// The first locale catalog the client ships, with its locale name.
pub(crate) fn find_localization_file(res: &Path) -> Option<(&'static str, PathBuf)> {
    ["zh_cn", "zh", "en", "en_us"]
        .iter()
        .find_map(|locale| find_localization_file_for(res, locale).map(|path| (*locale, path)))
}

pub(crate) fn find_localization_file_for(res: &Path, locale: &str) -> Option<PathBuf> {
    let path = res
        .join("texts")
        .join(locale)
        .join("LC_MESSAGES")
        .join("global.mo");
    path.is_file().then_some(path)
}

/// Minimal GNU gettext `.mo` reader. The game's localization is UTF-8 while
/// its header may still advertise ASCII, so we decode the strings directly.
pub(crate) fn parse_mo(bytes: &[u8]) -> Option<Vec<(String, String)>> {
    if bytes.len() < 20 {
        return None;
    }
    let magic = u32::from_le_bytes(bytes[0..4].try_into().ok()?);
    let little_endian = match magic {
        0x9504_12de => true,
        0xde12_0495 => false,
        _ => return None,
    };
    let count = read_u32(bytes, 8, little_endian)? as usize;
    let originals = read_u32(bytes, 12, little_endian)? as usize;
    let translations = read_u32(bytes, 16, little_endian)? as usize;

    let mut entries = Vec::with_capacity(count);
    for index in 0..count {
        let original_table = originals + index * 8;
        let translation_table = translations + index * 8;
        let (
            Some(original_length),
            Some(original_offset),
            Some(translation_length),
            Some(translation_offset),
        ) = (
            read_u32(bytes, original_table, little_endian),
            read_u32(bytes, original_table + 4, little_endian),
            read_u32(bytes, translation_table, little_endian),
            read_u32(bytes, translation_table + 4, little_endian),
        )
        else {
            continue;
        };
        let original_length = original_length as usize;
        let original_offset = original_offset as usize;
        let translation_length = translation_length as usize;
        let translation_offset = translation_offset as usize;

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
    Some(entries)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_client_build_from_game_info() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::write(
            directory.path().join("game_info.xml"),
            r#"<game_info><version name="client" installed="15.10.0.0.13533442"/></game_info>"#,
        )
        .unwrap();
        assert_eq!(client_build(directory.path()).as_deref(), Some("13533442"));
    }

    #[test]
    fn rejects_malformed_localization() {
        assert!(parse_mo(&[]).is_none());
        assert!(parse_mo(b"not a mo file").is_none());
    }
}
