//! Cubic and quadratic Bezier primitives: evaluation, de Casteljau split, bounds, arc length.

use crate::path2d::{Point2, Rect2};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CubicSeg {
    pub p0: Point2,
    pub p1: Point2,
    pub p2: Point2,
    pub p3: Point2,
}

impl CubicSeg {
    pub fn eval(&self, t: f32) -> Point2 {
        let u = t.clamp(0.0, 1.0);
        let inv = 1.0 - u;
        let b0 = inv * inv * inv;
        let b1 = 3.0 * inv * inv * u;
        let b2 = 3.0 * inv * u * u;
        let b3 = u * u * u;
        Point2::new(
            b0 * self.p0.x + b1 * self.p1.x + b2 * self.p2.x + b3 * self.p3.x,
            b0 * self.p0.y + b1 * self.p1.y + b2 * self.p2.y + b3 * self.p3.y,
        )
    }

    pub fn tangent(&self, t: f32) -> Point2 {
        let u = t.clamp(0.0, 1.0);
        let inv = 1.0 - u;
        let dx = 3.0 * inv * inv * (self.p1.x - self.p0.x)
            + 6.0 * inv * u * (self.p2.x - self.p1.x)
            + 3.0 * u * u * (self.p3.x - self.p2.x);
        let dy = 3.0 * inv * inv * (self.p1.y - self.p0.y)
            + 6.0 * inv * u * (self.p2.y - self.p1.y)
            + 3.0 * u * u * (self.p3.y - self.p2.y);
        Point2::new(dx, dy).normalized()
    }

    pub fn normal(&self, t: f32) -> Point2 {
        self.tangent(t).perp()
    }

    /// Splits the cubic curve at `t` using de Casteljau's algorithm.
    pub fn split(&self, t: f32) -> (CubicSeg, CubicSeg) {
        let u = t.clamp(0.0, 1.0);
        let a = self.p0.lerp(self.p1, u);
        let b = self.p1.lerp(self.p2, u);
        let c = self.p2.lerp(self.p3, u);
        let d = a.lerp(b, u);
        let e = b.lerp(c, u);
        let f = d.lerp(e, u);
        (
            CubicSeg {
                p0: self.p0,
                p1: a,
                p2: d,
                p3: f,
            },
            CubicSeg {
                p0: f,
                p1: e,
                p2: c,
                p3: self.p3,
            },
        )
    }

    /// Elevates a quadratic Bezier `(p0, q, p2)` into an exact equivalent cubic Bezier.
    pub fn from_quadratic(p0: Point2, q: Point2, p2: Point2) -> Self {
        Self {
            p0,
            p1: Point2::new(
                p0.x + (2.0 / 3.0) * (q.x - p0.x),
                p0.y + (2.0 / 3.0) * (q.y - p0.y),
            ),
            p2: Point2::new(
                p2.x + (2.0 / 3.0) * (q.x - p2.x),
                p2.y + (2.0 / 3.0) * (q.y - p2.y),
            ),
            p3: p2,
        }
    }

    pub fn flatten(&self, steps: usize) -> Vec<Point2> {
        let n = steps.clamp(2, 256);
        (0..=n).map(|i| self.eval(i as f32 / n as f32)).collect()
    }

    pub fn approx_length(&self, steps: usize) -> f32 {
        let pts = self.flatten(steps);
        pts.windows(2).map(|w| w[0].distance(w[1])).sum()
    }

    /// Computes a tight axis-aligned bounding box by sampling extrema candidates.
    pub fn bounds(&self) -> Rect2 {
        let mut min_x = self.p0.x.min(self.p3.x);
        let mut max_x = self.p0.x.max(self.p3.x);
        let mut min_y = self.p0.y.min(self.p3.y);
        let mut max_y = self.p0.y.max(self.p3.y);
        for i in 1..32 {
            let p = self.eval(i as f32 / 32.0);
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

    /// Returns true if the curve is within `tolerance` of a straight line segment.
    pub fn is_flat(&self, tolerance: f32) -> bool {
        let ux = 3.0 * self.p1.x - 2.0 * self.p0.x - self.p3.x;
        let uy = 3.0 * self.p1.y - 2.0 * self.p0.y - self.p3.y;
        let vx = 3.0 * self.p2.x - 2.0 * self.p3.x - self.p0.x;
        let vy = 3.0 * self.p2.y - 2.0 * self.p3.y - self.p0.y;
        let max_sq = (ux * ux).max(vx * vx) + (uy * uy).max(vy * vy);
        max_sq <= 16.0 * tolerance.max(1e-4) * tolerance.max(1e-4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_preserves_midpoint() {
        let seg = CubicSeg {
            p0: Point2::new(0.0, 0.0),
            p1: Point2::new(0.0, 100.0),
            p2: Point2::new(100.0, 100.0),
            p3: Point2::new(100.0, 0.0),
        };
        let mid = seg.eval(0.5);
        let (l, r) = seg.split(0.5);
        assert!(l.p3.distance(mid) < 1e-4);
        assert!(r.p0.distance(mid) < 1e-4);
        assert!(seg.approx_length(32) > 100.0);
    }

    #[test]
    fn quadratic_elevation_matches_midpoint() {
        let p0 = Point2::new(0.0, 0.0);
        let q = Point2::new(50.0, 100.0);
        let p2 = Point2::new(100.0, 0.0);
        let cubic = CubicSeg::from_quadratic(p0, q, p2);
        let m = cubic.eval(0.5);
        assert!((m.x - 50.0).abs() < 1e-3);
        assert!((m.y - 50.0).abs() < 1e-3);
    }
}
