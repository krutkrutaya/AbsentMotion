//! Keyframe graph editor state: cubic Bezier easing curves, multi-selection,
//! clipboard copy/paste, and time scaling/shifting.

use std::collections::BTreeSet;

/// Named easing presets shown in the timeline keyframe editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CurvePreset {
    #[default]
    Linear,
    Hold,
    EaseIn,
    EaseOut,
    EaseInOut,
    BounceOut,
    Overshoot,
}

impl CurvePreset {
    /// All selectable easing presets.
    pub const ALL: [Self; 7] = [
        Self::Linear,
        Self::Hold,
        Self::EaseIn,
        Self::EaseOut,
        Self::EaseInOut,
        Self::BounceOut,
        Self::Overshoot,
    ];

    /// Parse a preset name (case-insensitive).
    pub fn parse(name: &str) -> Self {
        match name.trim().to_ascii_lowercase().as_str() {
            "hold" => Self::Hold,
            "ease_in" | "easein" => Self::EaseIn,
            "ease_out" | "easeout" => Self::EaseOut,
            "ease_in_out" | "easeinout" => Self::EaseInOut,
            "bounce_out" | "bounceout" => Self::BounceOut,
            "overshoot" => Self::Overshoot,
            _ => Self::Linear,
        }
    }

    /// Canonical identifier string.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Linear => "linear",
            Self::Hold => "hold",
            Self::EaseIn => "ease_in",
            Self::EaseOut => "ease_out",
            Self::EaseInOut => "ease_in_out",
            Self::BounceOut => "bounce_out",
            Self::Overshoot => "overshoot",
        }
    }

    /// Evaluate the normalized curve factor for `t` in `[0.0, 1.0]`.
    pub fn evaluate(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Self::Linear => t,
            Self::Hold => {
                if t >= 1.0 {
                    1.0
                } else {
                    0.0
                }
            }
            Self::EaseIn => cubic_bezier_y(0.42, 0.0, 1.0, 1.0, t),
            Self::EaseOut => cubic_bezier_y(0.0, 0.0, 0.58, 1.0, t),
            Self::EaseInOut => cubic_bezier_y(0.42, 0.0, 0.58, 1.0, t),
            Self::BounceOut => bounce_out(t),
            Self::Overshoot => {
                let c1 = 1.701_58_f32;
                let c3 = c1 + 1.0;
                1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
            }
        }
    }
}

/// Evaluate the Y component of a CSS-style cubic Bezier `(x1, y1, x2, y2)` at progress `x`.
pub fn cubic_bezier_y(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    // Binary search parameter u in [0, 1] such that Bx(u) ~= x.
    let mut lo = 0.0f32;
    let mut hi = 1.0f32;
    let mut u = x;
    for _ in 0..16 {
        u = 0.5 * (lo + hi);
        let bx = sample_bezier(x1, x2, u);
        if (bx - x).abs() < 1e-5 {
            break;
        }
        if bx < x {
            lo = u;
        } else {
            hi = u;
        }
    }
    sample_bezier(y1, y2, u)
}

fn sample_bezier(p1: f32, p2: f32, u: f32) -> f32 {
    let inv = 1.0 - u;
    3.0 * inv * inv * u * p1 + 3.0 * inv * u * u * p2 + u * u * u
}

fn bounce_out(t: f32) -> f32 {
    let n1 = 7.5625;
    let d1 = 2.75;
    if t < 1.0 / d1 {
        n1 * t * t
    } else if t < 2.0 / d1 {
        let u = t - 1.5 / d1;
        n1 * u * u + 0.75
    } else if t < 2.5 / d1 {
        let u = t - 2.25 / d1;
        n1 * u * u + 0.9375
    } else {
        let u = t - 2.625 / d1;
        n1 * u * u + 0.984375
    }
}

/// Editable keyframe entry stored inside the graph editor.
#[derive(Debug, Clone, PartialEq)]
pub struct EditorKeyframe {
    pub id: u64,
    pub layer_id: i64,
    pub property: String,
    pub time_ms: i32,
    pub value: f32,
    pub curve: CurvePreset,
}

/// Multi-key selection, clipboard, and time-shift operations.
#[derive(Debug, Default)]
pub struct KeyframeEditor {
    next_id: u64,
    keys: Vec<EditorKeyframe>,
    selection: BTreeSet<u64>,
    clipboard: Vec<EditorKeyframe>,
}

impl KeyframeEditor {
    /// Create an empty keyframe editor.
    pub fn new() -> Self {
        Self {
            next_id: 1,
            keys: Vec::new(),
            selection: BTreeSet::new(),
            clipboard: Vec::new(),
        }
    }

    /// Add a keyframe and return its id.
    pub fn add(
        &mut self,
        layer_id: i64,
        property: impl Into<String>,
        time_ms: i32,
        value: f32,
        curve: CurvePreset,
    ) -> u64 {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        self.keys.push(EditorKeyframe {
            id,
            layer_id,
            property: property.into(),
            time_ms: time_ms.max(0),
            value: if value.is_finite() { value } else { 0.0 },
            curve,
        });
        self.keys.sort_by_key(|k| (k.layer_id, k.time_ms, k.id));
        id
    }

    /// Remove a keyframe by id. Returns `true` if removed.
    pub fn remove(&mut self, id: u64) -> bool {
        let before = self.keys.len();
        self.keys.retain(|k| k.id != id);
        self.selection.remove(&id);
        self.keys.len() != before
    }

    /// Borrow all keyframes in sorted order.
    pub fn keys(&self) -> &[EditorKeyframe] {
        &self.keys
    }

    /// Select a single keyframe (optionally extending selection).
    pub fn select(&mut self, id: u64, additive: bool) {
        if !additive {
            self.selection.clear();
        }
        if self.keys.iter().any(|k| k.id == id) {
            self.selection.insert(id);
        }
    }

    /// Selected keyframe ids.
    pub fn selected_ids(&self) -> &BTreeSet<u64> {
        &self.selection
    }

    /// Delete all currently selected keyframes.
    pub fn delete_selected(&mut self) -> usize {
        if self.selection.is_empty() {
            return 0;
        }
        let sel = std::mem::take(&mut self.selection);
        let before = self.keys.len();
        self.keys.retain(|k| !sel.contains(&k.id));
        before - self.keys.len()
    }

    /// Shift all selected keyframes by `delta_ms` (clamped to `>= 0`).
    pub fn shift_selected(&mut self, delta_ms: i32) {
        for kf in &mut self.keys {
            if self.selection.contains(&kf.id) {
                kf.time_ms = kf.time_ms.saturating_add(delta_ms).max(0);
            }
        }
        self.keys.sort_by_key(|k| (k.layer_id, k.time_ms, k.id));
    }

    /// Apply a curve preset to all selected keyframes.
    pub fn set_selected_curve(&mut self, curve: CurvePreset) {
        for kf in &mut self.keys {
            if self.selection.contains(&kf.id) {
                kf.curve = curve;
            }
        }
    }

    /// Copy selected keyframes into the internal clipboard normalized to the earliest time.
    pub fn copy_selected(&mut self) -> usize {
        let mut copied: Vec<EditorKeyframe> = self
            .keys
            .iter()
            .filter(|k| self.selection.contains(&k.id))
            .cloned()
            .collect();
        if let Some(min_t) = copied.iter().map(|k| k.time_ms).min() {
            for k in &mut copied {
                k.time_ms = k.time_ms.saturating_sub(min_t);
            }
        }
        let count = copied.len();
        self.clipboard = copied;
        count
    }

    /// Paste clipboard keyframes at `base_time_ms` onto `target_layer`.
    pub fn paste_at(&mut self, target_layer: i64, base_time_ms: i32) -> Vec<u64> {
        let mut ids = Vec::with_capacity(self.clipboard.len());
        let items = self.clipboard.clone();
        self.selection.clear();
        for item in items {
            let id = self.add(
                target_layer,
                item.property,
                base_time_ms.saturating_add(item.time_ms).max(0),
                item.value,
                item.curve,
            );
            self.selection.insert(id);
            ids.push(id);
        }
        ids
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curve_presets_stay_bounded_at_endpoints() {
        for preset in CurvePreset::ALL {
            assert!((preset.evaluate(0.0) - 0.0).abs() < 1e-3);
            assert!((preset.evaluate(1.0) - 1.0).abs() < 1e-3);
        }
        assert_eq!(CurvePreset::Hold.evaluate(0.5), 0.0);
        assert!(CurvePreset::Overshoot.evaluate(0.75) > 0.9);
    }

    #[test]
    fn copy_paste_shift_and_delete_selected() {
        let mut ed = KeyframeEditor::new();
        let a = ed.add(1, "opacity", 100, 0.0, CurvePreset::Linear);
        let b = ed.add(1, "opacity", 400, 1.0, CurvePreset::EaseInOut);
        ed.select(a, false);
        ed.select(b, true);
        ed.set_selected_curve(CurvePreset::EaseOut);
        assert_eq!(ed.copy_selected(), 2);

        let pasted = ed.paste_at(2, 1000);
        assert_eq!(pasted.len(), 2);
        ed.shift_selected(50);
        let times: Vec<i32> = ed
            .keys()
            .iter()
            .filter(|k| k.layer_id == 2)
            .map(|k| k.time_ms)
            .collect();
        assert_eq!(times, vec![1050, 1350]);
        assert_eq!(ed.delete_selected(), 2);
        assert_eq!(ed.keys().len(), 2);
    }
}
