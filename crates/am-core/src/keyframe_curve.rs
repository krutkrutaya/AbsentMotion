//! Spline curve evaluation (Catmull-Rom, cubic Hermite, monotone cubic),
//! tangent handle modes, and Ramer-Douglas-Peucker keyframe simplification.

use crate::path2d::Point2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TangentMode {
    #[default]
    Auto,
    Linear,
    Flat,
    Step,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurveKey {
    pub t: f32,
    pub value: f32,
    pub in_tangent: f32,
    pub out_tangent: f32,
    pub mode: TangentMode,
}

impl CurveKey {
    pub fn linear(t: f32, value: f32) -> Self {
        Self {
            t,
            value,
            in_tangent: 0.0,
            out_tangent: 0.0,
            mode: TangentMode::Linear,
        }
    }

    pub fn smooth(t: f32, value: f32) -> Self {
        Self {
            t,
            value,
            in_tangent: 0.0,
            out_tangent: 0.0,
            mode: TangentMode::Auto,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnimCurve {
    keys: Vec<CurveKey>,
}

impl AnimCurve {
    pub fn new(mut keys: Vec<CurveKey>) -> Self {
        keys.retain(|k| k.t.is_finite() && k.value.is_finite());
        keys.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(std::cmp::Ordering::Equal));
        let mut curve = Self { keys };
        curve.recompute_auto_tangents();
        curve
    }

    pub fn keys(&self) -> &[CurveKey] {
        &self.keys
    }

    pub fn insert(&mut self, key: CurveKey) {
        if !key.t.is_finite() || !key.value.is_finite() {
            return;
        }
        if let Some(existing) = self.keys.iter_mut().find(|k| (k.t - key.t).abs() < 1e-4) {
            *existing = key;
        } else {
            self.keys.push(key);
            self.keys
                .sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(std::cmp::Ordering::Equal));
        }
        self.recompute_auto_tangents();
    }

    pub fn recompute_auto_tangents(&mut self) {
        let n = self.keys.len();
        if n < 2 {
            return;
        }
        for i in 0..n {
            let mode = self.keys[i].mode;
            if mode == TangentMode::Custom || mode == TangentMode::Step {
                continue;
            }
            let slope = match mode {
                TangentMode::Flat => 0.0,
                TangentMode::Linear => {
                    if i + 1 < n {
                        secant(&self.keys[i], &self.keys[i + 1])
                    } else {
                        secant(&self.keys[i - 1], &self.keys[i])
                    }
                }
                TangentMode::Auto => {
                    if i == 0 {
                        secant(&self.keys[0], &self.keys[1])
                    } else if i + 1 == n {
                        secant(&self.keys[n - 2], &self.keys[n - 1])
                    } else {
                        // Fritsch-Carlson monotone slope to avoid overshoot.
                        let m0 = secant(&self.keys[i - 1], &self.keys[i]);
                        let m1 = secant(&self.keys[i], &self.keys[i + 1]);
                        if m0 * m1 <= 0.0 {
                            0.0
                        } else {
                            (m0 + m1) * 0.5
                        }
                    }
                }
                TangentMode::Custom | TangentMode::Step => 0.0,
            };
            self.keys[i].in_tangent = slope;
            self.keys[i].out_tangent = slope;
        }
    }

    pub fn evaluate(&self, t: f32) -> f32 {
        let n = self.keys.len();
        if n == 0 || !t.is_finite() {
            return 0.0;
        }
        if t <= self.keys[0].t {
            return self.keys[0].value;
        }
        if t >= self.keys[n - 1].t {
            return self.keys[n - 1].value;
        }
        for pair in self.keys.windows(2) {
            let a = &pair[0];
            let b = &pair[1];
            if t >= a.t && t <= b.t {
                if a.mode == TangentMode::Step {
                    return a.value;
                }
                let dt = (b.t - a.t).max(1e-6);
                let u = ((t - a.t) / dt).clamp(0.0, 1.0);
                if a.mode == TangentMode::Linear && b.mode == TangentMode::Linear {
                    return a.value + (b.value - a.value) * u;
                }
                let u2 = u * u;
                let u3 = u2 * u;
                let h00 = 2.0 * u3 - 3.0 * u2 + 1.0;
                let h10 = u3 - 2.0 * u2 + u;
                let h01 = -2.0 * u3 + 3.0 * u2;
                let h11 = u3 - u2;
                return h00 * a.value
                    + h10 * dt * a.out_tangent
                    + h01 * b.value
                    + h11 * dt * b.in_tangent;
            }
        }
        self.keys[n - 1].value
    }

    /// Evaluates the approximate derivative `d(value)/dt` via central difference.
    pub fn velocity(&self, t: f32) -> f32 {
        let eps = 1e-3;
        (self.evaluate(t + eps) - self.evaluate(t - eps)) / (2.0 * eps)
    }
}

fn secant(a: &CurveKey, b: &CurveKey) -> f32 {
    let dt = b.t - a.t;
    if dt.abs() <= 1e-6 {
        0.0
    } else {
        (b.value - a.value) / dt
    }
}

/// Ramer-Douglas-Peucker simplification for 2D motion paths or baked keyframe tracks.
pub fn simplify_rdp(points: &[Point2], epsilon: f32) -> Vec<Point2> {
    if points.len() <= 2 || !epsilon.is_finite() || epsilon <= 0.0 {
        return points.to_vec();
    }
    let mut keep = vec![false; points.len()];
    keep[0] = true;
    keep[points.len() - 1] = true;
    let mut stack = vec![(0usize, points.len() - 1)];

    while let Some((start, end)) = stack.pop() {
        if end <= start + 1 {
            continue;
        }
        let a = points[start];
        let b = points[end];
        let mut best_dist = -1.0f32;
        let mut best_idx = start;
        for (i, &p) in points.iter().enumerate().take(end).skip(start + 1) {
            let d = point_line_dist(p, a, b);
            if d > best_dist {
                best_dist = d;
                best_idx = i;
            }
        }
        if best_dist > epsilon {
            keep[best_idx] = true;
            stack.push((start, best_idx));
            stack.push((best_idx, end));
        }
    }

    points
        .iter()
        .zip(keep.iter())
        .filter_map(|(&p, &k)| if k { Some(p) } else { None })
        .collect()
}

fn point_line_dist(p: Point2, a: Point2, b: Point2) -> f32 {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let len = (dx * dx + dy * dy).sqrt();
    if len <= 1e-6 {
        return p.distance(a);
    }
    ((dy * p.x - dx * p.y + b.x * a.y - b.y * a.x).abs()) / len
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smooth_curve_interpolates_without_overshoot() {
        let curve = AnimCurve::new(vec![
            CurveKey::smooth(0.0, 0.0),
            CurveKey::smooth(1.0, 100.0),
            CurveKey::smooth(2.0, 100.0),
        ]);
        let mid = curve.evaluate(0.5);
        assert!(mid > 20.0 && mid < 80.0);
        let plateau = curve.evaluate(1.5);
        assert!((plateau - 100.0).abs() < 1e-2);
    }

    #[test]
    fn rdp_removes_collinear_points() {
        let pts = vec![
            Point2::new(0.0, 0.0),
            Point2::new(10.0, 0.01),
            Point2::new(20.0, 0.0),
            Point2::new(30.0, 15.0),
            Point2::new(40.0, 0.0),
        ];
        let simp = simplify_rdp(&pts, 0.5);
        assert_eq!(simp.len(), 4);
    }
}
