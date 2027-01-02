//! Resizable split-pane layout solver with minimum sizes and collapse thresholds.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SplitPaneState {
    /// Split fraction in `[0.0, 1.0]`.
    pub ratio: f32,
    pub min_first_px: f32,
    pub min_second_px: f32,
    pub divider_px: f32,
    pub collapsed_first: bool,
    pub collapsed_second: bool,
}

impl Default for SplitPaneState {
    fn default() -> Self {
        Self {
            ratio: 0.72,
            min_first_px: 240.0,
            min_second_px: 200.0,
            divider_px: 4.0,
            collapsed_first: false,
            collapsed_second: false,
        }
    }
}

impl SplitPaneState {
    /// Resolves `(first_px, second_px)` for a total container extent `total_px`.
    pub fn resolve(&self, total_px: f32) -> (f32, f32) {
        let avail = (total_px - self.divider_px.max(0.0)).max(0.0);
        if self.collapsed_first {
            return (0.0, avail);
        }
        if self.collapsed_second {
            return (avail, 0.0);
        }
        let min_a = self.min_first_px.max(0.0).min(avail);
        let max_a = (avail - self.min_second_px.max(0.0)).max(min_a);
        let raw_a = avail * self.ratio.clamp(0.0, 1.0);
        let first = raw_a.clamp(min_a, max_a);
        (first, (avail - first).max(0.0))
    }

    pub fn drag_divider(&mut self, delta_px: f32, total_px: f32) {
        let avail = (total_px - self.divider_px.max(0.0)).max(1.0);
        let (cur_first, _) = self.resolve(total_px);
        let next = (cur_first + delta_px).clamp(0.0, avail);
        self.ratio = (next / avail).clamp(0.05, 0.95);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_pane_clamps_minimums_and_collapses() {
        let mut s = SplitPaneState::default();
        let (a, b) = s.resolve(1004.0);
        assert!((a + b - 1000.0).abs() < 1e-3);
        s.drag_divider(800.0, 1004.0);
        let (_, b2) = s.resolve(1004.0);
        assert!(b2 >= 200.0);
        s.collapsed_second = true;
        assert_eq!(s.resolve(1004.0), (1000.0, 0.0));
    }
}
