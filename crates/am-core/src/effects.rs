use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EffectParam {
    pub id: String,
    pub label: String,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub default: serde_json::Value,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub step: Option<f64>,
    pub options: Option<Vec<String>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EffectDef {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub native: bool,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub params: Vec<EffectParam>,
}

#[derive(Clone, Debug, Default)]
pub struct EffectCatalog {
    pub effects: Vec<EffectDef>,
}

impl EffectCatalog {
    pub fn load_dir(dir: &Path) -> Result<Self, String> {
        let entries = std::fs::read_dir(dir)
            .map_err(|e| format!("cannot read effects directory {}: {e}", dir.display()))?;
        let mut effects = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|e| format!("cannot read effect entry: {e}"))?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let text = std::fs::read_to_string(&path)
                .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
            let value: serde_json::Value = match serde_json::from_str(&text) {
                Ok(value) => value,
                Err(e) => return Err(format!("cannot parse {}: {e}", path.display())),
            };
            if value.get("id").and_then(|v| v.as_str()).is_none()
                || value.get("name").and_then(|v| v.as_str()).is_none()
            {
                continue;
            }
            match serde_json::from_value::<EffectDef>(value) {
                Ok(effect) => effects.push(effect),
                Err(e) => return Err(format!("cannot parse {}: {e}", path.display())),
            }
        }
        effects.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(Self { effects })
    }

    pub fn find(&self, id: &str) -> Option<&EffectDef> {
        self.effects.iter().find(|e| e.id == id)
    }

    pub fn search(&self, query: &str) -> Vec<&EffectDef> {
        let needle = query.trim().to_lowercase();
        if needle.is_empty() {
            return self.effects.iter().collect();
        }
        self.effects
            .iter()
            .filter(|e| {
                e.id.to_lowercase().contains(&needle)
                    || e.name.to_lowercase().contains(&needle)
                    || e.category.to_lowercase().contains(&needle)
                    || e.description.to_lowercase().contains(&needle)
            })
            .collect()
    }

    pub fn by_category(&self, category: &str) -> Vec<&EffectDef> {
        self.effects
            .iter()
            .filter(|e| e.category == category)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_the_shared_effect_catalog() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects");
        let catalog = EffectCatalog::load_dir(&dir).unwrap();
        assert!(
            catalog.effects.len() >= 250,
            "found {} effects",
            catalog.effects.len()
        );
        let blur = catalog.find("blur").expect("blur effect");
        assert_eq!(blur.name, "Blur");
        assert_eq!(blur.category, "blur");
        assert!(!blur.params.is_empty());
        assert!(!catalog.search("chroma").is_empty());
        assert!(catalog.by_category("blur").iter().any(|e| e.id == "blur"));
    }
}
