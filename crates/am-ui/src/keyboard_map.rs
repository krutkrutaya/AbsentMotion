//! Editor keyboard shortcut binding table with conflict detection and platform formatting.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct KeyChord {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub key: String,
}

impl KeyChord {
    pub fn new(ctrl: bool, shift: bool, alt: bool, key: impl Into<String>) -> Self {
        Self {
            ctrl,
            shift,
            alt,
            key: key.into().to_ascii_uppercase(),
        }
    }

    pub fn format(&self, macos_style: bool) -> String {
        let mut parts = Vec::new();
        if self.ctrl {
            parts.push(if macos_style { "Cmd" } else { "Ctrl" });
        }
        if self.alt {
            parts.push(if macos_style { "Option" } else { "Alt" });
        }
        if self.shift {
            parts.push("Shift");
        }
        parts.push(&self.key);
        parts.join("+")
    }

    pub fn parse(raw: &str) -> Option<Self> {
        let mut ctrl = false;
        let mut shift = false;
        let mut alt = false;
        let mut key = None;
        for tok in raw.split('+').map(str::trim).filter(|s| !s.is_empty()) {
            match tok.to_ascii_lowercase().as_str() {
                "ctrl" | "cmd" | "meta" | "super" => ctrl = true,
                "shift" => shift = true,
                "alt" | "option" | "opt" => alt = true,
                other => key = Some(other.to_ascii_uppercase()),
            }
        }
        Some(Self {
            ctrl,
            shift,
            alt,
            key: key?,
        })
    }
}

#[derive(Debug, Clone, Default)]
pub struct KeyMap {
    bindings: BTreeMap<String, KeyChord>,
}

impl KeyMap {
    pub fn with_defaults() -> Self {
        let mut km = Self::default();
        km.bind("file.new", KeyChord::new(true, false, false, "N"));
        km.bind("file.open", KeyChord::new(true, false, false, "O"));
        km.bind("file.save", KeyChord::new(true, false, false, "S"));
        km.bind("file.export", KeyChord::new(true, false, false, "E"));
        km.bind("edit.undo", KeyChord::new(true, false, false, "Z"));
        km.bind("edit.redo", KeyChord::new(true, true, false, "Z"));
        km.bind("layer.duplicate", KeyChord::new(true, false, false, "D"));
        km.bind("layer.group", KeyChord::new(true, false, false, "G"));
        km.bind("layer.split", KeyChord::new(false, false, false, "S"));
        km.bind("timeline.play", KeyChord::new(false, false, false, "SPACE"));
        km.bind("timeline.keyframe", KeyChord::new(false, false, false, "K"));
        km
    }

    pub fn bind(&mut self, action_id: impl Into<String>, chord: KeyChord) {
        self.bindings.insert(action_id.into(), chord);
    }

    pub fn lookup_action(&self, chord: &KeyChord) -> Option<&str> {
        self.bindings
            .iter()
            .find(|(_, c)| *c == chord)
            .map(|(id, _)| id.as_str())
    }

    /// Returns pairs of distinct action IDs sharing the exact same key chord.
    pub fn find_conflicts(&self) -> Vec<(String, String, KeyChord)> {
        let entries: Vec<(&String, &KeyChord)> = self.bindings.iter().collect();
        let mut conflicts = Vec::new();
        for i in 0..entries.len() {
            for j in i + 1..entries.len() {
                if entries[i].1 == entries[j].1 {
                    conflicts.push((
                        entries[i].0.clone(),
                        entries[j].0.clone(),
                        entries[i].1.clone(),
                    ));
                }
            }
        }
        conflicts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_format_and_conflict_detection() {
        let mut km = KeyMap::with_defaults();
        assert!(km.find_conflicts().is_empty());
        let chord = KeyChord::parse("Ctrl+Shift+Z").unwrap();
        assert_eq!(chord.format(false), "Ctrl+Shift+Z");
        assert_eq!(chord.format(true), "Cmd+Shift+Z");
        assert_eq!(km.lookup_action(&chord), Some("edit.redo"));
        km.bind("custom.conflict", chord.clone());
        assert_eq!(km.find_conflicts().len(), 1);
    }
}
