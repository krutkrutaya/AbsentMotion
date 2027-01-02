//! Preview canvas viewport math: pan/zoom/fit, snapping guides, and transform gizmo hit-testing.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewportState {
    pub canvas_w: f32,
    pub canvas_h: f32,
    pub view_w: f32,
    pub view_h: f32,
    pub zoom: f32,
    pub pan_x: f32,
    pub pan_y: f32,
    pub show_grid: bool,
    pub grid_spacing: f32,
    pub snap_enabled: bool,
    pub snap_threshold_px: f32,
}

impl Default for ViewportState {
    fn default() -> Self {
        Self {
            canvas_w: 1920.0,
            canvas_h: 1080.0,
            view_w: 1280.0,
            view_h: 720.0,
            zoom: 1.0,
            pan_x: 0.0,
            pan_y: 0.0,
            show_grid: false,
            grid_spacing: 64.0,
            snap_enabled: true,
            snap_threshold_px: 8.0,
        }
    }
}

impl ViewportState {
    pub fn fit_to_view(&mut self, padding_px: f32) {
        let pad = padding_px.max(0.0) * 2.0;
        let avail_w = (self.view_w - pad).max(16.0);
        let avail_h = (self.view_h - pad).max(16.0);
        let zx = avail_w / self.canvas_w.max(1.0);
        let zy = avail_h / self.canvas_h.max(1.0);
        self.zoom = zx.min(zy).clamp(0.05, 16.0);
        self.pan_x = 0.0;
        self.pan_y = 0.0;
    }

    pub fn set_zoom_centered(&mut self, next_zoom: f32, screen_x: f32, screen_y: f32) {
        let clamped = if next_zoom.is_finite() {
            next_zoom.clamp(0.05, 16.0)
        } else {
            return;
        };
        let (scene_x, scene_y) = self.screen_to_scene(screen_x, screen_y);
        self.zoom = clamped;
        let (new_sx, new_sy) = self.scene_to_screen(scene_x, scene_y);
        self.pan_x += screen_x - new_sx;
        self.pan_y += screen_y - new_sy;
    }

    pub fn scene_to_screen(&self, sx: f32, sy: f32) -> (f32, f32) {
        let ox = self.view_w * 0.5 + self.pan_x - self.canvas_w * 0.5 * self.zoom;
        let oy = self.view_h * 0.5 + self.pan_y - self.canvas_h * 0.5 * self.zoom;
        (ox + sx * self.zoom, oy + sy * self.zoom)
    }

    pub fn screen_to_scene(&self, vx: f32, vy: f32) -> (f32, f32) {
        let z = self.zoom.max(0.01);
        let ox = self.view_w * 0.5 + self.pan_x - self.canvas_w * 0.5 * z;
        let oy = self.view_h * 0.5 + self.pan_y - self.canvas_h * 0.5 * z;
        ((vx - ox) / z, (vy - oy) / z)
    }

    /// Snaps a candidate scene position to canvas center/edges and optional grid lines.
    pub fn snap_point(&self, x: f32, y: f32) -> (f32, f32, Vec<SnapGuide>) {
        if !self.snap_enabled || !x.is_finite() || !y.is_finite() {
            return (x, y, Vec::new());
        }
        let thresh = self.snap_threshold_px / self.zoom.max(0.05);
        let mut sx = x;
        let mut sy = y;
        let mut guides = Vec::new();

        let x_targets = [0.0, self.canvas_w * 0.5, self.canvas_w];
        for &tx in &x_targets {
            if (x - tx).abs() <= thresh {
                sx = tx;
                guides.push(SnapGuide::Vertical(tx));
                break;
            }
        }
        let y_targets = [0.0, self.canvas_h * 0.5, self.canvas_h];
        for &ty in &y_targets {
            if (y - ty).abs() <= thresh {
                sy = ty;
                guides.push(SnapGuide::Horizontal(ty));
                break;
            }
        }

        if guides.is_empty() && self.show_grid && self.grid_spacing >= 4.0 {
            let gx = (x / self.grid_spacing).round() * self.grid_spacing;
            let gy = (y / self.grid_spacing).round() * self.grid_spacing;
            if (x - gx).abs() <= thresh {
                sx = gx;
                guides.push(SnapGuide::Vertical(gx));
            }
            if (y - gy).abs() <= thresh {
                sy = gy;
                guides.push(SnapGuide::Horizontal(gy));
            }
        }
        (sx, sy, guides)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SnapGuide {
    Vertical(f32),
    Horizontal(f32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GizmoHandle {
    TopLeft,
    Top,
    TopRight,
    Right,
    BottomRight,
    Bottom,
    BottomLeft,
    Left,
    Rotate,
    Anchor,
}

/// Tests which gizmo handle lies within `hit_radius` pixels of `(px, py)` for an axis-aligned box.
pub fn hit_test_gizmo(
    px: f32,
    py: f32,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    hit_radius: f32,
) -> Option<GizmoHandle> {
    let r = hit_radius.max(2.0);
    let r2 = r * r;
    let cx = x + w * 0.5;
    let cy = y + h * 0.5;
    let handles = [
        (GizmoHandle::TopLeft, x, y),
        (GizmoHandle::Top, cx, y),
        (GizmoHandle::TopRight, x + w, y),
        (GizmoHandle::Right, x + w, cy),
        (GizmoHandle::BottomRight, x + w, y + h),
        (GizmoHandle::Bottom, cx, y + h),
        (GizmoHandle::BottomLeft, x, y + h),
        (GizmoHandle::Left, x, cy),
        (GizmoHandle::Rotate, cx, y - 32.0),
        (GizmoHandle::Anchor, cx, cy),
    ];
    for (kind, hx, hy) in handles {
        let dx = px - hx;
        let dy = py - hy;
        if dx * dx + dy * dy <= r2 {
            return Some(kind);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screen_scene_roundtrip() {
        let mut vp = ViewportState::default();
        vp.fit_to_view(20.0);
        let (sx, sy) = vp.scene_to_screen(500.0, 300.0);
        let (rx, ry) = vp.screen_to_scene(sx, sy);
        assert!((rx - 500.0).abs() < 1e-2);
        assert!((ry - 300.0).abs() < 1e-2);
    }

    #[test]
    fn snap_to_center_emits_guides() {
        let vp = ViewportState::default();
        let (sx, sy, guides) = vp.snap_point(962.0, 538.0);
        assert_eq!(sx, 960.0);
        assert_eq!(sy, 540.0);
        assert_eq!(guides.len(), 2);
    }

    #[test]
    fn hit_test_finds_corner_and_rotate_handle() {
        assert_eq!(
            hit_test_gizmo(100.0, 100.0, 100.0, 100.0, 200.0, 100.0, 10.0),
            Some(GizmoHandle::TopLeft)
        );
        assert_eq!(
            hit_test_gizmo(200.0, 68.0, 100.0, 100.0, 200.0, 100.0, 10.0),
            Some(GizmoHandle::Rotate)
        );
    }
}
