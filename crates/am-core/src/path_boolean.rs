//! 2D polygon geometry: shoelace area, winding order, convex hull, point-in-polygon,
//! and segment-segment intersection.

use crate::path2d::Point2;

/// Computes the signed area of a closed polygon using the shoelace formula.
/// Positive for clockwise in screen space (`+Y` down).
pub fn polygon_signed_area(pts: &[Point2]) -> f32 {
    if pts.len() < 3 {
        return 0.0;
    }
    let mut sum = 0.0f64;
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        sum += (a.x as f64) * (b.y as f64) - (b.x as f64) * (a.y as f64);
    }
    (sum * 0.5) as f32
}

pub fn polygon_area(pts: &[Point2]) -> f32 {
    polygon_signed_area(pts).abs()
}

pub fn polygon_centroid(pts: &[Point2]) -> Option<Point2> {
    if pts.len() < 3 {
        return None;
    }
    let mut a2 = 0.0f64;
    let mut cx = 0.0f64;
    let mut cy = 0.0f64;
    for i in 0..pts.len() {
        let p0 = pts[i];
        let p1 = pts[(i + 1) % pts.len()];
        let cross = (p0.x as f64) * (p1.y as f64) - (p1.x as f64) * (p0.y as f64);
        a2 += cross;
        cx += (p0.x as f64 + p1.x as f64) * cross;
        cy += (p0.y as f64 + p1.y as f64) * cross;
    }
    if a2.abs() <= 1e-6 {
        return None;
    }
    Some(Point2::new(
        (cx / (3.0 * a2)) as f32,
        (cy / (3.0 * a2)) as f32,
    ))
}

/// Ray-casting point-in-polygon test (even-odd rule).
pub fn point_in_polygon(p: Point2, poly: &[Point2]) -> bool {
    if poly.len() < 3 || !p.is_finite() {
        return false;
    }
    let mut inside = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let pi = poly[i];
        let pj = poly[j];
        let intersects = ((pi.y > p.y) != (pj.y > p.y))
            && (p.x < (pj.x - pi.x) * (p.y - pi.y) / (pj.y - pi.y + 1e-12) + pi.x);
        if intersects {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Computes the 2D convex hull using Andrew's monotone chain algorithm.
pub fn convex_hull(points: &[Point2]) -> Vec<Point2> {
    let mut pts: Vec<Point2> = points.iter().copied().filter(|p| p.is_finite()).collect();
    if pts.len() <= 2 {
        return pts;
    }
    pts.sort_by(|a, b| {
        a.x.partial_cmp(&b.x)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.y.partial_cmp(&b.y).unwrap_or(std::cmp::Ordering::Equal))
    });
    pts.dedup_by(|a, b| (a.x - b.x).abs() < 1e-5 && (a.y - b.y).abs() < 1e-5);
    if pts.len() <= 2 {
        return pts;
    }
    let mut lower = Vec::with_capacity(pts.len());
    for &p in &pts {
        while lower.len() >= 2 && cross_o(lower[lower.len() - 2], lower[lower.len() - 1], p) <= 0.0
        {
            lower.pop();
        }
        lower.push(p);
    }
    let mut upper = Vec::with_capacity(pts.len());
    for &p in pts.iter().rev() {
        while upper.len() >= 2 && cross_o(upper[upper.len() - 2], upper[upper.len() - 1], p) <= 0.0
        {
            upper.pop();
        }
        upper.push(p);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

/// Computes the intersection point of segments `(a, b)` and `(c, d)` if they cross.
pub fn segment_intersection(a: Point2, b: Point2, c: Point2, d: Point2) -> Option<Point2> {
    let r = Point2::new(b.x - a.x, b.y - a.y);
    let s = Point2::new(d.x - c.x, d.y - c.y);
    let denom = r.cross(s);
    if !denom.is_finite() || denom.abs() <= 1e-6 {
        return None;
    }
    let qp = Point2::new(c.x - a.x, c.y - a.y);
    let t = qp.cross(s) / denom;
    let u = qp.cross(r) / denom;
    if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
        Some(Point2::new(a.x + r.x * t, a.y + r.y * t))
    } else {
        None
    }
}

fn cross_o(o: Point2, a: Point2, b: Point2) -> f32 {
    (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn square_area_centroid_and_hit_test() {
        let sq = vec![
            Point2::new(0.0, 0.0),
            Point2::new(10.0, 0.0),
            Point2::new(10.0, 10.0),
            Point2::new(0.0, 10.0),
        ];
        assert!((polygon_area(&sq) - 100.0).abs() < 1e-3);
        let c = polygon_centroid(&sq).unwrap();
        assert!((c.x - 5.0).abs() < 1e-3 && (c.y - 5.0).abs() < 1e-3);
        assert!(point_in_polygon(Point2::new(5.0, 5.0), &sq));
        assert!(!point_in_polygon(Point2::new(15.0, 5.0), &sq));
    }

    #[test]
    fn hull_and_segment_cross() {
        let pts = vec![
            Point2::new(0.0, 0.0),
            Point2::new(10.0, 0.0),
            Point2::new(5.0, 3.0),
            Point2::new(10.0, 10.0),
            Point2::new(0.0, 10.0),
        ];
        assert_eq!(convex_hull(&pts).len(), 4);
        let hit = segment_intersection(
            Point2::new(0.0, 0.0),
            Point2::new(10.0, 10.0),
            Point2::new(0.0, 10.0),
            Point2::new(10.0, 0.0),
        )
        .unwrap();
        assert!((hit.x - 5.0).abs() < 1e-3 && (hit.y - 5.0).abs() < 1e-3);
    }
}
