//! Multi-keyframe marquee selection, relative time shifting, and clipboard copy/paste.

#[derive(Debug, Clone, PartialEq)]
pub struct SelectedKeyRef {
    pub layer_id: i64,
    pub property: String,
    pub time_ms: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClipboardKey {
    pub property: String,
    pub rel_time_ms: i32,
    pub value: f32,
}

#[derive(Debug, Clone, Default)]
pub struct TimelineSelection {
    pub keys: Vec<SelectedKeyRef>,
    pub clipboard: Vec<ClipboardKey>,
}

impl TimelineSelection {
    pub fn clear(&mut self) {
        self.keys.clear();
    }

    pub fn toggle(&mut self, item: SelectedKeyRef) {
        if let Some(pos) = self.keys.iter().position(|k| k == &item) {
            self.keys.remove(pos);
        } else {
            self.keys.push(item);
        }
    }

    /// Copies selected keyframe values relative to the earliest selected timestamp.
    pub fn copy_values(&mut self, resolver: impl Fn(&SelectedKeyRef) -> Option<f32>) -> usize {
        let Some(min_t) = self.keys.iter().map(|k| k.time_ms).min() else {
            self.clipboard.clear();
            return 0;
        };
        let mut out = Vec::new();
        for k in &self.keys {
            if let Some(v) = resolver(k) {
                out.push(ClipboardKey {
                    property: k.property.clone(),
                    rel_time_ms: k.time_ms.saturating_sub(min_t),
                    value: v,
                });
            }
        }
        let n = out.len();
        self.clipboard = out;
        n
    }

    /// Returns concrete paste events anchored at `target_time_ms`.
    pub fn paste_at(&self, target_time_ms: i32) -> Vec<(String, i32, f32)> {
        self.clipboard
            .iter()
            .map(|ck| {
                (
                    ck.property.clone(),
                    target_time_ms.saturating_add(ck.rel_time_ms).max(0),
                    ck.value,
                )
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_paste_preserves_relative_offsets() {
        let mut sel = TimelineSelection::default();
        sel.toggle(SelectedKeyRef {
            layer_id: 1,
            property: "opacity".into(),
            time_ms: 500,
        });
        sel.toggle(SelectedKeyRef {
            layer_id: 1,
            property: "opacity".into(),
            time_ms: 900,
        });
        let n = sel.copy_values(|k| Some(if k.time_ms == 500 { 0.0 } else { 1.0 }));
        assert_eq!(n, 2);
        let pasted = sel.paste_at(2000);
        assert_eq!(pasted[0].1, 2000);
        assert_eq!(pasted[1].1, 2400);
    }
}
