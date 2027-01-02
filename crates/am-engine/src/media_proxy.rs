//! Video proxy tier selection and bounded thumbnail cache indexing.
//!
//! Ported conceptually from `shared/kotlin/app/absentmotion/media/VideoProxies.kt`.

use std::collections::BTreeMap;
use std::path::PathBuf;

/// Downscaled resolution tier used for smooth scrubbing and previews.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ProxyTier {
    Original,
    Half,
    Quarter,
    Thumb,
}

impl ProxyTier {
    /// Target maximum height in pixels for this proxy tier.
    pub fn max_height(self) -> Option<u32> {
        match self {
            Self::Original => None,
            Self::Half => Some(720),
            Self::Quarter => Some(480),
            Self::Thumb => Some(180),
        }
    }

    /// Choose the best proxy tier for a given source height and desired preview height.
    pub fn select(source_height: u32, preview_height: u32) -> Self {
        if preview_height <= 180 {
            Self::Thumb
        } else if source_height > 1080 && preview_height <= 480 {
            Self::Quarter
        } else if source_height > 720 && preview_height <= 720 {
            Self::Half
        } else {
            Self::Original
        }
    }
}

/// Metadata entry describing one generated proxy asset on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProxyEntry {
    pub source_uri: String,
    pub tier: ProxyTier,
    pub path: PathBuf,
    pub size_bytes: u64,
}

/// Bounded registry of video proxy files with oldest-entry eviction.
#[derive(Debug)]
pub struct ProxyIndex {
    budget_bytes: u64,
    used_bytes: u64,
    entries: BTreeMap<(String, ProxyTier), ProxyEntry>,
}

impl ProxyIndex {
    /// Create a proxy index with a byte budget (minimum 1 MiB).
    pub fn new(budget_bytes: u64) -> Self {
        Self {
            budget_bytes: budget_bytes.max(1024 * 1024),
            used_bytes: 0,
            entries: BTreeMap::new(),
        }
    }

    /// Register or replace a proxy entry, evicting entries if total size exceeds budget.
    pub fn insert(&mut self, entry: ProxyEntry) {
        let key = (entry.source_uri.clone(), entry.tier);
        if let Some(prev) = self.entries.remove(&key) {
            self.used_bytes = self.used_bytes.saturating_sub(prev.size_bytes);
        }
        while self.used_bytes.saturating_add(entry.size_bytes) > self.budget_bytes {
            let Some(evict_key) = self.entries.keys().next().cloned() else {
                break;
            };
            if let Some(evicted) = self.entries.remove(&evict_key) {
                self.used_bytes = self.used_bytes.saturating_sub(evicted.size_bytes);
            }
        }
        self.used_bytes = self.used_bytes.saturating_add(entry.size_bytes);
        self.entries.insert(key, entry);
    }

    /// Look up a proxy entry for `(source_uri, tier)`.
    pub fn get(&self, source_uri: &str, tier: ProxyTier) -> Option<&ProxyEntry> {
        self.entries.get(&(source_uri.to_string(), tier))
    }

    /// Total bytes accounted for by indexed proxies.
    pub fn used_bytes(&self) -> u64 {
        self.used_bytes
    }

    /// Number of indexed proxy entries.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the index is empty.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proxy_selection_and_budget_eviction() {
        assert_eq!(ProxyTier::select(2160, 120), ProxyTier::Thumb);
        assert_eq!(ProxyTier::select(2160, 360), ProxyTier::Quarter);
        assert_eq!(ProxyTier::select(1080, 720), ProxyTier::Half);
        assert_eq!(ProxyTier::select(720, 720), ProxyTier::Original);

        let mut idx = ProxyIndex::new(1024 * 1024);
        idx.insert(ProxyEntry {
            source_uri: "a.mp4".into(),
            tier: ProxyTier::Half,
            path: PathBuf::from("a.proxy"),
            size_bytes: 600_000,
        });
        idx.insert(ProxyEntry {
            source_uri: "b.mp4".into(),
            tier: ProxyTier::Half,
            path: PathBuf::from("b.proxy"),
            size_bytes: 600_000,
        });
        assert_eq!(idx.len(), 1);
        assert!(idx.get("b.mp4", ProxyTier::Half).is_some());
    }
}
