//! Segment and polygon clipping algorithms: Liang-Barsky and Sutherland-Hodgman.

use crate::path2d::{Point2, Rect2};

/// Clips a line segment `(a, b)` against an axis-aligned rectangle via Liang-Barsky.
pub fn clip_segment_rect(a: Point2, b: Point2, rect: Rect2) -> Option<(Point2, Point2)> {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let mut t0 = 0.0f32;
    let mut t1 = 1.0f32;

    let checks = [
        (-dx, a.x - rect.min_x),
        (dx, rect.max_x - a.x),
        (-dy, a.y - rect.min_y),
        (dy, rect.max_y - a.y),
    ];
    for (p, q) in checks {
        if p.abs() <= 1e-6 {
            if q < 0.0 {
                return None;
            }
        } else {
            let r = q / p;
            if p < 0.0 {
                if r > t1 {
                    return None;
                }
                if r > t0 {
                    t0 = r;
                }
            } else {
                if r < t0 {
                    return None;
                }
                if r < t1 {
                    t1 = r;
                }
            }
        }
    }
    Some((
        Point2::new(a.x + t0 * dx, a.y + t0 * dy),
        Point2::new(a.x + t1 * dx, a.y + t1 * dy),
    ))
}

/// Clips a polygon against an axis-aligned rectangle using Sutherland-Hodgman.
pub fn clip_polygon_rect(poly: &[Point2], rect: Rect2) -> Vec<Point2> {
    let mut output = poly.to_vec();
    let clip_edge = |pts: Vec<Point2>,
                     inside: &dyn Fn(Point2) -> bool,
                     intersect: &dyn Fn(Point2, Point2) -> Point2|
     -> Vec<Point2> {
        if pts.is_empty() {
            return Vec::new();
        }
        let mut res = Vec::with_capacity(pts.len() + 2);
        let mut prev = *pts.last().unwrap_or(&pts[0]);
        let mut prev_in = inside(prev);
        for &cur in &pts {
            let cur_in = inside(cur);
            if cur_in {
                if !prev_in {
                    res.push(intersect(prev, cur));
                }
                res.push(cur);
            } else if prev_in {
                res.push(intersect(prev, cur));
            }
            prev = cur;
            prev_in = cur_in;
        }
        res
    };

    output = clip_edge(output, &|p| p.x >= rect.min_x, &|a, b| {
        lerp_x(a, b, rect.min_x)
    });
    output = clip_edge(output, &|p| p.x <= rect.max_x, &|a, b| {
        lerp_x(a, b, rect.max_x)
    });
    output = clip_edge(output, &|p| p.y >= rect.min_y, &|a, b| {
        lerp_y(a, b, rect.min_y)
    });
    output = clip_edge(output, &|p| p.y <= rect.max_y, &|a, b| {
        lerp_y(a, b, rect.max_y)
    });
    output
}

fn lerp_x(a: Point2, b: Point2, x: f32) -> Point2 {
    let dx = b.x - a.x;
    let t = if dx.abs() <= 1e-6 {
        0.0
    } else {
        ((x - a.x) / dx).clamp(0.0, 1.0)
    };
    Point2::new(x, a.y + (b.y - a.y) * t)
}

fn lerp_y(a: Point2, b: Point2, y: f32) -> Point2 {
    let dy = b.y - a.y;
    let t = if dy.abs() <= 1e-6 {
        0.0
    } else {
        ((y - a.y) / dy).clamp(0.0, 1.0)
    };
    Point2::new(a.x + (b.x - a.x) * t, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clips_segment_and_polygon_to_box() {
        let r = Rect2 {
            min_x: 10.0,
            min_y: 10.0,
            max_x: 90.0,
            max_y: 90.0,
        };
        let (p0, p1) =
            clip_segment_rect(Point2::new(0.0, 50.0), Point2::new(100.0, 50.0), r).unwrap();
        assert!((p0.x - 10.0).abs() < 1e-3 && (p1.x - 90.0).abs() < 1e-3);
        let sq = vec![
            Point2::new(0.0, 0.0),
            Point2::new(100.0, 0.0),
            Point2::new(100.0, 100.0),
            Point2::new(0.0, 100.0),
        ];
        let clipped = clip_polygon_rect(&sq, r);
        assert_eq!(clipped.len(), 4);
    }
}
