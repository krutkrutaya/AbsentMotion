//! Interactive cubic-bezier easing curve editor state (handle dragging & sampling).

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurveEditorState {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
    pub view_pad: f32,
}

impl Default for CurveEditorState {
    fn default() -> Self {
        Self {
            x1: 0.42,
            y1: 0.0,
            x2: 0.58,
            y2: 1.0,
            view_pad: 24.0,
        }
    }
}

impl CurveEditorState {
    pub fn set_handle_1(&mut self, x: f32, y: f32) {
        if x.is_finite() {
            self.x1 = x.clamp(0.0, 1.0);
        }
        if y.is_finite() {
            self.y1 = y.clamp(-0.5, 1.5);
        }
    }

    pub fn set_handle_2(&mut self, x: f32, y: f32) {
        if x.is_finite() {
            self.x2 = x.clamp(0.0, 1.0);
        }
        if y.is_finite() {
            self.y2 = y.clamp(-0.5, 1.5);
        }
    }

    pub fn to_css_string(&self) -> String {
        format!(
            "cubic-bezier({:.3}, {:.3}, {:.3}, {:.3})",
            self.x1, self.y1, self.x2, self.y2
        )
    }

    pub fn sample_points(&self, steps: usize) -> Vec<(f32, f32)> {
        let n = steps.clamp(4, 128);
        (0..=n)
            .map(|i| {
                let t = i as f32 / n as f32;
                let inv = 1.0 - t;
                let x = 3.0 * inv * inv * t * self.x1 + 3.0 * inv * t * t * self.x2 + t * t * t;
                let y = 3.0 * inv * inv * t * self.y1 + 3.0 * inv * t * t * self.y2 + t * t * t;
                (x, y)
            })
            .collect()
    }

    pub fn norm_to_widget(&self, nx: f32, ny: f32, width: f32, height: f32) -> (f32, f32) {
        let p = self.view_pad.max(0.0);
        let uw = (width - p * 2.0).max(1.0);
        let uh = (height - p * 2.0).max(1.0);
        (p + nx * uw, p + (1.0 - ny) * uh)
    }

    pub fn widget_to_norm(&self, wx: f32, wy: f32, width: f32, height: f32) -> (f32, f32) {
        let p = self.view_pad.max(0.0);
        let uw = (width - p * 2.0).max(1.0);
        let uh = (height - p * 2.0).max(1.0);
        ((wx - p) / uw, 1.0 - (wy - p) / uh)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_widget_coords_and_sample() {
        let ce = CurveEditorState::default();
        let (wx, wy) = ce.norm_to_widget(0.5, 0.25, 248.0, 248.0);
        let (nx, ny) = ce.widget_to_norm(wx, wy, 248.0, 248.0);
        assert!((nx - 0.5).abs() < 1e-3);
        assert!((ny - 0.25).abs() < 1e-3);
        assert_eq!(ce.sample_points(16).len(), 17);
    }
}
