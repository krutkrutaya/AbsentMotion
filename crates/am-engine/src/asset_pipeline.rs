//! Asset pipeline — font/effect discovery and change detection for hot-reload.
//!
//! Tracks files on disk by modified time and byte size so the engine can detect
//! added, modified, or removed fonts, effects, and media assets without pulling
//! in OS-specific watcher daemons.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Kind of tracked asset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AssetKind {
    Font,
    Effect,
    Media,
    Other,
}

impl AssetKind {
    /// Classify an asset path by file extension.
    pub fn from_path(path: &Path) -> Self {
        match path
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .as_deref()
        {
            Some("ttf" | "otf" | "woff" | "woff2") => Self::Font,
            Some("xml" | "json" | "wgsl" | "glsl") => Self::Effect,
            Some("png" | "jpg" | "jpeg" | "webp" | "mp4" | "mov" | "wav" | "mp3" | "ogg") => {
                Self::Media
            }
            _ => Self::Other,
        }
    }
}

/// Snapshot metadata for a single asset file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetEntry {
    pub path: PathBuf,
    pub kind: AssetKind,
    pub size_bytes: u64,
    pub modified: Option<SystemTime>,
}

/// Delta returned by [`AssetPipeline::poll_changes`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AssetChanges {
    pub added: Vec<AssetEntry>,
    pub modified: Vec<AssetEntry>,
    pub removed: Vec<PathBuf>,
}

impl AssetChanges {
    /// Returns `true` if no files were added, modified, or removed.
    pub fn is_empty(&self) -> bool {
        self.added.is_empty() && self.modified.is_empty() && self.removed.is_empty()
    }

    /// Total number of changed entries.
    pub fn len(&self) -> usize {
        self.added.len() + self.modified.len() + self.removed.len()
    }
}

/// Tracks asset directories and reports incremental changes for hot-reload.
#[derive(Debug, Default)]
pub struct AssetPipeline {
    roots: Vec<(PathBuf, AssetKind)>,
    entries: BTreeMap<PathBuf, AssetEntry>,
}

impl AssetPipeline {
    /// Create an empty asset pipeline.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a directory root to scan for assets of the given kind.
    ///
    /// Pass [`AssetKind::Other`] to classify each file by extension.
    pub fn watch_dir(&mut self, dir: impl Into<PathBuf>, kind: AssetKind) {
        self.roots.push((dir.into(), kind));
    }

    /// Return the currently registered root directories.
    pub fn roots(&self) -> &[(PathBuf, AssetKind)] {
        &self.roots
    }

    /// Return all tracked asset entries.
    pub fn entries(&self) -> impl Iterator<Item = &AssetEntry> {
        self.entries.values()
    }

    /// Return tracked entries matching a specific [`AssetKind`].
    pub fn entries_of_kind(&self, kind: AssetKind) -> Vec<&AssetEntry> {
        self.entries.values().filter(|e| e.kind == kind).collect()
    }

    /// Number of tracked files.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether no files are currently tracked.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Rescan all watched directories and return added, modified, and removed assets.
    pub fn poll_changes(&mut self) -> AssetChanges {
        let mut discovered = BTreeMap::new();
        for (root, default_kind) in &self.roots {
            scan_dir(root, *default_kind, &mut discovered);
        }

        let mut changes = AssetChanges::default();

        for (path, entry) in &discovered {
            match self.entries.get(path) {
                None => changes.added.push(entry.clone()),
                Some(prev) if prev != entry => changes.modified.push(entry.clone()),
                Some(_) => {}
            }
        }

        for path in self.entries.keys() {
            if !discovered.contains_key(path) {
                changes.removed.push(path.clone());
            }
        }

        self.entries = discovered;
        changes
    }

    /// Clear tracked state without removing watched roots.
    pub fn clear_index(&mut self) {
        self.entries.clear();
    }
}

fn scan_dir(dir: &Path, default_kind: AssetKind, out: &mut BTreeMap<PathBuf, AssetEntry>) {
    let Ok(read_dir) = std::fs::read_dir(dir) else {
        return;
    };
    for item in read_dir.flatten() {
        let path = item.path();
        let Ok(meta) = item.metadata() else {
            continue;
        };
        if meta.is_dir() {
            scan_dir(&path, default_kind, out);
        } else if meta.is_file() {
            let kind = if default_kind == AssetKind::Other {
                AssetKind::from_path(&path)
            } else {
                default_kind
            };
            out.insert(
                path.clone(),
                AssetEntry {
                    path,
                    kind,
                    size_bytes: meta.len(),
                    modified: meta.modified().ok(),
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pipeline_detects_add_modify_remove() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("inter.ttf");

        let mut pipeline = AssetPipeline::new();
        pipeline.watch_dir(dir.path(), AssetKind::Other);

        assert!(pipeline.poll_changes().is_empty());

        std::fs::write(&file, b"font-v1").unwrap();
        let added = pipeline.poll_changes();
        assert_eq!(added.added.len(), 1);
        assert_eq!(added.added[0].kind, AssetKind::Font);
        assert!(added.modified.is_empty());
        assert!(added.removed.is_empty());

        assert!(pipeline.poll_changes().is_empty());

        std::fs::write(&file, b"font-v2-longer").unwrap();
        let modified = pipeline.poll_changes();
        assert_eq!(modified.modified.len(), 1);

        std::fs::remove_file(&file).unwrap();
        let removed = pipeline.poll_changes();
        assert_eq!(removed.removed.len(), 1);
        assert!(pipeline.is_empty());
    }

    #[test]
    fn kind_classification() {
        assert_eq!(AssetKind::from_path(Path::new("a.woff2")), AssetKind::Font);
        assert_eq!(AssetKind::from_path(Path::new("fx.xml")), AssetKind::Effect);
        assert_eq!(
            AssetKind::from_path(Path::new("clip.mp4")),
            AssetKind::Media
        );
        assert_eq!(
            AssetKind::from_path(Path::new("notes.txt")),
            AssetKind::Other
        );
    }
}
