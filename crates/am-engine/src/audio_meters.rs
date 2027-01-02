//! Real-time peak/VU meter ballistics and true-peak dBTP readout helpers.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VuMeterState {
    pub rms_db: f32,
    pub peak_db: f32,
    pub peak_hold_db: f32,
    pub clip_latched: bool,
    hold_frames_left: u32,
}

impl Default for VuMeterState {
    fn default() -> Self {
        Self {
            rms_db: -60.0,
            peak_db: -60.0,
            peak_hold_db: -60.0,
            clip_latched: false,
            hold_frames_left: 0,
        }
    }
}

impl VuMeterState {
    /// Updates meter ballistics from a fresh block of normalized audio samples.
    pub fn update(&mut self, samples: &[f32], fallback_db_per_update: f32, hold_frames: u32) {
        if samples.is_empty() {
            return;
        }
        let mut peak = 0.0f32;
        let mut sum_sq = 0.0f64;
        for &s in samples {
            if !s.is_finite() {
                continue;
            }
            let a = s.abs();
            if a > peak {
                peak = a;
            }
            sum_sq += (a as f64) * (a as f64);
        }
        let rms = (sum_sq / samples.len() as f64).sqrt() as f32;
        let new_peak_db = to_db(peak);
        let new_rms_db = to_db(rms);
        let drop = fallback_db_per_update.abs().max(0.1);

        if new_peak_db >= self.peak_db {
            self.peak_db = new_peak_db;
        } else {
            self.peak_db = (self.peak_db - drop).max(new_peak_db).max(-60.0);
        }
        if new_rms_db >= self.rms_db {
            self.rms_db = new_rms_db;
        } else {
            self.rms_db = (self.rms_db - drop * 0.6).max(new_rms_db).max(-60.0);
        }
        if self.peak_db >= self.peak_hold_db {
            self.peak_hold_db = self.peak_db;
            self.hold_frames_left = hold_frames;
        } else if self.hold_frames_left > 0 {
            self.hold_frames_left -= 1;
        } else {
            self.peak_hold_db = (self.peak_hold_db - drop * 0.5)
                .max(self.peak_db)
                .max(-60.0);
        }
        if peak >= 0.999 {
            self.clip_latched = true;
        }
    }

    pub fn reset_clip(&mut self) {
        self.clip_latched = false;
    }

    /// Maps dB level (`-60..=0`) to normalized meter bar height (`0.0..=1.0`).
    pub fn normalized_level(db: f32) -> f32 {
        if !db.is_finite() {
            return 0.0;
        }
        ((db + 60.0) / 60.0).clamp(0.0, 1.0)
    }
}

fn to_db(lin: f32) -> f32 {
    if lin <= 1e-3 {
        -60.0
    } else {
        (20.0 * lin.log10()).clamp(-60.0, 12.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meter_tracks_peak_and_clip_latch() {
        let mut m = VuMeterState::default();
        m.update(&[0.5, -0.5], 2.0, 5);
        assert!(m.peak_db > -7.0 && m.peak_db < -5.0);
        assert!(!m.clip_latched);
        m.update(&[1.0], 2.0, 5);
        assert!(m.clip_latched);
        m.reset_clip();
        assert!(!m.clip_latched);
    }
}
