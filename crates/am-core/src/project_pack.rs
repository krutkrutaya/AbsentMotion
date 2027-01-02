//! Project package manifest (`.amproj`), asset deduplication, and path safety checks.

use crate::uuid_lite::fnv1a_64;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PackedAssetKind {
    Image,
    Video,
    Audio,
    Font,
    Lut,
    Other,
}

impl PackedAssetKind {
    pub fn from_extension(ext: &str) -> Self {
        match ext.trim().to_ascii_lowercase().as_str() {
            "png" | "jpg" | "jpeg" | "webp" | "svg" => Self::Image,
            "mp4" | "mov" | "mkv" | "webm" => Self::Video,
            "wav" | "mp3" | "m4a" | "ogg" | "flac" => Self::Audio,
            "ttf" | "otf" | "woff" | "woff2" => Self::Font,
            "cube" | "3dl" => Self::Lut,
            _ => Self::Other,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackedAsset {
    pub archive_path: String,
    pub original_name: String,
    pub kind: PackedAssetKind,
    pub byte_size: u64,
    pub hash_fnv64: u64,
}

#[derive(Debug, Clone, Default)]
pub struct ProjectManifest {
    pub project_id: String,
    pub title: String,
    pub version: String,
    pub assets: Vec<PackedAsset>,
    hash_index: BTreeMap<u64, String>,
}

impl ProjectManifest {
    pub fn new(project_id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            project_id: project_id.into(),
            title: title.into(),
            version: crate::RUST_REWRITE_VERSION.to_string(),
            assets: Vec::new(),
            hash_index: BTreeMap::new(),
        }
    }

    /// Adds an asset with content-based deduplication. Returns the archive path assigned.
    pub fn add_asset_bytes(&mut self, original_name: &str, bytes: &[u8]) -> Result<String, String> {
        let safe_name = sanitize_archive_name(original_name)
            .ok_or_else(|| format!("unsafe asset path: {original_name}"))?;
        let hash = fnv1a_64(bytes);
        if let Some(existing) = self.hash_index.get(&hash) {
            return Ok(existing.clone());
        }
        let ext = safe_name.rsplit_once('.').map(|(_, e)| e).unwrap_or("");
        let kind = PackedAssetKind::from_extension(ext);
        let archive_path = format!("media/{hash:016x}_{safe_name}");
        self.hash_index.insert(hash, archive_path.clone());
        self.assets.push(PackedAsset {
            archive_path: archive_path.clone(),
            original_name: safe_name,
            kind,
            byte_size: bytes.len() as u64,
            hash_fnv64: hash,
        });
        Ok(archive_path)
    }

    pub fn total_bytes(&self) -> u64 {
        self.assets.iter().map(|a| a.byte_size).sum()
    }

    /// Returns referenced paths that are not present in this manifest.
    pub fn find_missing<'a>(&self, referenced: &'a [String]) -> Vec<&'a str> {
        let have: BTreeSet<&str> = self
            .assets
            .iter()
            .map(|a| a.archive_path.as_str())
            .collect();
        referenced
            .iter()
            .map(String::as_str)
            .filter(|r| !have.contains(r))
            .collect()
    }
}

/// Strips directory segments and rejects traversal or empty filenames.
pub fn sanitize_archive_name(raw: &str) -> Option<String> {
    let trimmed = raw.trim().replace('\\', "/");
    if trimmed.is_empty() || trimmed.contains("..") || trimmed.starts_with('/') {
        return None;
    }
    let base = trimmed.rsplit('/').next().unwrap_or(&trimmed);
    if base.is_empty() || base == "." {
        return None;
    }
    let clean: String = base
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                c
            } else {
                '_'
            }
        })
        .collect();
    if clean.is_empty() {
        None
    } else {
        Some(clean)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deduplicates_identical_asset_bytes() {
        let mut m = ProjectManifest::new("proj1", "Demo");
        let p1 = m.add_asset_bytes("hero.png", b"PNGDATA").unwrap();
        let p2 = m.add_asset_bytes("copy.png", b"PNGDATA").unwrap();
        assert_eq!(p1, p2);
        assert_eq!(m.assets.len(), 1);
    }

    #[test]
    fn blocks_path_traversal() {
        let mut m = ProjectManifest::new("proj1", "Demo");
        assert!(m.add_asset_bytes("../secret.png", b"x").is_err());
        assert!(m.add_asset_bytes("/etc/passwd", b"x").is_err());
    }
}
