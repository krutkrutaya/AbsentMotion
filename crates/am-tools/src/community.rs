//! Community preset catalog model and search helpers.

use serde::{Deserialize, Serialize};

/// Descriptor for a shareable community preset hosted on GitHub.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommunityPreset {
    pub id: String,
    pub title: String,
    pub author: String,
    pub version: String,
    pub tags: Vec<String>,
    pub download_url: String,
    pub sha256: Option<String>,
}

/// In-memory catalog of community presets.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresetIndex {
    pub presets: Vec<CommunityPreset>,
}

impl PresetIndex {
    /// Insert or replace a preset matched by `id`.
    pub fn upsert(&mut self, preset: CommunityPreset) {
        if let Some(existing) = self.presets.iter_mut().find(|p| p.id == preset.id) {
            *existing = preset;
        } else {
            self.presets.push(preset);
        }
    }

    /// Case-insensitive search across id, title, author, and tags.
    pub fn search(&self, query: &str) -> Vec<&CommunityPreset> {
        let q = query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return self.presets.iter().collect();
        }
        self.presets
            .iter()
            .filter(|p| {
                p.id.to_ascii_lowercase().contains(&q)
                    || p.title.to_ascii_lowercase().contains(&q)
                    || p.author.to_ascii_lowercase().contains(&q)
                    || p.tags.iter().any(|t| t.to_ascii_lowercase().contains(&q))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preset_upsert_and_search() {
        let mut idx = PresetIndex::default();
        idx.upsert(CommunityPreset {
            id: "glow-1".into(),
            title: "Soft Glow".into(),
            author: "alex".into(),
            version: "1.0.0".into(),
            tags: vec!["glow".into(), "blur".into()],
            download_url: "https://example.com/glow.zip".into(),
            sha256: None,
        });
        assert_eq!(idx.search("SOFT").len(), 1);
        assert_eq!(idx.search("blur").len(), 1);
        assert!(idx.search("missing").is_empty());
    }
}
