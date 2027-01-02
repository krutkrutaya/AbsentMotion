//! Collapsible accordion section state for the right-hand editor property inspector.

use std::collections::BTreeMap;

#[derive(Debug, Clone, Default)]
pub struct InspectorSections {
    expanded: BTreeMap<String, bool>,
}

impl InspectorSections {
    pub fn with_defaults() -> Self {
        let mut s = Self::default();
        for (id, open) in [
            ("transform", true),
            ("color_fill", true),
            ("blending", false),
            ("border_shadow", false),
            ("edit_shape", true),
            ("edit_text", true),
            ("effects", true),
        ] {
            s.expanded.insert(id.to_string(), open);
        }
        s
    }

    pub fn is_open(&self, id: &str) -> bool {
        self.expanded.get(id).copied().unwrap_or(true)
    }

    pub fn toggle(&mut self, id: &str) -> bool {
        let next = !self.is_open(id);
        self.expanded.insert(id.to_string(), next);
        next
    }

    pub fn expand_all(&mut self) {
        for v in self.expanded.values_mut() {
            *v = true;
        }
    }

    pub fn collapse_all(&mut self) {
        for v in self.expanded.values_mut() {
            *v = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggles_and_collapses_sections() {
        let mut s = InspectorSections::with_defaults();
        assert!(s.is_open("transform"));
        assert!(!s.toggle("transform"));
        s.collapse_all();
        assert!(!s.is_open("color_fill"));
        s.expand_all();
        assert!(s.is_open("blending"));
    }
}
