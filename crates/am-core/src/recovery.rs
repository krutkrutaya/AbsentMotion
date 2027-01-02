//! Atomic autosave checkpoints and corruption-safe project recovery.

use crate::scene::Scene;
use std::path::{Path, PathBuf};

/// Metadata for one autosave snapshot on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckpointInfo {
    pub path: PathBuf,
    pub size_bytes: u64,
    pub valid_xml: bool,
}

/// Manages rotating autosave snapshots for a single project directory.
#[derive(Debug, Clone)]
pub struct RecoveryManager {
    dir: PathBuf,
    max_snapshots: usize,
}

impl RecoveryManager {
    /// Create a recovery manager rooted at `dir`, keeping at most `max_snapshots`.
    pub fn new(dir: impl Into<PathBuf>, max_snapshots: usize) -> Self {
        Self {
            dir: dir.into(),
            max_snapshots: max_snapshots.clamp(1, 50),
        }
    }

    /// Write an atomic checkpoint (`write tmp -> rename`) and prune old snapshots.
    pub fn save_checkpoint(&self, scene: &Scene, stamp: u64) -> Result<PathBuf, String> {
        std::fs::create_dir_all(&self.dir)
            .map_err(|e| format!("cannot create recovery dir: {e}"))?;
        let final_path = self.dir.join(format!("autosave-{stamp:020}.xml"));
        let tmp_path = self.dir.join(format!("autosave-{stamp:020}.xml.tmp"));
        let xml = scene.to_xml();
        std::fs::write(&tmp_path, xml.as_bytes())
            .map_err(|e| format!("cannot write recovery tmp: {e}"))?;
        if let Err(e) = std::fs::rename(&tmp_path, &final_path) {
            let _ = std::fs::remove_file(&tmp_path);
            return Err(format!("cannot commit recovery snapshot: {e}"));
        }
        self.prune();
        Ok(final_path)
    }

    /// List snapshots newest-first, flagging whether each parses as valid scene XML.
    pub fn list_checkpoints(&self) -> Vec<CheckpointInfo> {
        let Ok(read_dir) = std::fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        let mut items = Vec::new();
        for entry in read_dir.flatten() {
            let path = entry.path();
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if !name.starts_with("autosave-") || !name.ends_with(".xml") {
                continue;
            }
            let size_bytes = entry.metadata().map(|m| m.len()).unwrap_or(0);
            let valid_xml = std::fs::read_to_string(&path)
                .ok()
                .is_some_and(|text| Scene::parse(&text).is_ok());
            items.push(CheckpointInfo {
                path,
                size_bytes,
                valid_xml,
            });
        }
        items.sort_by(|a, b| b.path.cmp(&a.path));
        items
    }

    /// Load the newest valid checkpoint, skipping corrupted files automatically.
    pub fn recover_latest(&self) -> Result<Option<Scene>, String> {
        for info in self.list_checkpoints() {
            if !info.valid_xml {
                continue;
            }
            let text = std::fs::read_to_string(&info.path)
                .map_err(|e| format!("cannot read checkpoint: {e}"))?;
            if let Ok(scene) = Scene::parse(&text) {
                return Ok(Some(scene));
            }
        }
        Ok(None)
    }

    fn prune(&self) {
        let all = self.list_checkpoints();
        for old in all.into_iter().skip(self.max_snapshots) {
            let _ = std::fs::remove_file(old.path);
        }
    }

    /// Recovery directory path.
    pub fn dir(&self) -> &Path {
        &self.dir
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovery_rotates_and_skips_corrupt_snapshot() {
        let dir = tempfile::tempdir().unwrap();
        let mgr = RecoveryManager::new(dir.path(), 2);

        let s1 = Scene::new("One", 320, 180, 30, 1000, 0xFF00_0000);
        let s2 = Scene::new("Two", 640, 360, 30, 1000, 0xFF00_0000);
        mgr.save_checkpoint(&s1, 1).unwrap();
        mgr.save_checkpoint(&s2, 2).unwrap();
        // Inject a newer corrupted autosave file.
        std::fs::write(
            dir.path().join("autosave-00000000000000000003.xml"),
            b"<broken",
        )
        .unwrap();

        let recovered = mgr.recover_latest().unwrap().unwrap();
        assert_eq!(recovered.title(), "Two");
    }
}
