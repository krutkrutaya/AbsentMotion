//! Categorized keyboard shortcut cheat-sheet model with search and conflict detection.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShortcutEntry {
    pub action: String,
    pub category: String,
    pub chord: String,
    pub description: String,
}

#[derive(Clone, Debug, Default)]
pub struct ShortcutSheet {
    entries: Vec<ShortcutEntry>,
}

impl ShortcutSheet {
    pub fn default_editor() -> Self {
        let mut s = Self::default();
        s.add(
            "playback.toggle",
            "Playback",
            "Space",
            "Play or pause preview",
        );
        s.add(
            "playback.prev_frame",
            "Playback",
            "Left",
            "Step one frame back",
        );
        s.add(
            "playback.next_frame",
            "Playback",
            "Right",
            "Step one frame forward",
        );
        s.add("edit.undo", "Edit", "Ctrl+Z", "Undo last action");
        s.add("edit.redo", "Edit", "Ctrl+Shift+Z", "Redo undone action");
        s.add("edit.copy", "Edit", "Ctrl+C", "Copy selected layers");
        s.add("edit.paste", "Edit", "Ctrl+V", "Paste copied layers");
        s.add("edit.delete", "Edit", "Delete", "Delete selected layers");
        s.add(
            "timeline.split",
            "Timeline",
            "Ctrl+Shift+D",
            "Split layer at playhead",
        );
        s.add("timeline.zoom_in", "Timeline", "Ctrl+=", "Zoom timeline in");
        s.add(
            "timeline.zoom_out",
            "Timeline",
            "Ctrl+-",
            "Zoom timeline out",
        );
        s.add("timeline.snap", "Timeline", "S", "Toggle magnetic snapping");
        s.add("file.save", "File", "Ctrl+S", "Save current project");
        s.add("file.export", "File", "Ctrl+E", "Open export dialog");
        s.add("view.palette", "View", "Ctrl+K", "Open command palette");
        s
    }

    pub fn add(
        &mut self,
        action: impl Into<String>,
        category: impl Into<String>,
        chord: impl Into<String>,
        description: impl Into<String>,
    ) {
        self.entries.push(ShortcutEntry {
            action: action.into(),
            category: category.into(),
            chord: chord.into(),
            description: description.into(),
        });
    }

    pub fn filter(&self, query: &str) -> Vec<&ShortcutEntry> {
        let q = query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return self.entries.iter().collect();
        }
        self.entries
            .iter()
            .filter(|e| {
                e.action.to_ascii_lowercase().contains(&q)
                    || e.category.to_ascii_lowercase().contains(&q)
                    || e.chord.to_ascii_lowercase().contains(&q)
                    || e.description.to_ascii_lowercase().contains(&q)
            })
            .collect()
    }

    pub fn categories(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for e in &self.entries {
            if !out.iter().any(|c| c == &e.category) {
                out.push(e.category.clone());
            }
        }
        out
    }

    /// Return pairs of action IDs sharing the same normalized key chord.
    pub fn find_conflicts(&self) -> Vec<(String, String, String)> {
        let mut out = Vec::new();
        for i in 0..self.entries.len() {
            let ci = self.entries[i].chord.trim().to_ascii_lowercase();
            for j in (i + 1)..self.entries.len() {
                let cj = self.entries[j].chord.trim().to_ascii_lowercase();
                if !ci.is_empty() && ci == cj {
                    out.push((
                        self.entries[i].chord.clone(),
                        self.entries[i].action.clone(),
                        self.entries[j].action.clone(),
                    ));
                }
            }
        }
        out
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_sheet_has_no_conflicts_and_filters() {
        let mut sheet = ShortcutSheet::default_editor();
        assert!(sheet.find_conflicts().is_empty());
        assert!(!sheet.filter("play").is_empty());
        sheet.add("custom.dup", "Custom", "ctrl+s", "Duplicate save chord");
        assert_eq!(sheet.find_conflicts().len(), 1);
    }
}
