//! The bundle format for pre-extracted game assets, and the only reader of it.
//!
//! `apps/asset-extractor` is the single place that touches the client's packed
//! data (`bin/<build>/idx` + `res_packages`). It writes one directory:
//!
//! ```text
//! <bundle>/manifest.json   client build, locale, ships, achievements, texts
//! <bundle>/gui/...         client files mirrored at their virtual paths
//! ```
//!
//! The app never opens the game install: it opens the bundle through
//! [`AssetBundle`] and serves everything (ship names, icons, localized
//! strings) from there. Files keep the client's virtual paths so the runtime
//! resolves them exactly like the unpacker used to.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use thiserror::Error;

pub mod manifest;

pub use manifest::{AchievementRecord, BundleManifest, MANIFEST_FILE, SCHEMA, ShipRecord};

/// Errors from opening a bundle directory.
#[derive(Debug, Error)]
pub enum BundleError {
    #[error("游戏资产目录不可用：{0}")]
    Missing(String),
    #[error("游戏资产清单无法读取：{0}")]
    Read(String),
    #[error("游戏资产清单版本不受支持：{0}")]
    Schema(u32),
}

/// One extracted game-asset directory.
#[derive(Debug)]
pub struct AssetBundle {
    root: PathBuf,
    manifest: BundleManifest,
}

impl AssetBundle {
    /// Opens a bundle, validating its manifest schema.
    pub fn open(root: impl AsRef<Path>) -> Result<Self, BundleError> {
        let root = root.as_ref().to_path_buf();
        let path = root.join(MANIFEST_FILE);
        if !path.is_file() {
            return Err(BundleError::Missing(path.display().to_string()));
        }
        let bytes = std::fs::read(&path).map_err(|error| BundleError::Read(error.to_string()))?;
        let manifest: BundleManifest =
            serde_json::from_slice(&bytes).map_err(|error| BundleError::Read(error.to_string()))?;
        if manifest.schema != SCHEMA {
            return Err(BundleError::Schema(manifest.schema));
        }
        Ok(Self { root, manifest })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn manifest(&self) -> &BundleManifest {
        &self.manifest
    }

    /// Reads a client virtual path (`gui/...`) inside the bundle.
    ///
    /// Paths come from replay data in places (ribbon keys), so anything that is
    /// not a plain relative path below `gui/` is rejected instead of being
    /// resolved by the filesystem.
    pub fn read(&self, virtual_path: &str) -> Option<Vec<u8>> {
        if !is_safe_virtual_path(virtual_path) {
            return None;
        }
        std::fs::read(self.root.join(virtual_path)).ok()
    }

    pub fn contains(&self, virtual_path: &str) -> bool {
        is_safe_virtual_path(virtual_path) && self.root.join(virtual_path).is_file()
    }
}

fn is_safe_virtual_path(path: &str) -> bool {
    !path.is_empty()
        && path.starts_with("gui/")
        && !path.contains('\\')
        && !path.contains("..")
        && !path.starts_with('/')
        && path
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || "_-./".contains(character))
}

/// Converts the bundle manifest into the ship catalog shape the app uses.
pub fn catalog_entries(manifest: &BundleManifest) -> impl Iterator<Item = (i64, &ShipRecord)> {
    manifest
        .ships
        .iter()
        .filter_map(|(id, record)| id.parse::<i64>().ok().map(|id| (id, record)))
}

/// Texts keyed by the client localization key.
pub type GameTexts = BTreeMap<String, String>;

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn write_bundle(dir: &Path, extra_files: &[(&str, &[u8])]) {
        let manifest = BundleManifest {
            schema: SCHEMA,
            generated_by: "test".into(),
            client_build: Some("13533442".into()),
            locale: "zh_cn".into(),
            ships: BTreeMap::new(),
            achievements: BTreeMap::new(),
            texts: BTreeMap::from([("IDS_X".to_string(), "text".to_string())]),
        };
        fs::write(
            dir.join(MANIFEST_FILE),
            serde_json::to_vec_pretty(&manifest).expect("manifest"),
        )
        .expect("write manifest");
        for (path, bytes) in extra_files {
            let path = dir.join(path);
            fs::create_dir_all(path.parent().expect("parent")).expect("dirs");
            fs::write(path, bytes).expect("write file");
        }
    }

    #[test]
    fn round_trips_the_manifest_and_reads_mirrored_files() {
        let directory = tempfile::tempdir().expect("tempdir");
        write_bundle(directory.path(), &[("gui/ship_icons/ABC.png", b"png")]);

        let bundle = AssetBundle::open(directory.path()).expect("open");
        assert_eq!(bundle.manifest().texts["IDS_X"], "text");
        assert_eq!(
            bundle.read("gui/ship_icons/ABC.png").as_deref(),
            Some(&b"png"[..])
        );
        assert!(bundle.contains("gui/ship_icons/ABC.png"));
        assert!(!bundle.contains("gui/ship_icons/OTHER.png"));
    }

    #[test]
    fn rejects_paths_outside_the_mirrored_gui_tree() {
        let directory = tempfile::tempdir().expect("tempdir");
        write_bundle(directory.path(), &[("secret.txt", b"no")]);

        let bundle = AssetBundle::open(directory.path()).expect("open");
        for path in [
            "",
            "secret.txt",
            "/gui/x.png",
            "gui/../secret.txt",
            "gui\\ship_icons\\ABC.png",
            "gui/x.png/../../secret.txt",
        ] {
            assert!(bundle.read(path).is_none(), "must reject {path:?}");
        }
    }

    #[test]
    fn reports_a_missing_or_unknown_bundle() {
        let directory = tempfile::tempdir().expect("tempdir");
        assert!(matches!(
            AssetBundle::open(directory.path()),
            Err(BundleError::Missing(_))
        ));

        std::fs::write(
            directory.path().join(MANIFEST_FILE),
            br#"{"schema":99,"generatedBy":"x","clientBuild":null,"locale":"zh_cn","ships":{},"achievements":{},"texts":{}}"#,
        )
        .expect("write manifest");
        assert!(matches!(
            AssetBundle::open(directory.path()),
            Err(BundleError::Schema(99))
        ));
    }
}
