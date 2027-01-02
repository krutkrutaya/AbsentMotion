//! Command palette action registry, fuzzy search ranking, and recent command LRU.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandDef {
    pub id: &'static str,
    pub title: &'static str,
    pub category: &'static str,
    pub shortcut: &'static str,
}

pub const DEFAULT_COMMANDS: &[CommandDef] = &[
    CommandDef {
        id: "file.new",
        title: "New Project",
        category: "File",
        shortcut: "Ctrl+N",
    },
    CommandDef {
        id: "file.open",
        title: "Open Project",
        category: "File",
        shortcut: "Ctrl+O",
    },
    CommandDef {
        id: "file.save",
        title: "Save Project",
        category: "File",
        shortcut: "Ctrl+S",
    },
    CommandDef {
        id: "file.export",
        title: "Export Video / GIF",
        category: "File",
        shortcut: "Ctrl+E",
    },
    CommandDef {
        id: "edit.undo",
        title: "Undo",
        category: "Edit",
        shortcut: "Ctrl+Z",
    },
    CommandDef {
        id: "edit.redo",
        title: "Redo",
        category: "Edit",
        shortcut: "Ctrl+Shift+Z",
    },
    CommandDef {
        id: "layer.split",
        title: "Split Layer at Playhead",
        category: "Layer",
        shortcut: "S",
    },
    CommandDef {
        id: "layer.duplicate",
        title: "Duplicate Selected Layer",
        category: "Layer",
        shortcut: "Ctrl+D",
    },
    CommandDef {
        id: "layer.delete",
        title: "Delete Selected Layer",
        category: "Layer",
        shortcut: "Delete",
    },
    CommandDef {
        id: "layer.group",
        title: "Group Layers",
        category: "Layer",
        shortcut: "Ctrl+G",
    },
    CommandDef {
        id: "view.fit",
        title: "Fit Canvas to Viewport",
        category: "View",
        shortcut: "Ctrl+0",
    },
    CommandDef {
        id: "view.toggle_grid",
        title: "Toggle Snapping Grid",
        category: "View",
        shortcut: "Ctrl+'",
    },
    CommandDef {
        id: "timeline.play",
        title: "Play / Pause Preview",
        category: "Timeline",
        shortcut: "Space",
    },
    CommandDef {
        id: "timeline.add_keyframe",
        title: "Add Keyframe",
        category: "Timeline",
        shortcut: "K",
    },
    CommandDef {
        id: "effects.browser",
        title: "Open Effect Browser",
        category: "Effects",
        shortcut: "Ctrl+Shift+E",
    },
];

pub struct CommandPalette {
    commands: Vec<CommandDef>,
    recent_ids: Vec<String>,
    max_recent: usize,
}

impl Default for CommandPalette {
    fn default() -> Self {
        Self {
            commands: DEFAULT_COMMANDS.to_vec(),
            recent_ids: Vec::new(),
            max_recent: 8,
        }
    }
}

impl CommandPalette {
    pub fn record_used(&mut self, id: &str) {
        self.recent_ids.retain(|r| r != id);
        self.recent_ids.insert(0, id.to_string());
        self.recent_ids.truncate(self.max_recent);
    }

    pub fn search(&self, query: &str) -> Vec<&CommandDef> {
        let q = query.trim().to_ascii_lowercase();
        if q.is_empty() {
            let mut ordered: Vec<&CommandDef> = Vec::with_capacity(self.commands.len());
            for rid in &self.recent_ids {
                if let Some(cmd) = self.commands.iter().find(|c| c.id == rid) {
                    ordered.push(cmd);
                }
            }
            for cmd in &self.commands {
                if !ordered.iter().any(|o| o.id == cmd.id) {
                    ordered.push(cmd);
                }
            }
            return ordered;
        }
        let mut scored: Vec<(u32, &CommandDef)> = Vec::new();
        for cmd in &self.commands {
            let title_l = cmd.title.to_ascii_lowercase();
            let cat_l = cmd.category.to_ascii_lowercase();
            let score = if title_l.starts_with(&q) {
                100
            } else if title_l.contains(&q) {
                70
            } else if cat_l.contains(&q) {
                40
            } else if is_subsequence(&q, &title_l) {
                20
            } else {
                0
            };
            if score > 0 {
                scored.push((score, cmd));
            }
        }
        scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.title.cmp(b.1.title)));
        scored.into_iter().map(|(_, c)| c).collect()
    }
}

fn is_subsequence(needle: &str, haystack: &str) -> bool {
    let mut h_chars = haystack.chars();
    for nc in needle.chars() {
        if !h_chars.any(|hc| hc == nc) {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_ranks_prefix_matches_first() {
        let p = CommandPalette::default();
        let hits = p.search("exp");
        assert!(!hits.is_empty());
        assert_eq!(hits[0].id, "file.export");
    }

    #[test]
    fn recent_commands_bubble_to_top() {
        let mut p = CommandPalette::default();
        p.record_used("layer.split");
        let all = p.search("");
        assert_eq!(all[0].id, "layer.split");
    }
}
