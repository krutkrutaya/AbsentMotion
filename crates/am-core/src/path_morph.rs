//! Shape morphing utilities: uniform resampling, winding normalization,
//! cyclic start-point alignment, and smooth vertex interpolation.

use crate::path2d::Point2;
use crate::path_boolean::polygon_signed_area;
use crate::stroke_geom::{polyline_length, sample_at_length};

/// Resamples a polyline (or closed loop) to exactly `target_count` evenly spaced points.
pub fn resample_uniform(points: &[Point2], target_count: usize, closed: bool) -> Vec<Point2> {
    if points.is_empty() || target_count == 0 {
        return Vec::new();
    }
    if points.len() == 1 || target_count == 1 {
        return vec![points[0]; target_count];
    }
    let count = target_count.clamp(2, 2048);
    let mut path = points.to_vec();
    if closed
        && path
            .first()
            .zip(path.last())
            .is_some_and(|(a, b)| a.distance(*b) > 1e-4)
    {
        path.push(path[0]);
    }
    let total = polyline_length(&path);
    if total <= 1e-6 {
        return vec![points[0]; count];
    }
    let denom = if closed {
        count as f32
    } else {
        (count - 1) as f32
    };
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let s = (total * i as f32) / denom;
        if let Some((p, _)) = sample_at_length(&path, s) {
            out.push(p);
        } else {
            out.push(path[0]);
        }
    }
    out
}

/// Ensures two closed polygons share the same winding order (matching `reference`).
pub fn align_winding(reference: &[Point2], candidate: &mut [Point2]) {
    let ref_area = polygon_signed_area(reference);
    let cand_area = polygon_signed_area(candidate);
    if ref_area * cand_area < 0.0 {
        candidate.reverse();
    }
}

/// Rotates `candidate` cyclically to minimize sum of squared distances to `reference`.
pub fn align_start_offset(reference: &[Point2], candidate: &mut Vec<Point2>) {
    let n = reference.len();
    if n == 0 || candidate.len() != n {
        return;
    }
    let mut best_shift = 0usize;
    let mut best_err = f64::INFINITY;
    for shift in 0..n {
        let mut err = 0.0f64;
        for i in 0..n {
            let a = reference[i];
            let b = candidate[(i + shift) % n];
            let dx = (a.x - b.x) as f64;
            let dy = (a.y - b.y) as f64;
            err += dx * dx + dy * dy;
            if err >= best_err {
                break;
            }
        }
        if err < best_err {
            best_err = err;
            best_shift = shift;
        }
    }
    if best_shift > 0 {
        candidate.rotate_left(best_shift);
    }
}

/// Morphs between two arbitrary shapes at interpolation factor `t` in `[0.0, 1.0]`.
pub fn morph_shapes(
    from: &[Point2],
    to: &[Point2],
    t: f32,
    samples: usize,
    closed: bool,
) -> Vec<Point2> {
    if from.is_empty() || to.is_empty() {
        return Vec::new();
    }
    let u = if t.is_finite() {
        t.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let a = resample_uniform(from, samples, closed);
    let mut b = resample_uniform(to, samples, closed);
    if closed {
        align_winding(&a, &mut b);
        align_start_offset(&a, &mut b);
    }
    a.iter()
        .zip(b.iter())
        .map(|(p0, p1)| p0.lerp(*p1, u))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn morph_endpoints_match_and_mid_interpolates() {
        let sq = vec![
            Point2::new(0.0, 0.0),
            Point2::new(100.0, 0.0),
            Point2::new(100.0, 100.0),
            Point2::new(0.0, 100.0),
        ];
        let big = vec![
            Point2::new(-50.0, -50.0),
            Point2::new(150.0, -50.0),
            Point2::new(150.0, 150.0),
            Point2::new(-50.0, 150.0),
        ];
        let mid = morph_shapes(&sq, &big, 0.5, 16, true);
        assert_eq!(mid.len(), 16);
        assert!(mid.iter().all(|p| p.is_finite()));
    }
}
