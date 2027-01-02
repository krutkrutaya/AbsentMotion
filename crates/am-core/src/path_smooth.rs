//! Vector path winding, perimeter, resampling, and smooth Chaikin corner-cutting helpers.

use crate::path2d::Point2;

/// Computes the total perimeter of a polyline (closed if `closed == true`).
pub fn polyline_perimeter(pts: &[Point2], closed: bool) -> f32 {
    if pts.len() < 2 {
        return 0.0;
    }
    let mut sum: f32 = pts.windows(2).map(|w| w[0].distance(w[1])).sum();
    if closed {
        sum += pts[pts.len() - 1].distance(pts[0]);
    }
    sum
}

/// Applies one or more Chaikin corner-cutting smoothing iterations to a polyline.
pub fn chaikin_smooth(points: &[Point2], iterations: usize, closed: bool) -> Vec<Point2> {
    if points.len() < 3 || iterations == 0 {
        return points.to_vec();
    }
    let mut cur = points.to_vec();
    for _ in 0..iterations.clamp(1, 5) {
        if cur.len() > 2048 {
            break;
        }
        let mut next = Vec::with_capacity(cur.len() * 2);
        if !closed {
            next.push(cur[0]);
        }
        let seg_count = if closed { cur.len() } else { cur.len() - 1 };
        for i in 0..seg_count {
            let a = cur[i];
            let b = cur[(i + 1) % cur.len()];
            next.push(a.lerp(b, 0.25));
            next.push(a.lerp(b, 0.75));
        }
        if !closed {
            next.push(*cur.last().unwrap_or(&cur[0]));
        }
        cur = next;
    }
    cur
}

/// Reverses vertex order for a polyline/polygon.
pub fn reverse_polyline(points: &[Point2]) -> Vec<Point2> {
    let mut out = points.to_vec();
    out.reverse();
    out
}

/// Offsets every vertex of a polyline by `(dx, dy)`.
pub fn translate_polyline(points: &[Point2], dx: f32, dy: f32) -> Vec<Point2> {
    points
        .iter()
        .map(|p| Point2::new(p.x + dx, p.y + dy))
        .collect()
}

/// Scales every vertex of a polyline around `pivot` by `(sx, sy)`.
pub fn scale_polyline(points: &[Point2], pivot: Point2, sx: f32, sy: f32) -> Vec<Point2> {
    points
        .iter()
        .map(|p| {
            Point2::new(
                pivot.x + (p.x - pivot.x) * sx,
                pivot.y + (p.y - pivot.y) * sy,
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaikin_subdivides_and_perimeter_matches() {
        let sq = vec![
            Point2::new(0.0, 0.0),
            Point2::new(10.0, 0.0),
            Point2::new(10.0, 10.0),
            Point2::new(0.0, 10.0),
        ];
        assert!((polyline_perimeter(&sq, true) - 40.0).abs() < 1e-4);
        let smooth = chaikin_smooth(&sq, 1, true);
        assert_eq!(smooth.len(), 8);
    }
}
