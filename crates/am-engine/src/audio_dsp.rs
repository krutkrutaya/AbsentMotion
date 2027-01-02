//! Real-time audio DSP primitives: RBJ biquad filters, parametric EQ, compressor,
//! noise gate, brickwall limiter, stereo panning, and loudness metering.

use std::f32::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BiquadKind {
    LowPass,
    HighPass,
    BandPass,
    LowShelf { gain_db: f32 },
    HighShelf { gain_db: f32 },
    Peaking { gain_db: f32 },
    Notch,
}

/// Direct-Form II Transposed biquad filter (stable for single-precision float).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BiquadFilter {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl BiquadFilter {
    pub fn identity() -> Self {
        Self {
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    /// Designs a biquad using Robert Bristow-Johnson cookbook formulas.
    pub fn design(kind: BiquadKind, sample_rate: f32, freq_hz: f32, q: f32) -> Self {
        if !sample_rate.is_finite() || sample_rate < 1000.0 {
            return Self::identity();
        }
        let nyquist = sample_rate * 0.49;
        let f0 = if freq_hz.is_finite() {
            freq_hz.clamp(10.0, nyquist)
        } else {
            1000.0
        };
        let q_safe = if q.is_finite() {
            q.clamp(0.1, 20.0)
        } else {
            0.7071
        };

        let w0 = 2.0 * PI * f0 / sample_rate;
        let (sin_w, cos_w) = w0.sin_cos();
        let alpha = sin_w / (2.0 * q_safe);

        let (b0, b1, b2, a0, a1, a2) = match kind {
            BiquadKind::LowPass => (
                (1.0 - cos_w) * 0.5,
                1.0 - cos_w,
                (1.0 - cos_w) * 0.5,
                1.0 + alpha,
                -2.0 * cos_w,
                1.0 - alpha,
            ),
            BiquadKind::HighPass => (
                (1.0 + cos_w) * 0.5,
                -(1.0 + cos_w),
                (1.0 + cos_w) * 0.5,
                1.0 + alpha,
                -2.0 * cos_w,
                1.0 - alpha,
            ),
            BiquadKind::BandPass => (alpha, 0.0, -alpha, 1.0 + alpha, -2.0 * cos_w, 1.0 - alpha),
            BiquadKind::Notch => (
                1.0,
                -2.0 * cos_w,
                1.0,
                1.0 + alpha,
                -2.0 * cos_w,
                1.0 - alpha,
            ),
            BiquadKind::Peaking { gain_db } => {
                let a = 10.0f32.powf(clamp_db(gain_db) / 40.0);
                (
                    1.0 + alpha * a,
                    -2.0 * cos_w,
                    1.0 - alpha * a,
                    1.0 + alpha / a,
                    -2.0 * cos_w,
                    1.0 - alpha / a,
                )
            }
            BiquadKind::LowShelf { gain_db } => {
                let a = 10.0f32.powf(clamp_db(gain_db) / 40.0);
                let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
                (
                    a * ((a + 1.0) - (a - 1.0) * cos_w + two_sqrt_a_alpha),
                    2.0 * a * ((a - 1.0) - (a + 1.0) * cos_w),
                    a * ((a + 1.0) - (a - 1.0) * cos_w - two_sqrt_a_alpha),
                    (a + 1.0) + (a - 1.0) * cos_w + two_sqrt_a_alpha,
                    -2.0 * ((a - 1.0) + (a + 1.0) * cos_w),
                    (a + 1.0) + (a - 1.0) * cos_w - two_sqrt_a_alpha,
                )
            }
            BiquadKind::HighShelf { gain_db } => {
                let a = 10.0f32.powf(clamp_db(gain_db) / 40.0);
                let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
                (
                    a * ((a + 1.0) + (a - 1.0) * cos_w + two_sqrt_a_alpha),
                    -2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w),
                    a * ((a + 1.0) + (a - 1.0) * cos_w - two_sqrt_a_alpha),
                    (a + 1.0) - (a - 1.0) * cos_w + two_sqrt_a_alpha,
                    2.0 * ((a - 1.0) - (a + 1.0) * cos_w),
                    (a + 1.0) - (a - 1.0) * cos_w - two_sqrt_a_alpha,
                )
            }
        };

        if !a0.is_finite() || a0.abs() < 1e-8 {
            return Self::identity();
        }
        let inv = 1.0 / a0;
        Self {
            b0: b0 * inv,
            b1: b1 * inv,
            b2: b2 * inv,
            a1: a1 * inv,
            a2: a2 * inv,
            z1: 0.0,
            z2: 0.0,
        }
    }

    pub fn reset(&mut self) {
        self.z1 = 0.0;
        self.z2 = 0.0;
    }

    #[inline]
    pub fn process_sample(&mut self, input: f32) -> f32 {
        let x = if input.is_finite() { input } else { 0.0 };
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        if y.is_finite() {
            y
        } else {
            self.reset();
            0.0
        }
    }

    pub fn process_buffer(&mut self, samples: &mut [f32]) {
        for s in samples {
            *s = self.process_sample(*s);
        }
    }
}

/// 3-band parametric equalizer (low shelf, mid peaking, high shelf).
#[derive(Debug, Clone)]
pub struct ThreeBandEq {
    low: BiquadFilter,
    mid: BiquadFilter,
    high: BiquadFilter,
}

impl ThreeBandEq {
    pub fn new(sample_rate: f32, low_db: f32, mid_db: f32, high_db: f32) -> Self {
        Self {
            low: BiquadFilter::design(
                BiquadKind::LowShelf { gain_db: low_db },
                sample_rate,
                180.0,
                0.707,
            ),
            mid: BiquadFilter::design(
                BiquadKind::Peaking { gain_db: mid_db },
                sample_rate,
                1200.0,
                1.0,
            ),
            high: BiquadFilter::design(
                BiquadKind::HighShelf { gain_db: high_db },
                sample_rate,
                6000.0,
                0.707,
            ),
        }
    }

    pub fn process_buffer(&mut self, samples: &mut [f32]) {
        for s in samples {
            let v = self.low.process_sample(*s);
            let v = self.mid.process_sample(v);
            *s = self.high.process_sample(v);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Compressor {
    pub threshold_db: f32,
    pub ratio: f32,
    pub attack_ms: f32,
    pub release_ms: f32,
    pub makeup_db: f32,
    pub knee_db: f32,
    env: f32,
}

impl Default for Compressor {
    fn default() -> Self {
        Self {
            threshold_db: -18.0,
            ratio: 4.0,
            attack_ms: 10.0,
            release_ms: 120.0,
            makeup_db: 0.0,
            knee_db: 6.0,
            env: 0.0,
        }
    }
}

impl Compressor {
    pub fn process_buffer(&mut self, samples: &mut [f32], sample_rate: f32) {
        if !sample_rate.is_finite() || sample_rate <= 0.0 {
            return;
        }
        let att_c = (-1.0 / (self.attack_ms.max(0.1) * 0.001 * sample_rate)).exp();
        let rel_c = (-1.0 / (self.release_ms.max(1.0) * 0.001 * sample_rate)).exp();
        let ratio = self.ratio.max(1.0);
        let makeup = db_to_lin(self.makeup_db);
        let knee = self.knee_db.max(0.0);

        for s in samples {
            let abs_s = if s.is_finite() { s.abs() } else { 0.0 };
            let coeff = if abs_s > self.env { att_c } else { rel_c };
            self.env = abs_s + coeff * (self.env - abs_s);
            let env_db = lin_to_db(self.env.max(1e-7));
            let over = env_db - self.threshold_db;

            let gain_red_db = if over <= -knee * 0.5 {
                0.0
            } else if knee > 0.0 && over < knee * 0.5 {
                let x = over + knee * 0.5;
                ((1.0 / ratio) - 1.0) * (x * x) / (2.0 * knee)
            } else {
                ((1.0 / ratio) - 1.0) * over
            };
            let gain = db_to_lin(gain_red_db) * makeup;
            *s = (*s * gain).clamp(-1.0, 1.0);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoiseGate {
    pub threshold_db: f32,
    pub attack_ms: f32,
    pub release_ms: f32,
    gain: f32,
}

impl Default for NoiseGate {
    fn default() -> Self {
        Self {
            threshold_db: -42.0,
            attack_ms: 2.0,
            release_ms: 80.0,
            gain: 0.0,
        }
    }
}

impl NoiseGate {
    pub fn process_buffer(&mut self, samples: &mut [f32], sample_rate: f32) {
        if !sample_rate.is_finite() || sample_rate <= 0.0 {
            return;
        }
        let att = (-1.0 / (self.attack_ms.max(0.1) * 0.001 * sample_rate)).exp();
        let rel = (-1.0 / (self.release_ms.max(1.0) * 0.001 * sample_rate)).exp();
        let thresh_lin = db_to_lin(self.threshold_db);

        for s in samples {
            let level = if s.is_finite() { s.abs() } else { 0.0 };
            let target = if level >= thresh_lin { 1.0 } else { 0.0 };
            let c = if target > self.gain { att } else { rel };
            self.gain = target + c * (self.gain - target);
            *s *= self.gain;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LoudnessStats {
    pub peak_lin: f32,
    pub peak_db: f32,
    pub rms_lin: f32,
    pub rms_db: f32,
    pub clipped_samples: usize,
}

pub fn measure_loudness(samples: &[f32]) -> LoudnessStats {
    if samples.is_empty() {
        return LoudnessStats {
            peak_lin: 0.0,
            peak_db: -120.0,
            rms_lin: 0.0,
            rms_db: -120.0,
            clipped_samples: 0,
        };
    }
    let mut peak = 0.0f32;
    let mut sum_sq = 0.0f64;
    let mut clipped = 0usize;
    for &s in samples {
        if !s.is_finite() {
            continue;
        }
        let a = s.abs();
        if a > peak {
            peak = a;
        }
        if a >= 0.9999 {
            clipped += 1;
        }
        sum_sq += (a as f64) * (a as f64);
    }
    let rms = (sum_sq / samples.len() as f64).sqrt() as f32;
    LoudnessStats {
        peak_lin: peak,
        peak_db: lin_to_db(peak),
        rms_lin: rms,
        rms_db: lin_to_db(rms),
        clipped_samples: clipped,
    }
}

/// Applies constant-power stereo panning (`pan` in `[-1.0, 1.0]`) to interleaved stereo samples.
pub fn apply_stereo_pan(interleaved: &mut [f32], pan: f32) {
    let p = if pan.is_finite() {
        pan.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let angle = (p + 1.0) * 0.25 * PI;
    let lg = angle.cos();
    let rg = angle.sin();
    for frame in interleaved.chunks_exact_mut(2) {
        frame[0] *= lg;
        frame[1] *= rg;
    }
}

#[inline]
pub fn db_to_lin(db: f32) -> f32 {
    if !db.is_finite() {
        return 1.0;
    }
    10.0f32.powf(db.clamp(-120.0, 24.0) / 20.0)
}

#[inline]
pub fn lin_to_db(lin: f32) -> f32 {
    if !lin.is_finite() || lin <= 1e-6 {
        -120.0
    } else {
        (20.0 * lin.log10()).clamp(-120.0, 24.0)
    }
}

fn clamp_db(db: f32) -> f32 {
    if db.is_finite() {
        db.clamp(-36.0, 36.0)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lowpass_attenuates_high_frequency() {
        let sr = 48_000.0;
        let mut lp = BiquadFilter::design(BiquadKind::LowPass, sr, 500.0, 0.707);
        let mut sig: Vec<f32> = (0..2048)
            .map(|i| (2.0 * PI * 10_000.0 * i as f32 / sr).sin())
            .collect();
        let before = measure_loudness(&sig).rms_lin;
        lp.process_buffer(&mut sig);
        let after = measure_loudness(&sig[512..]).rms_lin;
        assert!(after < before * 0.1, "after={after}, before={before}");
    }

    #[test]
    fn compressor_reduces_loud_signal() {
        let mut comp = Compressor {
            threshold_db: -20.0,
            ratio: 8.0,
            attack_ms: 1.0,
            release_ms: 50.0,
            ..Compressor::default()
        };
        let mut buf = vec![0.9f32; 4096];
        comp.process_buffer(&mut buf, 48_000.0);
        let tail = measure_loudness(&buf[2048..]).rms_lin;
        assert!(tail < 0.4, "tail={tail}");
    }

    #[test]
    fn noise_gate_silences_low_floor() {
        let mut gate = NoiseGate {
            threshold_db: -20.0,
            attack_ms: 1.0,
            release_ms: 5.0,
            gain: 1.0,
        };
        let mut buf = vec![0.01f32; 4096];
        gate.process_buffer(&mut buf, 48_000.0);
        assert!(buf.last().copied().unwrap().abs() < 1e-3);
    }
}
