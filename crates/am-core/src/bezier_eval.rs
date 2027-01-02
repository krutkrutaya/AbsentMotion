//! Analytical Bernstein / Bezier evaluation helpers for 1D, 2D, and 3D curves.

#[inline]
pub fn lerp_f32(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline]
pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let span = edge1 - edge0;
    if !span.is_finite() || span.abs() <= 1e-6 {
        return 0.0;
    }
    let t = ((x - edge0) / span).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
pub fn smootherstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let span = edge1 - edge0;
    if !span.is_finite() || span.abs() <= 1e-6 {
        return 0.0;
    }
    let t = ((x - edge0) / span).clamp(0.0, 1.0);
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// Evaluates a 1D cubic Bezier curve at `t` in `[0.0, 1.0]`.
#[inline]
pub fn cubic_1d(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
    let u = t.clamp(0.0, 1.0);
    let inv = 1.0 - u;
    inv * inv * inv * p0 + 3.0 * inv * inv * u * p1 + 3.0 * inv * u * u * p2 + u * u * u * p3
}

/// Evaluates a 1D Catmull-Rom spline segment between `p1` and `p2`.
#[inline]
pub fn catmull_rom_1d(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
    let u = t.clamp(0.0, 1.0);
    let u2 = u * u;
    let u3 = u2 * u;
    0.5 * ((2.0 * p1)
        + (-p0 + p2) * u
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * u2
        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * u3)
}

/// Solves CSS cubic-bezier(x1, y1, x2, y2) timing function for normalized time `x`.
pub fn solve_css_bezier(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
    let target = x.clamp(0.0, 1.0);
    let cx1 = x1.clamp(0.0, 1.0);
    let cx2 = x2.clamp(0.0, 1.0);
    let mut lo = 0.0f32;
    let mut hi = 1.0f32;
    for _ in 0..16 {
        let mid = (lo + hi) * 0.5;
        let est = cubic_1d(0.0, cx1, cx2, 1.0, mid);
        if est < target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    cubic_1d(0.0, y1, y2, 1.0, (lo + hi) * 0.5)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bezier_and_smoothstep_hit_bounds() {
        assert_eq!(smoothstep(0.0, 1.0, -0.5), 0.0);
        assert_eq!(smoothstep(0.0, 1.0, 1.5), 1.0);
        assert!((smootherstep(0.0, 1.0, 0.5) - 0.5).abs() < 1e-4);
        assert!((solve_css_bezier(0.0, 0.0, 1.0, 1.0, 0.3) - 0.3).abs() < 1e-3);
        assert!((catmull_rom_1d(0.0, 10.0, 20.0, 30.0, 0.5) - 15.0).abs() < 1e-3);
    }
}
