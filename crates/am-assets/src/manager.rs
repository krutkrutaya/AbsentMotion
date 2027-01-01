//! Unified asset manager for LUTs, textures, brush packs, fonts, and effects.

use crate::fonts::FontRegistry;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Category of non-font bundled/user asset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BundleKind {
    Lut,
    Texture,
    BrushPack,
    Preset,
}

/// Record describing one indexed asset file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetRecord {
    pub id: String,
    pub kind: BundleKind,
    pub path: PathBuf,
}

/// Central asset index combining fonts and categorized asset bundles.
#[derive(Debug, Default)]
pub struct AssetManager {
    pub fonts: FontRegistry,
    assets: BTreeMap<(BundleKind, String), AssetRecord>,
}

impl AssetManager {
    /// Create an empty asset manager.
    pub fn new() -> Self {
        Self::default()
    }

    /// Scan a directory for files belonging to `kind` and index them by file stem.
    pub fn scan_category(&mut self, dir: &Path, kind: BundleKind) -> usize {
        let Ok(read_dir) = std::fs::read_dir(dir) else {
            return 0;
        };
        let mut count = 0;
        for entry in read_dir.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Some(id) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            let id = id.to_string();
            self.assets
                .insert((kind, id.clone()), AssetRecord { id, kind, path });
            count += 1;
        }
        count
    }

    /// Look up an indexed asset by kind and id.
    pub fn get(&self, kind: BundleKind, id: &str) -> Option<&AssetRecord> {
        self.assets.get(&(kind, id.to_string()))
    }

    /// List all indexed assets of a specific kind.
    pub fn list(&self, kind: BundleKind) -> Vec<&AssetRecord> {
        self.assets
            .values()
            .filter(|rec| rec.kind == kind)
            .collect()
    }

    /// Total number of non-font indexed assets.
    pub fn len(&self) -> usize {
        self.assets.len()
    }

    /// Whether no non-font assets are indexed.
    pub fn is_empty(&self) -> bool {
        self.assets.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manager_indexes_categories() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("warm_film.cube"), b"LUT").unwrap();
        std::fs::write(dir.path().join("grain.png"), b"PNG").unwrap();

        let mut mgr = AssetManager::new();
        assert_eq!(mgr.scan_category(dir.path(), BundleKind::Lut), 2);
        assert!(mgr.get(BundleKind::Lut, "warm_film").is_some());
        assert_eq!(mgr.list(BundleKind::Lut).len(), 2);
    }
}
