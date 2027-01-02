//! Adaptive preview resolution scaler keeping frame render times inside target budget.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AdaptiveQuality {
    pub scale: f32,
    pub min_scale: f32,
    pub max_scale: f32,
    pub target_frame_ms: f32,
    pub scrub_scale_cap: f32,
}

impl Default for AdaptiveQuality {
    fn default() -> Self {
        Self {
            scale: 1.0,
            min_scale: 0.25,
            max_scale: 1.0,
            target_frame_ms: 16.6,
            scrub_scale_cap: 0.5,
        }
    }
}

impl AdaptiveQuality {
    /// Updates dynamic resolution scale from the latest observed frame duration.
    pub fn observe_frame_ms(&mut self, frame_ms: f32) {
        if !frame_ms.is_finite() || frame_ms <= 0.0 {
            return;
        }
        if frame_ms > self.target_frame_ms * 1.35 {
            self.scale = (self.scale * 0.85).max(self.min_scale);
        } else if frame_ms < self.target_frame_ms * 0.7 {
            self.scale = (self.scale + 0.05).min(self.max_scale);
        }
    }

    pub fn effective_dimensions(&self, width: u32, height: u32, is_scrubbing: bool) -> (u32, u32) {
        let s = if is_scrubbing {
            self.scale.min(self.scrub_scale_cap)
        } else {
            self.scale
        }
        .clamp(self.min_scale, self.max_scale);
        let w = (((width as f32 * s).round() as u32).max(16)) & !1;
        let h = (((height as f32 * s).round() as u32).max(16)) & !1;
        (w, h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scales_down_on_slow_frames_and_caps_while_scrubbing() {
        let mut aq = AdaptiveQuality::default();
        aq.observe_frame_ms(40.0);
        assert!(aq.scale < 1.0);
        let (sw, sh) = aq.effective_dimensions(1920, 1080, true);
        assert!(sw <= 960 && sh <= 540);
    }
}
