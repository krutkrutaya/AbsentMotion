//! Layer and effect preset library (JSON serialization, search, and validation).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Kind of reusable editor preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PresetKind {
    Effect,
    Color,
    TextStyle,
    LayerTemplate,
    Motion,
}

/// Reusable preset entry stored in the user library.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresetItem {
    pub id: String,
    pub name: String,
    pub kind: PresetKind,
    pub tags: Vec<String>,
    pub payload_xml: String,
}

impl PresetItem {
    /// Validate that required fields are non-empty and payload is bounded.
    pub fn validate(&self) -> Result<(), String> {
        if self.id.trim().is_empty() {
            return Err("preset id must not be empty".to_string());
        }
        if self.name.trim().is_empty() {
            return Err("preset name must not be empty".to_string());
        }
        if self.payload_xml.len() > 2 * 1024 * 1024 {
            return Err("preset payload exceeds 2 MiB limit".to_string());
        }
        Ok(())
    }
}

/// In-memory preset store with JSON import/export and category/query search.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PresetLibrary {
    items: BTreeMap<String, PresetItem>,
}

impl PresetLibrary {
    /// Create an empty preset library.
    pub fn new() -> Self {
        Self::default()
    }

    /// Insert or replace a validated preset.
    pub fn save(&mut self, item: PresetItem) -> Result<(), String> {
        item.validate()?;
        self.items.insert(item.id.clone(), item);
        Ok(())
    }

    /// Remove a preset by id.
    pub fn remove(&mut self, id: &str) -> Option<PresetItem> {
        self.items.remove(id)
    }

    /// Look up a preset by id.
    pub fn get(&self, id: &str) -> Option<&PresetItem> {
        self.items.get(id)
    }

    /// Number of stored presets.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether no presets are stored.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Search presets by optional kind filter and case-insensitive substring query.
    pub fn search(&self, kind: Option<PresetKind>, query: &str) -> Vec<&PresetItem> {
        let q = query.trim().to_ascii_lowercase();
        self.items
            .values()
            .filter(|item| kind.is_none_or(|k| item.kind == k))
            .filter(|item| {
                q.is_empty()
                    || item.name.to_ascii_lowercase().contains(&q)
                    || item.id.to_ascii_lowercase().contains(&q)
                    || item
                        .tags
                        .iter()
                        .any(|t| t.to_ascii_lowercase().contains(&q))
            })
            .collect()
    }

    /// Serialize the library to JSON.
    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self).map_err(|e| format!("preset serialize: {e}"))
    }

    /// Deserialize a library from JSON.
    pub fn from_json(json: &str) -> Result<Self, String> {
        let lib: Self =
            serde_json::from_str(json).map_err(|e| format!("preset deserialize: {e}"))?;
        for item in lib.items.values() {
            item.validate()?;
        }
        Ok(lib)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preset_library_roundtrips_json_and_searches() {
        let mut lib = PresetLibrary::new();
        lib.save(PresetItem {
            id: "glow-soft".into(),
            name: "Soft Glow".into(),
            kind: PresetKind::Effect,
            tags: vec!["neon".into(), "glow".into()],
            payload_xml: r#"<effect id="glow"/>"#.into(),
        })
        .unwrap();
        let json = lib.to_json().unwrap();
        let loaded = PresetLibrary::from_json(&json).unwrap();
        assert_eq!(loaded.search(Some(PresetKind::Effect), "neon").len(), 1);
        assert!(loaded.search(Some(PresetKind::Color), "neon").is_empty());
    }
}
