//! Adaptive recursive flattening for cubic and quadratic Bezier segments.

use crate::path2d::Point2;
use crate::spline_path::CubicSeg;

pub const MAX_FLATTEN_DEPTH: usize = 10;
pub const MAX_FLATTEN_POINTS: usize = 4_096;

/// Adaptively flattens a cubic Bezier curve into line segments within `tolerance` pixels.
pub fn flatten_cubic_adaptive(seg: CubicSeg, tolerance: f32) -> Vec<Point2> {
    let tol = if tolerance.is_finite() {
        tolerance.clamp(0.05, 50.0)
    } else {
        0.5
    };
    let mut out = vec![seg.p0];
    flatten_rec(seg, tol, 0, &mut out);
    out
}

fn flatten_rec(seg: CubicSeg, tol: f32, depth: usize, out: &mut Vec<Point2>) {
    if out.len() >= MAX_FLATTEN_POINTS {
        return;
    }
    if depth >= MAX_FLATTEN_DEPTH || seg.is_flat(tol) {
        out.push(seg.p3);
        return;
    }
    let (left, right) = seg.split(0.5);
    flatten_rec(left, tol, depth + 1, out);
    flatten_rec(right, tol, depth + 1, out);
}

/// Adaptively flattens a quadratic Bezier curve into line segments within `tolerance` pixels.
pub fn flatten_quad_adaptive(p0: Point2, q: Point2, p2: Point2, tolerance: f32) -> Vec<Point2> {
    flatten_cubic_adaptive(CubicSeg::from_quadratic(p0, q, p2), tolerance)
}

/// Computes total arc length of an adaptively flattened cubic Bezier curve.
pub fn cubic_arc_length(seg: CubicSeg, tolerance: f32) -> f32 {
    let pts = flatten_cubic_adaptive(seg, tolerance);
    pts.windows(2).map(|w| w[0].distance(w[1])).sum()
}

/// Approximates the shortest distance from point `p` to a cubic Bezier curve.
pub fn distance_to_cubic(p: Point2, seg: CubicSeg, tolerance: f32) -> f32 {
    let pts = flatten_cubic_adaptive(seg, tolerance);
    crate::stroke_geom::distance_to_polyline(p, &pts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn straight_cubic_flattens_to_two_points() {
        let seg = CubicSeg {
            p0: Point2::new(0.0, 0.0),
            p1: Point2::new(33.0, 0.0),
            p2: Point2::new(66.0, 0.0),
            p3: Point2::new(100.0, 0.0),
        };
        let pts = flatten_cubic_adaptive(seg, 0.5);
        assert_eq!(pts.len(), 2);
        assert!((cubic_arc_length(seg, 0.5) - 100.0).abs() < 1e-3);
    }

    #[test]
    fn curved_cubic_subdivides_and_hits() {
        let seg = CubicSeg {
            p0: Point2::new(0.0, 0.0),
            p1: Point2::new(0.0, 100.0),
            p2: Point2::new(100.0, 100.0),
            p3: Point2::new(100.0, 0.0),
        };
        let pts = flatten_cubic_adaptive(seg, 0.5);
        assert!(pts.len() > 8);
        assert!(distance_to_cubic(Point2::new(50.0, 75.0), seg, 0.5) < 1.0);
    }
}
