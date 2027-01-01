//! Release update checking and version comparison for GitHub Releases.

use serde::{Deserialize, Serialize};

/// Parsed semantic version with optional prerelease tag (e.g. `6.1.1-rust`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemVer {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub prerelease: Option<String>,
}

impl SemVer {
    /// Parse a version string with an optional leading `v`.
    pub fn parse(input: &str) -> Option<Self> {
        let trimmed = input.trim().trim_start_matches('v');
        let (core, pre) = match trimmed.split_once('-') {
            Some((c, p)) => (c, Some(p.to_string())),
            None => (trimmed, None),
        };
        let mut parts = core.split('.');
        let major = parts.next()?.parse().ok()?;
        let minor = parts.next()?.parse().ok()?;
        let patch = parts.next()?.parse().ok()?;
        if parts.next().is_some() {
            return None;
        }
        Some(Self {
            major,
            minor,
            patch,
            prerelease: pre,
        })
    }

    /// Return `true` if `self` is newer than `other` by major/minor/patch.
    pub fn is_newer_than(&self, other: &Self) -> bool {
        (self.major, self.minor, self.patch) > (other.major, other.minor, other.patch)
    }
}

/// Minimal release asset descriptor returned by the GitHub Releases API.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleaseAsset {
    pub name: String,
    pub download_url: String,
    pub sha256: Option<String>,
}

/// Minimal release descriptor used by the updater.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub notes: String,
    pub assets: Vec<ReleaseAsset>,
}

impl ReleaseInfo {
    /// Pick the first asset matching all given lowercase substrings.
    pub fn find_asset(&self, required_tokens: &[&str]) -> Option<&ReleaseAsset> {
        self.assets.iter().find(|asset| {
            let lower = asset.name.to_ascii_lowercase();
            required_tokens
                .iter()
                .all(|tok| lower.contains(&tok.to_ascii_lowercase()))
        })
    }
}

/// Check whether `latest` offers a newer version than `current`.
pub fn check_for_update(current: &str, latest: &ReleaseInfo) -> Option<ReleaseInfo> {
    let cur = SemVer::parse(current)?;
    let lat = SemVer::parse(&latest.tag_name)?;
    if lat.is_newer_than(&cur) {
        Some(latest.clone())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_parse_and_compare() {
        let a = SemVer::parse("v6.1.1-rust").unwrap();
        let b = SemVer::parse("6.2.0-rust").unwrap();
        assert!(b.is_newer_than(&a));
        assert!(!a.is_newer_than(&b));
        assert!(SemVer::parse("invalid").is_none());
    }

    #[test]
    fn update_check_and_asset_lookup() {
        let release = ReleaseInfo {
            tag_name: "v6.2.0-rust".into(),
            notes: "Bug fixes".into(),
            assets: vec![ReleaseAsset {
                name: "AbsentMotion-6.2.0-rust-foss.msi".into(),
                download_url: "https://example.com/app.msi".into(),
                sha256: None,
            }],
        };
        assert!(check_for_update("6.1.1-rust", &release).is_some());
        assert!(check_for_update("6.2.0-rust", &release).is_none());
        assert!(release.find_asset(&["foss", ".msi"]).is_some());
    }
}
