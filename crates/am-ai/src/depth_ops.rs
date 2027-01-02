//! Depth-map post-processing: normalization, defocus radius mapping, and pseudo-color ramp.

/// Normalizes a raw floating-point depth map into `[0.0, 1.0]`.
pub fn normalize_depth(depth: &[f32]) -> Vec<f32> {
    if depth.is_empty() {
        return Vec::new();
    }
    let mut lo = f32::INFINITY;
    let mut hi = f32::NEG_INFINITY;
    for &d in depth {
        if d.is_finite() {
            lo = lo.min(d);
            hi = hi.max(d);
        }
    }
    if !lo.is_finite() || !hi.is_finite() || (hi - lo).abs() <= 1e-6 {
        return vec![0.0; depth.len()];
    }
    let inv = 1.0 / (hi - lo);
    depth
        .iter()
        .map(|&d| {
            if d.is_finite() {
                ((d - lo) * inv).clamp(0.0, 1.0)
            } else {
                0.0
            }
        })
        .collect()
}

/// Computes per-pixel bokeh blur radius in pixels around `focus_depth` (`0.0..=1.0`).
pub fn compute_defocus_radii(
    depth_norm: &[f32],
    focus_depth: f32,
    aperture_width: f32,
    max_radius_px: f32,
) -> Vec<f32> {
    let focus = focus_depth.clamp(0.0, 1.0);
    let deadzone = aperture_width.clamp(0.0, 0.5);
    let max_r = max_radius_px.clamp(0.0, 64.0);
    depth_norm
        .iter()
        .map(|&d| {
            if !d.is_finite() {
                return 0.0;
            }
            let delta = (d - focus).abs();
            if delta <= deadzone {
                0.0
            } else {
                let norm = ((delta - deadzone) / (1.0 - deadzone).max(0.05)).clamp(0.0, 1.0);
                norm * max_r
            }
        })
        .collect()
}

/// Maps normalized depth `[0, 1]` to a high-contrast RGB heat-map visualization.
pub fn depth_to_rgba8(depth_norm: &[f32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(depth_norm.len() * 4);
    for &d in depth_norm {
        let t = if d.is_finite() {
            d.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let r = (1.5 - (4.0 * t - 3.0).abs()).clamp(0.0, 1.0);
        let g = (1.5 - (4.0 * t - 2.0).abs()).clamp(0.0, 1.0);
        let b = (1.5 - (4.0 * t - 1.0).abs()).clamp(0.0, 1.0);
        out.push((r * 255.0).round() as u8);
        out.push((g * 255.0).round() as u8);
        out.push((b * 255.0).round() as u8);
        out.push(255);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_and_defocus_work() {
        let norm = normalize_depth(&[10.0, 20.0, 30.0]);
        assert!((norm[0] - 0.0).abs() < 1e-4);
        assert!((norm[1] - 0.5).abs() < 1e-4);
        assert!((norm[2] - 1.0).abs() < 1e-4);
        let radii = compute_defocus_radii(&norm, 0.5, 0.05, 16.0);
        assert_eq!(radii[1], 0.0);
        assert!(radii[0] > 0.0 && radii[2] > 0.0);
        assert_eq!(depth_to_rgba8(&norm).len(), 12);
    }
}
