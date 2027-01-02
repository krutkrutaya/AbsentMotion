//! Three-band crossover compressor (low / mid / high) with Linkwitz-Riley-style splitters.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BandCompressorParams {
    pub threshold_db: f32,
    pub ratio: f32,
    pub attack_ms: f32,
    pub release_ms: f32,
    pub makeup_db: f32,
}

impl Default for BandCompressorParams {
    fn default() -> Self {
        Self {
            threshold_db: -18.0,
            ratio: 3.0,
            attack_ms: 10.0,
            release_ms: 120.0,
            makeup_db: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct BandState {
    env: f32,
    attack_coeff: f32,
    release_coeff: f32,
}

impl BandState {
    fn new(sample_rate: f32, attack_ms: f32, release_ms: f32) -> Self {
        let sr = sample_rate.max(1000.0);
        let a = (-1.0 / (sr * attack_ms.max(0.1) * 0.001)).exp();
        let r = (-1.0 / (sr * release_ms.max(1.0) * 0.001)).exp();
        Self {
            env: 0.0,
            attack_coeff: a,
            release_coeff: r,
        }
    }

    fn gain_for(&mut self, sample: f32, params: &BandCompressorParams) -> f32 {
        let level = sample.abs();
        let coeff = if level > self.env {
            self.attack_coeff
        } else {
            self.release_coeff
        };
        self.env = coeff * self.env + (1.0 - coeff) * level;
        if self.env <= 1e-6 {
            return db_to_lin(params.makeup_db);
        }
        let db = 20.0 * self.env.log10();
        let ratio = params.ratio.max(1.0);
        let over = db - params.threshold_db;
        let gr_db = if over > 0.0 {
            over * (1.0 - 1.0 / ratio)
        } else {
            0.0
        };
        db_to_lin(params.makeup_db - gr_db)
    }
}

#[inline]
fn db_to_lin(db: f32) -> f32 {
    if !db.is_finite() {
        return 1.0;
    }
    10.0f32.powf(db.clamp(-60.0, 24.0) / 20.0)
}

#[derive(Clone, Debug)]
pub struct MultibandCompressor {
    low_lp: f32,
    high_lp: f32,
    low_alpha: f32,
    high_alpha: f32,
    bands: [BandState; 3],
    pub params: [BandCompressorParams; 3],
}

impl MultibandCompressor {
    pub fn new(
        sample_rate: u32,
        low_crossover_hz: f32,
        high_crossover_hz: f32,
        params: [BandCompressorParams; 3],
    ) -> Self {
        let sr = sample_rate.max(8000) as f32;
        let lc = low_crossover_hz.clamp(40.0, sr * 0.25);
        let hc = high_crossover_hz.clamp(lc + 100.0, sr * 0.45);
        let dt = 1.0 / sr;
        let low_alpha = (std::f32::consts::TAU * lc * dt).min(0.99);
        let high_alpha = (std::f32::consts::TAU * hc * dt).min(0.99);
        let bands = [
            BandState::new(sr, params[0].attack_ms, params[0].release_ms),
            BandState::new(sr, params[1].attack_ms, params[1].release_ms),
            BandState::new(sr, params[2].attack_ms, params[2].release_ms),
        ];
        Self {
            low_lp: 0.0,
            high_lp: 0.0,
            low_alpha,
            high_alpha,
            bands,
            params,
        }
    }

    pub fn process_sample(&mut self, input: f32) -> f32 {
        let x = if input.is_finite() { input } else { 0.0 };
        self.low_lp += self.low_alpha * (x - self.low_lp);
        self.high_lp += self.high_alpha * (x - self.high_lp);
        let low = self.low_lp;
        let mid = self.high_lp - self.low_lp;
        let high = x - self.high_lp;

        let g0 = self.bands[0].gain_for(low, &self.params[0]);
        let g1 = self.bands[1].gain_for(mid, &self.params[1]);
        let g2 = self.bands[2].gain_for(high, &self.params[2]);
        let out = low * g0 + mid * g1 + high * g2;
        if out.is_finite() {
            out.clamp(-4.0, 4.0)
        } else {
            0.0
        }
    }

    pub fn process_mono_in_place(&mut self, samples: &mut [f32]) {
        for s in samples.iter_mut() {
            *s = self.process_sample(*s);
        }
    }

    pub fn reset(&mut self) {
        self.low_lp = 0.0;
        self.high_lp = 0.0;
        for b in &mut self.bands {
            b.env = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compresses_loud_signal_below_uncompressed_peak() {
        let p = BandCompressorParams {
            threshold_db: -20.0,
            ratio: 6.0,
            attack_ms: 1.0,
            release_ms: 50.0,
            makeup_db: 0.0,
        };
        let mut mb = MultibandCompressor::new(48_000, 200.0, 3000.0, [p, p, p]);
        let mut buf: Vec<f32> = (0..2048).map(|i| (i as f32 * 0.1).sin() * 0.9).collect();
        mb.process_mono_in_place(&mut buf);
        let tail_peak = buf[1024..].iter().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(
            tail_peak < 0.75,
            "expected compression, got peak {tail_peak}"
        );
    }
}
