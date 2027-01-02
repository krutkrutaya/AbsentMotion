//! Piecewise-linear speed-ramp integration mapping timeline time to source media time.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpeedKey {
    /// Timeline time in seconds.
    pub t_sec: f64,
    /// Playback speed multiplier (`> 0`).
    pub speed: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SpeedRamp {
    keys: Vec<SpeedKey>,
}

impl SpeedRamp {
    pub fn constant(speed: f64) -> Self {
        Self {
            keys: vec![SpeedKey {
                t_sec: 0.0,
                speed: speed.clamp(0.05, 16.0),
            }],
        }
    }

    pub fn new(mut keys: Vec<SpeedKey>) -> Self {
        keys.retain(|k| k.t_sec.is_finite() && k.speed.is_finite() && k.speed > 0.0);
        keys.sort_by(|a, b| {
            a.t_sec
                .partial_cmp(&b.t_sec)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        if keys.is_empty() {
            return Self::constant(1.0);
        }
        Self { keys }
    }

    pub fn speed_at(&self, t_sec: f64) -> f64 {
        if self.keys.len() == 1 || t_sec <= self.keys[0].t_sec {
            return self.keys[0].speed;
        }
        let last = self.keys[self.keys.len() - 1];
        if t_sec >= last.t_sec {
            return last.speed;
        }
        for pair in self.keys.windows(2) {
            let a = pair[0];
            let b = pair[1];
            if t_sec >= a.t_sec && t_sec <= b.t_sec {
                let dt = (b.t_sec - a.t_sec).max(1e-9);
                let u = ((t_sec - a.t_sec) / dt).clamp(0.0, 1.0);
                return a.speed + (b.speed - a.speed) * u;
            }
        }
        last.speed
    }

    /// Analytically integrates the piecewise-linear speed curve from `0` to `t_sec`.
    pub fn source_time_at(&self, t_sec: f64) -> f64 {
        if !t_sec.is_finite() || t_sec <= 0.0 {
            return 0.0;
        }
        let mut acc = 0.0f64;
        if t_sec <= self.keys[0].t_sec {
            return t_sec * self.keys[0].speed;
        }
        if self.keys[0].t_sec > 0.0 {
            acc += self.keys[0].t_sec * self.keys[0].speed;
        }
        for pair in self.keys.windows(2) {
            let a = pair[0];
            let b = pair[1];
            if t_sec <= a.t_sec {
                break;
            }
            let hi = t_sec.min(b.t_sec);
            let seg_dt = hi - a.t_sec;
            if seg_dt > 0.0 {
                let end_s = self.speed_at(hi);
                acc += 0.5 * (a.speed + end_s) * seg_dt;
            }
        }
        let last = self.keys[self.keys.len() - 1];
        if t_sec > last.t_sec {
            acc += (t_sec - last.t_sec) * last.speed;
        }
        acc
    }

    /// Total remapped source duration across `[0, timeline_dur_sec]`.
    pub fn total_source_duration(&self, timeline_dur_sec: f64) -> f64 {
        self.source_time_at(timeline_dur_sec)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integrates_linear_speed_ramp_analytically() {
        // Linear ramp from 1x at t=0 to 3x at t=2s -> integral is area of trapezoid = (1+3)/2 * 2 = 4s
        let ramp = SpeedRamp::new(vec![
            SpeedKey {
                t_sec: 0.0,
                speed: 1.0,
            },
            SpeedKey {
                t_sec: 2.0,
                speed: 3.0,
            },
        ]);
        assert!((ramp.source_time_at(2.0) - 4.0).abs() < 1e-6);
        assert!((ramp.speed_at(1.0) - 2.0).abs() < 1e-6);
    }
}
