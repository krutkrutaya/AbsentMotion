//! Generic bounded undo/redo history with coalescing keys for interactive drag/slider edits.

use std::collections::VecDeque;

#[derive(Debug, Clone)]
pub struct HistoryEntry<T> {
    pub label: String,
    pub coalesce_key: Option<String>,
    pub state: T,
}

#[derive(Debug, Clone)]
pub struct EditHistory<T> {
    max_steps: usize,
    undo: VecDeque<HistoryEntry<T>>,
    redo: Vec<HistoryEntry<T>>,
}

impl<T: Clone> EditHistory<T> {
    pub fn new(max_steps: usize) -> Self {
        Self {
            max_steps: max_steps.clamp(1, 500),
            undo: VecDeque::new(),
            redo: Vec::new(),
        }
    }

    /// Records a snapshot before mutating state.
    /// If `coalesce_key` matches the top undo entry, the existing snapshot is preserved so
    /// continuous edits (like dragging a slider) collapse into a single undo action.
    pub fn push(&mut self, label: impl Into<String>, coalesce_key: Option<&str>, state: T) {
        self.redo.clear();
        if let (Some(key), Some(last)) = (coalesce_key, self.undo.back()) {
            if last.coalesce_key.as_deref() == Some(key) {
                return;
            }
        }
        if self.undo.len() >= self.max_steps {
            self.undo.pop_front();
        }
        self.undo.push_back(HistoryEntry {
            label: label.into(),
            coalesce_key: coalesce_key.map(str::to_string),
            state,
        });
    }

    /// Breaks coalescing so the next edit creates a fresh undo step.
    pub fn commit_group(&mut self) {
        if let Some(last) = self.undo.back_mut() {
            last.coalesce_key = None;
        }
    }

    pub fn undo(&mut self, current: T) -> Option<(String, T)> {
        let entry = self.undo.pop_back()?;
        let label = entry.label.clone();
        self.redo.push(HistoryEntry {
            label: entry.label,
            coalesce_key: None,
            state: current,
        });
        Some((label, entry.state))
    }

    pub fn redo(&mut self, current: T) -> Option<(String, T)> {
        let entry = self.redo.pop()?;
        let label = entry.label.clone();
        self.undo.push_back(HistoryEntry {
            label: entry.label,
            coalesce_key: None,
            state: current,
        });
        Some((label, entry.state))
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }

    pub fn redo_len(&self) -> usize {
        self.redo.len()
    }

    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coalesces_continuous_edits_and_roundtrips() {
        let mut h = EditHistory::new(10);
        h.push("Move X", Some("drag_x"), 0);
        h.push("Move X", Some("drag_x"), 5);
        h.push("Move X", Some("drag_x"), 10);
        assert_eq!(h.undo_len(), 1);
        let (_, prev) = h.undo(20).unwrap();
        assert_eq!(prev, 0);
        let (_, next) = h.redo(0).unwrap();
        assert_eq!(next, 20);
    }

    #[test]
    fn respects_max_capacity() {
        let mut h = EditHistory::new(3);
        for i in 0..5 {
            h.push("step", None, i);
        }
        assert_eq!(h.undo_len(), 3);
        let (_, v) = h.undo(99).unwrap();
        assert_eq!(v, 4);
    }
}
