//! Beat markers and beat-linked attack/decay modulation envelopes.
//!
//! Ported conceptually from `shared/kotlin/app/absentmotion/editor/BeatLink.kt`.

/// Beat marker list supporting BPM generation and pulse envelope evaluation.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BeatTrack {
    beats_ms: Vec<i32>,
}

impl BeatTrack {
    /// Create an empty beat track.
    pub fn new() -> Self {
        Self::default()
    }

    /// Generate evenly spaced beat timestamps from `bpm` over `[0, duration_ms]`.
    pub fn from_bpm(bpm: f32, duration_ms: i32, offset_ms: i32) -> Self {
        if !bpm.is_finite() || bpm <= 0.0 || duration_ms <= 0 {
            return Self::new();
        }
        let step_ms = 60_000.0 / bpm.clamp(20.0, 400.0);
        let mut beats = Vec::new();
        let mut idx = 0u32;
        loop {
            let t = offset_ms as f64 + idx as f64 * step_ms as f64;
            if t > duration_ms as f64 {
                break;
            }
            if t >= 0.0 {
                beats.push(t.round() as i32);
            }
            idx += 1;
            if idx > 100_000 {
                break;
            }
        }
        Self { beats_ms: beats }
    }

    /// Insert a beat marker keeping timestamps sorted and deduplicated.
    pub fn add_beat(&mut self, time_ms: i32) {
        if time_ms < 0 {
            return;
        }
        if let Err(pos) = self.beats_ms.binary_search(&time_ms) {
            self.beats_ms.insert(pos, time_ms);
        }
    }

    /// Return all beat timestamps in ascending order.
    pub fn beats(&self) -> &[i32] {
        &self.beats_ms
    }

    /// Evaluate a beat-reactive pulse (`0.0..=1.0`) with exponential decay after each beat.
    pub fn pulse_at(&self, time_ms: i32, decay_ms: f32) -> f32 {
        let decay = if decay_ms.is_finite() {
            decay_ms.max(1.0)
        } else {
            150.0
        };
        let idx = match self.beats_ms.binary_search(&time_ms) {
            Ok(i) => i,
            Err(0) => return 0.0,
            Err(i) => i - 1,
        };
        let dt = (time_ms - self.beats_ms[idx]).max(0) as f32;
        (-dt / decay).exp().clamp(0.0, 1.0)
    }

    /// Snap `time_ms` to the nearest beat within `tolerance_ms`.
    pub fn snap(&self, time_ms: i32, tolerance_ms: i32) -> i32 {
        let tol = tolerance_ms.max(0);
        self.beats_ms
            .iter()
            .copied()
            .min_by_key(|&b| (b - time_ms).abs())
            .filter(|&b| (b - time_ms).abs() <= tol)
            .unwrap_or(time_ms)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bpm_generation_pulse_and_snap() {
        let track = BeatTrack::from_bpm(120.0, 2000, 0);
        assert_eq!(track.beats(), &[0, 500, 1000, 1500, 2000]);
        assert!((track.pulse_at(500, 100.0) - 1.0).abs() < 1e-4);
        assert!(track.pulse_at(600, 100.0) < 0.5);
        assert_eq!(track.snap(515, 25), 500);
        assert_eq!(track.snap(550, 25), 550);
    }
}
