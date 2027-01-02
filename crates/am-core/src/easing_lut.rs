//! Precomputed easing lookup tables and cubic-bezier solvers for fast keyframe evaluation.

/// A sampled easing curve stored in uniform bins over `[0, 1]`.
#[derive(Clone, Debug, PartialEq)]
pub struct EasingLut {
    samples: Vec<f32>,
}

impl EasingLut {
    /// Sample an arbitrary easing function into `resolution` bins (minimum 2).
    pub fn from_fn<F: Fn(f32) -> f32>(resolution: usize, f: F) -> Self {
        let n = resolution.clamp(2, 4096);
        let denom = (n - 1) as f32;
        let samples = (0..n)
            .map(|i| {
                let v = f(i as f32 / denom);
                if v.is_finite() {
                    v
                } else {
                    i as f32 / denom
                }
            })
            .collect();
        Self { samples }
    }

    /// Build a LUT for a CSS cubic-bezier curve `(x1, y1, x2, y2)`.
    pub fn from_cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, resolution: usize) -> Self {
        let cx1 = x1.clamp(0.0, 1.0);
        let cx2 = x2.clamp(0.0, 1.0);
        Self::from_fn(resolution, |x| solve_cubic_bezier_y(x, cx1, y1, cx2, y2))
    }

    /// Linearly interpolate the LUT at `u in [0, 1]`.
    pub fn sample(&self, u: f32) -> f32 {
        if self.samples.is_empty() {
            return u.clamp(0.0, 1.0);
        }
        if !u.is_finite() || u <= 0.0 {
            return self.samples[0];
        }
        if u >= 1.0 {
            return *self.samples.last().unwrap_or(&1.0);
        }
        let max_idx = self.samples.len() - 1;
        let scaled = u * max_idx as f32;
        let i0 = (scaled.floor() as usize).min(max_idx);
        let i1 = (i0 + 1).min(max_idx);
        let frac = scaled - i0 as f32;
        self.samples[i0] + (self.samples[i1] - self.samples[i0]) * frac
    }

    /// Return the reverse (time-mirrored and inverted) easing curve.
    pub fn reversed(&self) -> Self {
        let samples = self.samples.iter().rev().map(|v| 1.0 - *v).collect();
        Self { samples }
    }

    /// Compose two LUTs (`outer(inner(u))`).
    pub fn compose(&self, inner: &Self, resolution: usize) -> Self {
        Self::from_fn(resolution, |u| self.sample(inner.sample(u)))
    }

    /// Blend two LUTs linearly by weight `w in [0, 1]`.
    pub fn blend(&self, other: &Self, weight: f32, resolution: usize) -> Self {
        let w = weight.clamp(0.0, 1.0);
        Self::from_fn(resolution, |u| {
            let a = self.sample(u);
            let b = other.sample(u);
            a + (b - a) * w
        })
    }

    pub fn len(&self) -> usize {
        self.samples.len()
    }

    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }
}

/// Evaluate 1D cubic Bezier with endpoints 0 and 1 at parameter `t`.
#[inline]
pub fn bezier_1d(t: f32, p1: f32, p2: f32) -> f32 {
    let mt = 1.0 - t;
    3.0 * mt * mt * t * p1 + 3.0 * mt * t * t * p2 + t * t * t
}

/// Derivative of 1D cubic Bezier with endpoints 0 and 1 at parameter `t`.
#[inline]
pub fn bezier_1d_deriv(t: f32, p1: f32, p2: f32) -> f32 {
    let mt = 1.0 - t;
    3.0 * mt * mt * p1 + 6.0 * mt * t * (p2 - p1) + 3.0 * t * t * (1.0 - p2)
}

/// Solve `x(t) = target_x` using Newton-Raphson with bisection fallback, returning `y(t)`.
pub fn solve_cubic_bezier_y(target_x: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    if !target_x.is_finite() || target_x <= 0.0 {
        return 0.0;
    }
    if target_x >= 1.0 {
        return 1.0;
    }
    let mut t = target_x;
    let mut lo = 0.0f32;
    let mut hi = 1.0f32;
    for _ in 0..8 {
        let x = bezier_1d(t, x1, x2) - target_x;
        if x.abs() < 1e-6 {
            return bezier_1d(t, y1, y2);
        }
        if x < 0.0 {
            lo = t;
        } else {
            hi = t;
        }
        let d = bezier_1d_deriv(t, x1, x2);
        if d.abs() < 1e-6 {
            break;
        }
        let next = t - x / d;
        t = if next > lo && next < hi {
            next
        } else {
            0.5 * (lo + hi)
        };
    }
    for _ in 0..16 {
        let mid = 0.5 * (lo + hi);
        let x = bezier_1d(mid, x1, x2);
        if (x - target_x).abs() < 1e-6 {
            return bezier_1d(mid, y1, y2);
        }
        if x < target_x {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    bezier_1d(0.5 * (lo + hi), y1, y2)
}

/// Stepped easing holding `steps` discrete levels.
pub fn steps_easing(u: f32, steps: u32, jump_start: bool) -> f32 {
    if !u.is_finite() || steps == 0 {
        return u.clamp(0.0, 1.0);
    }
    let c = u.clamp(0.0, 1.0);
    let s = steps as f32;
    if jump_start {
        ((c * s).ceil() / s).clamp(0.0, 1.0)
    } else {
        ((c * s).floor() / s).clamp(0.0, 1.0)
    }
}

/// Elastic ease-out curve.
pub fn elastic_out(u: f32, amplitude: f32, period: f32) -> f32 {
    if !u.is_finite() || u <= 0.0 {
        return 0.0;
    }
    if u >= 1.0 {
        return 1.0;
    }
    let a = amplitude.max(1.0);
    let p = period.max(0.05);
    let s = p / std::f32::consts::TAU * (1.0 / a).asin();
    a * (2.0f32).powf(-10.0 * u) * ((u - s) * std::f32::consts::TAU / p).sin() + 1.0
}

/// Classic 4-bounce ease-out curve.
pub fn bounce_out(u: f32) -> f32 {
    let x = u.clamp(0.0, 1.0);
    let n1 = 7.5625f32;
    let d1 = 2.75f32;
    if x < 1.0 / d1 {
        n1 * x * x
    } else if x < 2.0 / d1 {
        let t = x - 1.5 / d1;
        n1 * t * t + 0.75
    } else if x < 2.5 / d1 {
        let t = x - 2.25 / d1;
        n1 * t * t + 0.9375
    } else {
        let t = x - 2.625 / d1;
        n1 * t * t + 0.984375
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cubic_bezier_matches_linear_and_ease_endpoints() {
        let lut = EasingLut::from_cubic_bezier(0.25, 0.1, 0.25, 1.0, 65);
        assert!((lut.sample(0.0) - 0.0).abs() < 1e-5);
        assert!((lut.sample(1.0) - 1.0).abs() < 1e-5);
        assert!(lut.sample(0.25) > 0.25);

        let linear = solve_cubic_bezier_y(0.37, 0.33, 0.33, 0.67, 0.67);
        assert!((linear - 0.37).abs() < 1e-3);
    }

    #[test]
    fn lut_reverse_and_bounce_work() {
        let quad = EasingLut::from_fn(33, |u| u * u);
        let rev = quad.reversed();
        assert!((rev.sample(0.5) - 0.75).abs() < 1e-3);
        assert!((bounce_out(0.0)).abs() < 1e-6);
        assert!((bounce_out(1.0) - 1.0).abs() < 1e-5);
        assert!((elastic_out(1.0, 1.0, 0.3) - 1.0).abs() < 1e-5);
    }
}
