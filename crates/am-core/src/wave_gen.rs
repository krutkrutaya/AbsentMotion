//! Procedural waveform generators and envelopes for audio synthesis and LFO animation.

use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WaveShape {
    Sine,
    Square,
    Triangle,
    Sawtooth,
    ReverseSaw,
    Pulse { duty: f32 },
    WhiteNoise,
}

impl WaveShape {
    /// Sample waveform at normalized phase `p` (wrapped into `[0, 1)`).
    pub fn sample(self, phase: f32, seed: u32) -> f32 {
        let p = wrap_phase(phase);
        match self {
            WaveShape::Sine => (p * TAU).sin(),
            WaveShape::Square => {
                if p < 0.5 {
                    1.0
                } else {
                    -1.0
                }
            }
            WaveShape::Triangle => {
                if p < 0.25 {
                    p * 4.0
                } else if p < 0.75 {
                    2.0 - p * 4.0
                } else {
                    p * 4.0 - 4.0
                }
            }
            WaveShape::Sawtooth => p * 2.0 - 1.0,
            WaveShape::ReverseSaw => 1.0 - p * 2.0,
            WaveShape::Pulse { duty } => {
                let d = if duty.is_finite() {
                    duty.clamp(0.01, 0.99)
                } else {
                    0.5
                };
                if p < d {
                    1.0
                } else {
                    -1.0
                }
            }
            WaveShape::WhiteNoise => {
                let mut x = seed.wrapping_add((p * 65535.0) as u32);
                x ^= x << 13;
                x ^= x >> 17;
                x ^= x << 5;
                (x as f32 / u32::MAX as f32) * 2.0 - 1.0
            }
        }
    }
}

/// Wrap any finite phase value into `[0.0, 1.0)`.
pub fn wrap_phase(phase: f32) -> f32 {
    if !phase.is_finite() {
        return 0.0;
    }
    let f = phase.fract();
    if f < 0.0 {
        f + 1.0
    } else {
        f
    }
}

/// Band-limited PolyBLEP correction for hard-edge oscillators (saw/square/pulse).
pub fn poly_blep(t: f32, dt: f32) -> f32 {
    if !t.is_finite() || !dt.is_finite() || dt <= 0.0 || dt >= 0.5 {
        return 0.0;
    }
    if t < dt {
        let u = t / dt;
        u + u - u * u - 1.0
    } else if t > 1.0 - dt {
        let u = (t - 1.0) / dt;
        u * u + u + u + 1.0
    } else {
        0.0
    }
}

/// Sample a band-limited sawtooth oscillator at phase `t` with increment `dt = freq / sr`.
pub fn blep_saw(phase: f32, dt: f32) -> f32 {
    let t = wrap_phase(phase);
    let naive = t * 2.0 - 1.0;
    naive - poly_blep(t, dt)
}

/// Sample a band-limited pulse oscillator at phase `t` with duty cycle and increment `dt`.
pub fn blep_pulse(phase: f32, dt: f32, duty: f32) -> f32 {
    let t = wrap_phase(phase);
    let d = if duty.is_finite() {
        duty.clamp(0.01, 0.99)
    } else {
        0.5
    };
    let naive = if t < d { 1.0 } else { -1.0 };
    naive + poly_blep(t, dt) - poly_blep(wrap_phase(t + 1.0 - d), dt)
}

/// ADSR envelope parameters in seconds (sustain is linear gain `[0, 1]`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Adsr {
    pub attack: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32,
}

impl Default for Adsr {
    fn default() -> Self {
        Self {
            attack: 0.01,
            decay: 0.1,
            sustain: 0.7,
            release: 0.2,
        }
    }
}

impl Adsr {
    pub fn sanitize(self) -> Self {
        Self {
            attack: self.attack.max(0.0).min(60.0),
            decay: self.decay.max(0.0).min(60.0),
            sustain: self.sustain.clamp(0.0, 1.0),
            release: self.release.max(0.0).min(60.0),
        }
    }

    /// Evaluate the envelope at time `t` seconds for a note held until `note_off` seconds.
    pub fn eval(self, t: f32, note_off: f32) -> f32 {
        if !t.is_finite() || !note_off.is_finite() || t < 0.0 {
            return 0.0;
        }
        let e = self.sanitize();
        let hold = note_off.max(0.0);
        if t < hold {
            if t < e.attack {
                if e.attack <= 0.0 {
                    1.0
                } else {
                    (t / e.attack).clamp(0.0, 1.0)
                }
            } else if t < e.attack + e.decay {
                if e.decay <= 0.0 {
                    e.sustain
                } else {
                    let u = (t - e.attack) / e.decay;
                    1.0 + (e.sustain - 1.0) * u.clamp(0.0, 1.0)
                }
            } else {
                e.sustain
            }
        } else {
            let level_at_off = if hold < e.attack {
                if e.attack <= 0.0 {
                    1.0
                } else {
                    (hold / e.attack).clamp(0.0, 1.0)
                }
            } else if hold < e.attack + e.decay {
                if e.decay <= 0.0 {
                    e.sustain
                } else {
                    let u = (hold - e.attack) / e.decay;
                    1.0 + (e.sustain - 1.0) * u.clamp(0.0, 1.0)
                }
            } else {
                e.sustain
            };
            let rt = t - hold;
            if e.release <= 0.0 || rt >= e.release {
                0.0
            } else {
                level_at_off * (1.0 - rt / e.release).clamp(0.0, 1.0)
            }
        }
    }

    /// Total duration until the envelope returns to zero.
    pub fn total_duration(self, note_off: f32) -> f32 {
        let e = self.sanitize();
        note_off.max(0.0) + e.release
    }
}

/// Low-frequency oscillator descriptor for parameter modulation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lfo {
    pub shape: WaveShape,
    pub freq_hz: f32,
    pub phase_offset: f32,
    pub depth: f32,
    pub bias: f32,
    pub bipolar: bool,
}

impl Lfo {
    pub fn new(shape: WaveShape, freq_hz: f32, depth: f32) -> Self {
        Self {
            shape,
            freq_hz,
            phase_offset: 0.0,
            depth,
            bias: 0.0,
            bipolar: true,
        }
    }

    pub fn eval(self, time_sec: f32) -> f32 {
        if !time_sec.is_finite() || !self.freq_hz.is_finite() || !self.depth.is_finite() {
            return self.bias;
        }
        let phase = time_sec * self.freq_hz + self.phase_offset;
        let raw = self.shape.sample(phase, 0x9e37_79b9);
        let mapped = if self.bipolar { raw } else { raw * 0.5 + 0.5 };
        self.bias + mapped * self.depth
    }
}

/// Render an additive harmonic series into `out`.
pub fn render_additive(
    out: &mut [f32],
    sample_rate: f32,
    base_freq: f32,
    harmonics: &[f32],
    phase_start: f32,
) {
    if out.is_empty() || !sample_rate.is_finite() || sample_rate <= 0.0 || base_freq <= 0.0 {
        return;
    }
    let max_freq = sample_rate * 0.45;
    for (i, sample) in out.iter_mut().enumerate() {
        let t = phase_start + i as f32 / sample_rate;
        let mut acc = 0.0f32;
        for (h, &amp) in harmonics.iter().enumerate() {
            let freq = base_freq * (h as f32 + 1.0);
            if freq > max_freq || !amp.is_finite() {
                continue;
            }
            acc += amp * (TAU * freq * t).sin();
        }
        *sample = acc;
    }
}

/// Render a simple 2-operator FM tone into `out`.
pub fn render_fm(
    out: &mut [f32],
    sample_rate: f32,
    carrier_hz: f32,
    mod_hz: f32,
    mod_index: f32,
    gain: f32,
) {
    if out.is_empty() || !sample_rate.is_finite() || sample_rate <= 0.0 {
        return;
    }
    let g = if gain.is_finite() {
        gain.clamp(0.0, 2.0)
    } else {
        0.0
    };
    let idx = if mod_index.is_finite() {
        mod_index.clamp(0.0, 64.0)
    } else {
        0.0
    };
    for (i, sample) in out.iter_mut().enumerate() {
        let t = i as f32 / sample_rate;
        let mod_sig = (TAU * mod_hz * t).sin() * idx;
        *sample = (TAU * carrier_hz * t + mod_sig).sin() * g;
    }
}

/// Compute a smooth cosine fade window (Hann) of length `n`.
pub fn hann_window(n: usize) -> Vec<f32> {
    if n == 0 {
        return Vec::new();
    }
    if n == 1 {
        return vec![1.0];
    }
    let denom = (n - 1) as f32;
    (0..n)
        .map(|i| 0.5 * (1.0 - (TAU * i as f32 / denom).cos()))
        .collect()
}

/// Compute linear crossfade weights `(gain_a, gain_b)` at normalized `u in [0, 1]`.
pub fn equal_power_crossfade(u: f32) -> (f32, f32) {
    let c = if u.is_finite() {
        u.clamp(0.0, 1.0)
    } else {
        0.5
    };
    let angle = c * std::f32::consts::FRAC_PI_2;
    (angle.cos(), angle.sin())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wave_shapes_stay_bounded() {
        let shapes = [
            WaveShape::Sine,
            WaveShape::Square,
            WaveShape::Triangle,
            WaveShape::Sawtooth,
            WaveShape::ReverseSaw,
            WaveShape::Pulse { duty: 0.25 },
            WaveShape::WhiteNoise,
        ];
        for s in shapes {
            for i in 0..64 {
                let v = s.sample(i as f32 / 16.0 - 1.5, 42);
                assert!(v.is_finite() && (-1.01..=1.01).contains(&v));
            }
        }
    }

    #[test]
    fn adsr_attacks_sustains_and_releases() {
        let e = Adsr {
            attack: 0.1,
            decay: 0.1,
            sustain: 0.5,
            release: 0.2,
        };
        assert!((e.eval(0.05, 1.0) - 0.5).abs() < 1e-4);
        assert!((e.eval(0.1, 1.0) - 1.0).abs() < 1e-4);
        assert!((e.eval(0.5, 1.0) - 0.5).abs() < 1e-4);
        assert!((e.eval(1.1, 1.0) - 0.25).abs() < 1e-4);
        assert_eq!(e.eval(1.5, 1.0), 0.0);
    }

    #[test]
    fn additive_and_fm_produce_finite_audio() {
        let mut buf = vec![0.0; 128];
        render_additive(&mut buf, 48000.0, 440.0, &[0.5, 0.25, 0.1], 0.0);
        assert!(buf.iter().all(|v| v.is_finite()));
        assert!(buf.iter().any(|v| v.abs() > 0.2));

        let mut fm = vec![0.0; 128];
        render_fm(&mut fm, 48000.0, 220.0, 440.0, 2.0, 0.8);
        assert!(fm.iter().all(|v| v.is_finite() && v.abs() <= 0.81));
    }

    #[test]
    fn equal_power_crossfade_preserves_energy() {
        for i in 0..=10 {
            let (a, b) = equal_power_crossfade(i as f32 / 10.0);
            assert!(((a * a + b * b) - 1.0).abs() < 1e-5);
        }
    }
}
