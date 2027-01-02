//! Keyframe interpolation helpers: linear, hold, smoothstep, cubic Hermite, and Catmull-Rom.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterpMode {
    Hold,
    Linear,
    SmoothStep,
    CatmullRom,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScalarKey {
    pub time_ms: i32,
    pub value: f32,
    pub mode: InterpMode,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec2Key {
    pub time_ms: i32,
    pub x: f32,
    pub y: f32,
    pub mode: InterpMode,
}

/// Evaluate a sorted slice of `ScalarKey`s at `time_ms`.
pub fn eval_scalar_keys(keys: &[ScalarKey], time_ms: i32) -> f32 {
    if keys.is_empty() {
        return 0.0;
    }
    if keys.len() == 1 || time_ms <= keys[0].time_ms {
        return keys[0].value;
    }
    let last = keys.len() - 1;
    if time_ms >= keys[last].time_ms {
        return keys[last].value;
    }
    let mut seg = 0usize;
    for i in 0..last {
        if time_ms >= keys[i].time_ms && time_ms <= keys[i + 1].time_ms {
            seg = i;
            break;
        }
    }
    let a = keys[seg];
    let b = keys[seg + 1];
    let span = (b.time_ms as f64 - a.time_ms as f64).max(1e-6);
    let u = ((time_ms as f64 - a.time_ms as f64) / span).clamp(0.0, 1.0) as f32;

    match a.mode {
        InterpMode::Hold => a.value,
        InterpMode::Linear => a.value + (b.value - a.value) * u,
        InterpMode::SmoothStep => {
            let s = u * u * (3.0 - 2.0 * u);
            a.value + (b.value - a.value) * s
        }
        InterpMode::CatmullRom => {
            let p0 = if seg > 0 {
                keys[seg - 1].value
            } else {
                a.value
            };
            let p3 = if seg + 2 <= last {
                keys[seg + 2].value
            } else {
                b.value
            };
            catmull_rom_1d(p0, a.value, b.value, p3, u)
        }
    }
}

/// Evaluate a sorted slice of `Vec2Key`s at `time_ms`.
pub fn eval_vec2_keys(keys: &[Vec2Key], time_ms: i32) -> (f32, f32) {
    if keys.is_empty() {
        return (0.0, 0.0);
    }
    if keys.len() == 1 || time_ms <= keys[0].time_ms {
        return (keys[0].x, keys[0].y);
    }
    let last = keys.len() - 1;
    if time_ms >= keys[last].time_ms {
        return (keys[last].x, keys[last].y);
    }
    let mut seg = 0usize;
    for i in 0..last {
        if time_ms >= keys[i].time_ms && time_ms <= keys[i + 1].time_ms {
            seg = i;
            break;
        }
    }
    let a = keys[seg];
    let b = keys[seg + 1];
    let span = (b.time_ms as f64 - a.time_ms as f64).max(1e-6);
    let u = ((time_ms as f64 - a.time_ms as f64) / span).clamp(0.0, 1.0) as f32;

    match a.mode {
        InterpMode::Hold => (a.x, a.y),
        InterpMode::Linear => (a.x + (b.x - a.x) * u, a.y + (b.y - a.y) * u),
        InterpMode::SmoothStep => {
            let s = u * u * (3.0 - 2.0 * u);
            (a.x + (b.x - a.x) * s, a.y + (b.y - a.y) * s)
        }
        InterpMode::CatmullRom => {
            let p0 = if seg > 0 { keys[seg - 1] } else { a };
            let p3 = if seg + 2 <= last { keys[seg + 2] } else { b };
            (
                catmull_rom_1d(p0.x, a.x, b.x, p3.x, u),
                catmull_rom_1d(p0.y, a.y, b.y, p3.y, u),
            )
        }
    }
}

/// Uniform Catmull-Rom spline evaluation on `u in [0, 1]`.
#[inline]
pub fn catmull_rom_1d(p0: f32, p1: f32, p2: f32, p3: f32, u: f32) -> f32 {
    let u2 = u * u;
    let u3 = u2 * u;
    0.5 * ((2.0 * p1)
        + (-p0 + p2) * u
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * u2
        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * u3)
}

/// Cubic Hermite interpolation given endpoints and tangents.
#[inline]
pub fn cubic_hermite(p0: f32, m0: f32, p1: f32, m1: f32, u: f32) -> f32 {
    let u2 = u * u;
    let u3 = u2 * u;
    (2.0 * u3 - 3.0 * u2 + 1.0) * p0
        + (u3 - 2.0 * u2 + u) * m0
        + (-2.0 * u3 + 3.0 * u2) * p1
        + (u3 - u2) * m1
}

/// Resample a scalar keyframe track into evenly spaced samples across `[start_ms, end_ms]`.
pub fn bake_scalar_track(
    keys: &[ScalarKey],
    start_ms: i32,
    end_ms: i32,
    step_ms: i32,
) -> Vec<(i32, f32)> {
    if keys.is_empty() || step_ms <= 0 || end_ms < start_ms {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut t = start_ms;
    while t <= end_ms {
        out.push((t, eval_scalar_keys(keys, t)));
        match t.checked_add(step_ms) {
            Some(next) if next > t => t = next,
            _ => break,
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_hold_linear_and_catmull_rom() {
        let keys = [
            ScalarKey {
                time_ms: 0,
                value: 0.0,
                mode: InterpMode::Linear,
            },
            ScalarKey {
                time_ms: 1000,
                value: 10.0,
                mode: InterpMode::Hold,
            },
            ScalarKey {
                time_ms: 2000,
                value: 20.0,
                mode: InterpMode::CatmullRom,
            },
            ScalarKey {
                time_ms: 3000,
                value: 10.0,
                mode: InterpMode::Linear,
            },
        ];
        assert!((eval_scalar_keys(&keys, 500) - 5.0).abs() < 1e-4);
        assert!((eval_scalar_keys(&keys, 1500) - 10.0).abs() < 1e-4);
        let mid = eval_scalar_keys(&keys, 2500);
        assert!(mid.is_finite() && mid > 10.0 && mid < 20.0);
        let baked = bake_scalar_track(&keys, 0, 1000, 250);
        assert_eq!(baked.len(), 5);
    }
}
