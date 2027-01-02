//! Video stabilization trajectory smoothing and crop-zoom compensation.
//!
//! Ported conceptually from `shared/kotlin/app/absentmotion/editor/Stabilize.kt`.

/// Per-frame camera motion estimate in pixels and radians.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CameraTransform {
    pub tx: f32,
    pub ty: f32,
    pub rot_rad: f32,
}

/// Correction transform applied to stabilize one frame.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StabilizationOffset {
    pub dx: f32,
    pub dy: f32,
    pub drot_rad: f32,
}

/// Compute per-frame stabilization offsets using a centered moving-average smoothing window.
pub fn compute_stabilization(
    trajectory: &[CameraTransform],
    window_radius: usize,
    strength: f32,
) -> Vec<StabilizationOffset> {
    if trajectory.is_empty() {
        return Vec::new();
    }
    let s = if strength.is_finite() {
        strength.clamp(0.0, 1.0)
    } else {
        1.0
    };
    let r = window_radius.min(120);
    let len = trajectory.len();

    let mut offsets = Vec::with_capacity(len);
    for (i, &cur) in trajectory.iter().enumerate() {
        let lo = i.saturating_sub(r);
        let hi = (i + r + 1).min(len);
        let count = (hi - lo) as f32;
        let (mut stx, mut sty, mut srot) = (0.0f32, 0.0f32, 0.0f32);
        for item in &trajectory[lo..hi] {
            stx += item.tx;
            sty += item.ty;
            srot += item.rot_rad;
        }
        let avg_tx = stx / count;
        let avg_ty = sty / count;
        let avg_rot = srot / count;
        offsets.push(StabilizationOffset {
            dx: (avg_tx - cur.tx) * s,
            dy: (avg_ty - cur.ty) * s,
            drot_rad: (avg_rot - cur.rot_rad) * s,
        });
    }
    offsets
}

/// Minimum uniform zoom scale required to hide black borders introduced by `offsets`.
pub fn required_crop_zoom(width: u32, height: u32, offsets: &[StabilizationOffset]) -> f32 {
    let w = width.max(1) as f32;
    let h = height.max(1) as f32;
    let mut max_zoom = 1.0f32;
    for off in offsets {
        let zx = w / (w - 2.0 * off.dx.abs()).max(1.0);
        let zy = h / (h - 2.0 * off.dy.abs()).max(1.0);
        let zrot = off.drot_rad.cos().abs() + off.drot_rad.sin().abs() * (w / h).max(h / w);
        max_zoom = max_zoom.max(zx).max(zy).max(zrot);
    }
    max_zoom.clamp(1.0, 2.5)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stabilization_reduces_jitter_and_estimates_zoom() {
        let traj = vec![
            CameraTransform {
                tx: 0.0,
                ty: 0.0,
                rot_rad: 0.0,
            },
            CameraTransform {
                tx: 10.0,
                ty: -4.0,
                rot_rad: 0.0,
            },
            CameraTransform {
                tx: 0.0,
                ty: 0.0,
                rot_rad: 0.0,
            },
        ];
        let offs = compute_stabilization(&traj, 1, 1.0);
        assert_eq!(offs.len(), 3);
        assert!(offs[1].dx < 0.0);
        let zoom = required_crop_zoom(1000, 1000, &offs);
        assert!(zoom > 1.0);
        assert!(zoom < 1.2);
    }
}
