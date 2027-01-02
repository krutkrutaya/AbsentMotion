//! Corner-aware polyline to cubic Bezier fitting (Catmull-Rom tangent synthesis).

use crate::path2d::Point2;
use crate::spline_path::CubicSeg;

/// Converts an ordered polyline into smooth C1-continuous cubic Bezier segments.
/// `tension` is typically `0.5` (standard Catmull-Rom); `0.0` produces sharp straight lines.
pub fn fit_polyline_to_cubics(points: &[Point2], tension: f32, closed: bool) -> Vec<CubicSeg> {
    let n = points.len();
    if n < 2 {
        return Vec::new();
    }
    let k = (tension.clamp(0.0, 1.5)) / 3.0;
    let seg_count = if closed { n } else { n - 1 };
    let mut out = Vec::with_capacity(seg_count);

    for i in 0..seg_count {
        let p0 = if i == 0 {
            if closed {
                points[n - 1]
            } else {
                points[0]
            }
        } else {
            points[i - 1]
        };
        let p1 = points[i];
        let p2 = points[(i + 1) % n];
        let p3 = if i + 2 >= n {
            if closed {
                points[(i + 2) % n]
            } else {
                points[n - 1]
            }
        } else {
            points[i + 2]
        };

        let c1 = Point2::new(p1.x + (p2.x - p0.x) * k, p1.y + (p2.y - p0.y) * k);
        let c2 = Point2::new(p2.x - (p3.x - p1.x) * k, p2.y - (p3.y - p1.y) * k);
        out.push(CubicSeg {
            p0: p1,
            p1: c1,
            p2: c2,
            p3: p2,
        });
    }
    out
}

/// Evaluates the maximum perpendicular chord error between a polyline and fitted cubics.
pub fn max_fit_error(points: &[Point2], segs: &[CubicSeg]) -> f32 {
    if points.is_empty() || segs.is_empty() {
        return 0.0;
    }
    let mut worst = 0.0f32;
    for (seg, pair) in segs.iter().zip(points.windows(2)) {
        let mid_curve = seg.eval(0.5);
        let mid_chord = pair[0].lerp(pair[1], 0.5);
        let d = mid_curve.distance(mid_chord);
        if d > worst {
            worst = d;
        }
    }
    worst
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fits_open_and_closed_polylines() {
        let pts = vec![
            Point2::new(0.0, 0.0),
            Point2::new(40.0, 20.0),
            Point2::new(80.0, 0.0),
            Point2::new(120.0, 20.0),
        ];
        let open = fit_polyline_to_cubics(&pts, 0.5, false);
        assert_eq!(open.len(), 3);
        let closed = fit_polyline_to_cubics(&pts, 0.5, true);
        assert_eq!(closed.len(), 4);
        assert!(max_fit_error(&pts, &open).is_finite());
    }
}
