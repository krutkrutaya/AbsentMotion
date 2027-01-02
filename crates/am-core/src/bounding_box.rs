//! 2D oriented bounding boxes (OBB), AABB helpers, and Separating Axis Theorem (SAT) overlap.

use crate::path2d::{Point2, Rect2};

/// 2D oriented bounding box centered at `center` with half-extents and rotation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Obb2D {
    pub center: Point2,
    pub half_w: f32,
    pub half_h: f32,
    pub angle_rad: f32,
}

impl Obb2D {
    pub fn from_aabb(r: Rect2) -> Self {
        Self {
            center: Point2::new((r.min_x + r.max_x) * 0.5, (r.min_y + r.max_y) * 0.5),
            half_w: ((r.max_x - r.min_x) * 0.5).max(0.0),
            half_h: ((r.max_y - r.min_y) * 0.5).max(0.0),
            angle_rad: 0.0,
        }
    }

    pub fn corners(&self) -> [Point2; 4] {
        let (s, c) = self.angle_rad.sin_cos();
        let ux = c * self.half_w;
        let uy = s * self.half_w;
        let vx = -s * self.half_h;
        let vy = c * self.half_h;
        [
            Point2::new(self.center.x - ux - vx, self.center.y - uy - vy),
            Point2::new(self.center.x + ux - vx, self.center.y + uy - vy),
            Point2::new(self.center.x + ux + vx, self.center.y + uy + vy),
            Point2::new(self.center.x - ux + vx, self.center.y - uy + vy),
        ]
    }

    pub fn bounding_aabb(&self) -> Rect2 {
        let cs = self.corners();
        let mut min_x = cs[0].x;
        let mut max_x = cs[0].x;
        let mut min_y = cs[0].y;
        let mut max_y = cs[0].y;
        for p in cs.iter().skip(1) {
            min_x = min_x.min(p.x);
            max_x = max_x.max(p.x);
            min_y = min_y.min(p.y);
            max_y = max_y.max(p.y);
        }
        Rect2 {
            min_x,
            min_y,
            max_x,
            max_y,
        }
    }

    pub fn contains_point(&self, p: Point2) -> bool {
        let dx = p.x - self.center.x;
        let dy = p.y - self.center.y;
        let (s, c) = self.angle_rad.sin_cos();
        let lx = dx * c + dy * s;
        let ly = -dx * s + dy * c;
        lx.abs() <= self.half_w && ly.abs() <= self.half_h
    }

    /// Exact overlap test between two 2D oriented bounding boxes via SAT.
    pub fn overlaps(&self, other: &Self) -> bool {
        let ca = self.corners();
        let cb = other.corners();
        let axes = [
            edge_axis(ca[0], ca[1]),
            edge_axis(ca[1], ca[2]),
            edge_axis(cb[0], cb[1]),
            edge_axis(cb[1], cb[2]),
        ];
        for axis in axes {
            let (a0, a1) = project_poly(&ca, axis);
            let (b0, b1) = project_poly(&cb, axis);
            if a1 < b0 || b1 < a0 {
                return false;
            }
        }
        true
    }
}

fn edge_axis(a: Point2, b: Point2) -> Point2 {
    Point2::new(b.x - a.x, b.y - a.y).perp().normalized()
}

fn project_poly(pts: &[Point2; 4], axis: Point2) -> (f32, f32) {
    let mut lo = pts[0].dot(axis);
    let mut hi = lo;
    for p in pts.iter().skip(1) {
        let v = p.dot(axis);
        lo = lo.min(v);
        hi = hi.max(v);
    }
    (lo, hi)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn obb_overlap_and_contains() {
        let a = Obb2D {
            center: Point2::new(0.0, 0.0),
            half_w: 20.0,
            half_h: 10.0,
            angle_rad: 0.0,
        };
        let b = Obb2D {
            center: Point2::new(25.0, 0.0),
            half_w: 15.0,
            half_h: 15.0,
            angle_rad: 0.5,
        };
        let c = Obb2D {
            center: Point2::new(100.0, 0.0),
            half_w: 10.0,
            half_h: 10.0,
            angle_rad: 0.0,
        };
        assert!(a.contains_point(Point2::new(10.0, 5.0)));
        assert!(a.overlaps(&b));
        assert!(!a.overlaps(&c));
    }
}
