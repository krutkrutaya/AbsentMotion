//! Project compatibility inspection and migration report helpers.
//!
//! Ported conceptually from `shared/kotlin/app/absentmotion/compat/`.

use am_core::{EffectCatalog, Scene};

/// Compatibility report for a loaded [`Scene`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompatReport {
    pub layer_count: usize,
    pub total_effects: usize,
    pub unknown_effects: Vec<String>,
    pub has_legacy_attributes: bool,
}

impl CompatReport {
    /// Returns `true` if every effect on every layer is known to the catalog.
    pub fn is_fully_supported(&self) -> bool {
        self.unknown_effects.is_empty()
    }
}

/// Inspect `scene` against `catalog` and report unsupported effects or legacy attributes.
pub fn inspect_scene_compat(scene: &Scene, catalog: &EffectCatalog) -> CompatReport {
    let layers = scene.layer_nodes();
    let mut total_effects = 0usize;
    let mut unknown_effects = Vec::new();
    let mut has_legacy_attributes = false;

    for layer in &layers {
        if layer.get("amplatform").is_some() || layer.get("legacy").is_some() {
            has_legacy_attributes = true;
        }
        for child in &layer.children {
            if child.name == "effect" {
                total_effects += 1;
                if let Some(id) = child.get("id") {
                    if catalog.find(id).is_none() && !unknown_effects.iter().any(|e| e == id) {
                        unknown_effects.push(id.to_string());
                    }
                }
            }
        }
    }

    CompatReport {
        layer_count: layers.len(),
        total_effects,
        unknown_effects,
        has_legacy_attributes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compat_report_flags_unknown_effects() {
        let xml = r##"<scene title="C" width="100" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
          <shape id="1" label="S" startTime="0" endTime="1000">
            <effect id="missing.fx" locallyApplied="true"/>
          </shape>
        </scene>"##;
        let scene = Scene::parse(xml).unwrap();
        let report = inspect_scene_compat(&scene, &EffectCatalog::default());
        assert_eq!(report.layer_count, 1);
        assert_eq!(report.total_effects, 1);
        assert!(!report.is_fully_supported());
        assert_eq!(report.unknown_effects, vec!["missing.fx"]);
    }
}
