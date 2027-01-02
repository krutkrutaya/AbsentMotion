//! Spatial audio helpers: distance attenuation, stereo delay, and Schroeder comb reverb.

/// Inverse-distance rolloff attenuation clamped between `ref_dist` and `max_dist`.
pub fn distance_attenuation(distance: f32, ref_dist: f32, max_dist: f32, rolloff: f32) -> f32 {
    if !distance.is_finite() || distance <= ref_dist.max(0.01) {
        return 1.0;
    }
    let max_d = max_dist.max(ref_dist + 0.1);
    if distance >= max_d {
        return 0.0;
    }
    let r = rolloff.clamp(0.0, 4.0);
    let denom = ref_dist + r * (distance - ref_dist);
    (ref_dist / denom.max(1e-4)).clamp(0.0, 1.0)
}

/// Simple feedback comb filter line used for lightweight spatial reverb tails.
#[derive(Debug, Clone)]
pub struct CombDelay {
    buffer: Vec<f32>,
    cursor: usize,
    feedback: f32,
    damp: f32,
    filter_store: f32,
}

impl CombDelay {
    pub fn new(delay_samples: usize, feedback: f32, damp: f32) -> Self {
        let len = delay_samples.clamp(1, 96_000);
        Self {
            buffer: vec![0.0; len],
            cursor: 0,
            feedback: feedback.clamp(0.0, 0.96),
            damp: damp.clamp(0.0, 0.95),
            filter_store: 0.0,
        }
    }

    pub fn process_sample(&mut self, input: f32) -> f32 {
        let out = self.buffer[self.cursor];
        self.filter_store = out * (1.0 - self.damp) + self.filter_store * self.damp;
        let x = if input.is_finite() { input } else { 0.0 };
        self.buffer[self.cursor] = (x + self.filter_store * self.feedback).clamp(-4.0, 4.0);
        self.cursor += 1;
        if self.cursor >= self.buffer.len() {
            self.cursor = 0;
        }
        out
    }

    pub fn process_wet_mix(&mut self, samples: &mut [f32], wet: f32) {
        let w = wet.clamp(0.0, 1.0);
        let dry = 1.0 - w;
        for s in samples {
            let y = self.process_sample(*s);
            *s = (*s * dry + y * w).clamp(-1.0, 1.0);
        }
    }

    pub fn reset(&mut self) {
        self.buffer.fill(0.0);
        self.cursor = 0;
        self.filter_store = 0.0;
    }
}

/// Applies stereo width scaling (`0.0` = mono, `1.0` = unchanged, `2.0` = wide).
pub fn apply_stereo_width(interleaved: &mut [f32], width: f32) {
    let w = if width.is_finite() {
        width.clamp(0.0, 2.5)
    } else {
        1.0
    };
    for frame in interleaved.chunks_exact_mut(2) {
        let mid = (frame[0] + frame[1]) * 0.5;
        let side = (frame[0] - frame[1]) * 0.5 * w;
        frame[0] = (mid + side).clamp(-1.0, 1.0);
        frame[1] = (mid - side).clamp(-1.0, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comb_delay_echoes_impulse() {
        let mut comb = CombDelay::new(10, 0.5, 0.1);
        let mut sig = vec![0.0f32; 32];
        sig[0] = 1.0;
        comb.process_wet_mix(&mut sig, 1.0);
        assert!(sig[10].abs() > 0.5);
    }

    #[test]
    fn attenuation_clamps_bounds() {
        assert_eq!(distance_attenuation(0.5, 1.0, 10.0, 1.0), 1.0);
        assert_eq!(distance_attenuation(20.0, 1.0, 10.0, 1.0), 0.0);
    }
}
