//! Effect catalog loader with modification-based reload.

use am_core::EffectCatalog;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Holds an [`EffectCatalog`] loaded from disk and reloads it when directory entries change.
#[derive(Debug)]
pub struct EffectCatalogWatcher {
    dir: PathBuf,
    catalog: EffectCatalog,
    fingerprint: Vec<(PathBuf, u64, Option<SystemTime>)>,
}

impl EffectCatalogWatcher {
    /// Load the effect catalog from `dir`.
    pub fn load(dir: impl Into<PathBuf>) -> Result<Self, String> {
        let dir = dir.into();
        let catalog = EffectCatalog::load_dir(&dir)?;
        let fingerprint = compute_fingerprint(&dir);
        Ok(Self {
            dir,
            catalog,
            fingerprint,
        })
    }

    /// Borrow the currently loaded catalog.
    pub fn catalog(&self) -> &EffectCatalog {
        &self.catalog
    }

    /// Root directory being watched.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Rescan `dir` and reload the catalog if any file was added, removed, or modified.
    ///
    /// Returns `Ok(true)` if the catalog was reloaded.
    pub fn reload_if_changed(&mut self) -> Result<bool, String> {
        let next = compute_fingerprint(&self.dir);
        if next == self.fingerprint {
            return Ok(false);
        }
        let catalog = EffectCatalog::load_dir(&self.dir)?;
        self.catalog = catalog;
        self.fingerprint = next;
        Ok(true)
    }
}

fn compute_fingerprint(dir: &Path) -> Vec<(PathBuf, u64, Option<SystemTime>)> {
    let Ok(read_dir) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut items = Vec::new();
    for entry in read_dir.flatten() {
        let path = entry.path();
        if let Ok(meta) = entry.metadata() {
            if meta.is_file() {
                items.push((path, meta.len(), meta.modified().ok()));
            }
        }
    }
    items.sort_by(|a, b| a.0.cmp(&b.0));
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn watcher_reloads_on_change() {
        let dir = tempfile::tempdir().unwrap();
        let mut watcher = EffectCatalogWatcher::load(dir.path()).unwrap();
        assert!(!watcher.reload_if_changed().unwrap());

        std::fs::write(dir.path().join("custom.xml"), b"<effect id=\"x\"/>").unwrap();
        assert!(watcher.reload_if_changed().unwrap());
        assert!(!watcher.reload_if_changed().unwrap());
    }
}
