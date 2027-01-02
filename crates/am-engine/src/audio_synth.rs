//! Procedural audio test-tone, metronome click, and ADSR envelope generator.

use std::f32::consts::TAU;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaveShape {
    Sine,
    Square,
    Triangle,
    Sawtooth,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AdsrEnvelope {
    pub attack_sec: f32,
    pub decay_sec: f32,
    pub sustain_level: f32,
    pub release_sec: f32,
}

impl Default for AdsrEnvelope {
    fn default() -> Self {
        Self {
            attack_sec: 0.01,
            decay_sec: 0.05,
            sustain_level: 0.7,
            release_sec: 0.1,
        }
    }
}

impl AdsrEnvelope {
    pub fn gain_at(&self, t_sec: f32, total_sec: f32) -> f32 {
        if t_sec < 0.0 || t_sec > total_sec {
            return 0.0;
        }
        let a = self.attack_sec.max(0.001);
        let d = self.decay_sec.max(0.001);
        let s = self.sustain_level.clamp(0.0, 1.0);
        let r = self.release_sec.max(0.001);
        let rel_start = (total_sec - r).max(0.0);

        if t_sec >= rel_start {
            let u = ((t_sec - rel_start) / r).clamp(0.0, 1.0);
            return s * (1.0 - u);
        }
        if t_sec < a {
            return (t_sec / a).clamp(0.0, 1.0);
        }
        if t_sec < a + d {
            let u = ((t_sec - a) / d).clamp(0.0, 1.0);
            return 1.0 + (s - 1.0) * u;
        }
        s
    }
}

/// Synthesizes a mono f32 waveform buffer at `sample_rate`.
pub fn generate_tone(
    shape: WaveShape,
    freq_hz: f32,
    duration_sec: f32,
    sample_rate: u32,
    amplitude: f32,
    env: Option<AdsrEnvelope>,
) -> Vec<f32> {
    if sample_rate == 0 || !duration_sec.is_finite() || duration_sec <= 0.0 {
        return Vec::new();
    }
    let count = ((duration_sec * sample_rate as f32).round() as usize).clamp(1, 480_000);
    let freq = if freq_hz.is_finite() {
        freq_hz.clamp(20.0, 20_000.0)
    } else {
        440.0
    };
    let amp = if amplitude.is_finite() {
        amplitude.clamp(0.0, 1.0)
    } else {
        0.5
    };
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let t = i as f32 / sample_rate as f32;
        let phase = (t * freq).fract();
        let raw = match shape {
            WaveShape::Sine => (phase * TAU).sin(),
            WaveShape::Square => {
                if phase < 0.5 {
                    1.0
                } else {
                    -1.0
                }
            }
            WaveShape::Sawtooth => phase * 2.0 - 1.0,
            WaveShape::Triangle => 1.0 - 4.0 * (phase - 0.5).abs(),
        };
        let g = env.map(|e| e.gain_at(t, duration_sec)).unwrap_or(1.0);
        out.push((raw * amp * g).clamp(-1.0, 1.0));
    }
    out
}

/// Synthesizes a short percussive metronome click buffer.
pub fn generate_metronome_click(sample_rate: u32, accent: bool) -> Vec<f32> {
    let freq = if accent { 1760.0 } else { 1174.6 };
    let env = AdsrEnvelope {
        attack_sec: 0.001,
        decay_sec: 0.03,
        sustain_level: 0.0,
        release_sec: 0.02,
    };
    generate_tone(
        WaveShape::Sine,
        freq,
        0.06,
        sample_rate,
        if accent { 0.8 } else { 0.5 },
        Some(env),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tone_and_click_respect_bounds() {
        let tone = generate_tone(
            WaveShape::Sine,
            440.0,
            0.1,
            48_000,
            0.5,
            Some(AdsrEnvelope::default()),
        );
        assert_eq!(tone.len(), 4_800);
        assert!(tone.iter().all(|&s| (-1.0..=1.0).contains(&s)));
        let click = generate_metronome_click(48_000, true);
        assert!(!click.is_empty());
    }
}
