//! Safe asset bundle manifest and archive path traversal sanitization.

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

/// Maximum allowed number of entries inside an asset bundle manifest.
pub const MAX_BUNDLE_ENTRIES: usize = 4096;

/// Sanitize a relative archive entry path, rejecting `..`, root prefixes, drive letters, and NULs.
pub fn sanitize_bundle_path(raw: &str) -> Result<PathBuf, String> {
    if raw.is_empty() || raw.contains('\0') {
        return Err("bundle path must be non-empty and free of NUL bytes".to_string());
    }
    let normalized = raw.replace('\\', "/");
    if normalized.starts_with('/') || (normalized.len() >= 2 && normalized.as_bytes()[1] == b':') {
        return Err("absolute bundle paths are forbidden".to_string());
    }
    let mut out = PathBuf::new();
    for comp in Path::new(&normalized).components() {
        match comp {
            Component::Normal(part) => out.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(format!("unsafe path traversal in '{raw}'"));
            }
        }
    }
    if out.as_os_str().is_empty() {
        return Err("bundle path resolves to empty".to_string());
    }
    Ok(out)
}

/// Entry describing one packaged asset file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundleFile {
    pub relative_path: PathBuf,
    pub size_bytes: u64,
    pub checksum_hex: Option<String>,
}

/// Verified manifest for an asset or project bundle.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BundleManifest {
    pub name: String,
    pub version: String,
    files: BTreeMap<PathBuf, BundleFile>,
}

impl BundleManifest {
    pub fn new(name: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            version: version.into(),
            files: BTreeMap::new(),
        }
    }

    /// Add a file entry after validating its relative path and bundle count cap.
    pub fn add_file(
        &mut self,
        raw_path: &str,
        size_bytes: u64,
        checksum_hex: Option<String>,
    ) -> Result<(), String> {
        if self.files.len() >= MAX_BUNDLE_ENTRIES {
            return Err("bundle exceeds maximum entry limit".to_string());
        }
        let clean = sanitize_bundle_path(raw_path)?;
        self.files.insert(
            clean.clone(),
            BundleFile {
                relative_path: clean,
                size_bytes,
                checksum_hex,
            },
        );
        Ok(())
    }

    /// Total uncompressed size across all entries.
    pub fn total_bytes(&self) -> u64 {
        self.files
            .values()
            .fold(0u64, |acc, f| acc.saturating_add(f.size_bytes))
    }

    /// Number of packaged files.
    pub fn len(&self) -> usize {
        self.files.len()
    }

    /// Whether the manifest has no files.
    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    /// Iterate over all packaged file entries.
    pub fn files(&self) -> impl Iterator<Item = &BundleFile> {
        self.files.values()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_path_traversal_and_accepts_safe_entries() {
        assert!(sanitize_bundle_path("../secret.txt").is_err());
        assert!(sanitize_bundle_path("/etc/passwd").is_err());
        assert!(sanitize_bundle_path("C:\\Windows\\system32").is_err());
        assert!(sanitize_bundle_path("a\0b").is_err());

        let mut manifest = BundleManifest::new("Demo", "6.1.1-rust");
        manifest
            .add_file("fonts/Inter-Bold.ttf", 1024, None)
            .unwrap();
        manifest.add_file("luts/warm.cube", 2048, None).unwrap();
        assert_eq!(manifest.len(), 2);
        assert_eq!(manifest.total_bytes(), 3072);
    }
}
