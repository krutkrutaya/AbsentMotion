//! Timeline zoom, scroll offset, and pixel↔millisecond viewport math.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimelineViewport {
    pub scroll_ms: f64,
    pub px_per_sec: f64,
    pub width_px: f32,
    pub duration_ms: u64,
}

impl Default for TimelineViewport {
    fn default() -> Self {
        Self {
            scroll_ms: 0.0,
            px_per_sec: 120.0,
            width_px: 1000.0,
            duration_ms: 10_000,
        }
    }
}

impl TimelineViewport {
    pub fn ms_to_x(&self, time_ms: f64) -> f32 {
        (((time_ms - self.scroll_ms) / 1000.0) * self.px_per_sec.max(1.0)) as f32
    }

    pub fn x_to_ms(&self, x_px: f32) -> f64 {
        let raw = self.scroll_ms + (x_px as f64 / self.px_per_sec.max(1.0)) * 1000.0;
        raw.clamp(0.0, self.duration_ms.max(1) as f64)
    }

    pub fn zoom_at(&mut self, factor: f64, anchor_x_px: f32) {
        if !factor.is_finite() || factor <= 0.0 {
            return;
        }
        let anchor_ms = self.x_to_ms(anchor_x_px);
        self.px_per_sec = (self.px_per_sec * factor).clamp(10.0, 2000.0);
        let new_scroll = anchor_ms - (anchor_x_px as f64 / self.px_per_sec) * 1000.0;
        self.scroll_ms = new_scroll.clamp(0.0, self.duration_ms as f64);
    }

    pub fn fit_all(&mut self, pad_px: f32) {
        let usable = (self.width_px - pad_px.max(0.0) * 2.0).max(64.0) as f64;
        let dur_sec = (self.duration_ms as f64 / 1000.0).max(0.5);
        self.px_per_sec = (usable / dur_sec).clamp(10.0, 2000.0);
        self.scroll_ms = 0.0;
    }

    pub fn visible_range_ms(&self) -> (f64, f64) {
        let span = (self.width_px.max(1.0) as f64 / self.px_per_sec.max(1.0)) * 1000.0;
        (self.scroll_ms, self.scroll_ms + span)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_preserves_anchor_time() {
        let mut vp = TimelineViewport::default();
        let before = vp.x_to_ms(400.0);
        vp.zoom_at(2.0, 400.0);
        let after = vp.x_to_ms(400.0);
        assert!((before - after).abs() < 1.0);
    }
}
