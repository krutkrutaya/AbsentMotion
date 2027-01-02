//! Autosave timer policy and dirty-state tracking for crash-safe project editing.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutosavePolicy {
    pub enabled: bool,
    pub interval_ms: u64,
    pub min_edit_debounce_ms: u64,
    pub max_snapshots: usize,
    last_save_ms: u64,
    last_edit_ms: Option<u64>,
    dirty: bool,
}

impl Default for AutosavePolicy {
    fn default() -> Self {
        Self {
            enabled: true,
            interval_ms: 120_000,
            min_edit_debounce_ms: 2_000,
            max_snapshots: 5,
            last_save_ms: 0,
            last_edit_ms: None,
            dirty: false,
        }
    }
}

impl AutosavePolicy {
    pub fn mark_edited(&mut self, now_ms: u64) {
        self.dirty = true;
        self.last_edit_ms = Some(now_ms);
    }

    pub fn mark_saved(&mut self, now_ms: u64) {
        self.dirty = false;
        self.last_save_ms = now_ms;
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Returns true if an autosave snapshot should be written at `now_ms`.
    pub fn should_autosave(&self, now_ms: u64) -> bool {
        if !self.enabled || !self.dirty {
            return false;
        }
        let elapsed_since_save = now_ms.saturating_sub(self.last_save_ms);
        if elapsed_since_save < self.interval_ms {
            return false;
        }
        match self.last_edit_ms {
            Some(edit_t) => now_ms.saturating_sub(edit_t) >= self.min_edit_debounce_ms,
            None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn autosave_respects_interval_and_debounce() {
        let mut p = AutosavePolicy::default();
        assert!(!p.should_autosave(200_000));
        p.mark_edited(100_000);
        assert!(!p.should_autosave(101_000));
        assert!(!p.should_autosave(119_000));
        assert!(p.should_autosave(125_000));
        p.mark_saved(125_000);
        assert!(!p.should_autosave(300_000));
    }
}
