//! Audio brickwall peak limiter, soft saturation/waveshaper, and bitcrusher DSP effects.

use crate::audio_dsp::db_to_lin;

/// Soft-clips / saturates audio samples with input drive (`drive_db` in `0..=24 dB`).
pub fn apply_soft_saturation(samples: &mut [f32], drive_db: f32, mix: f32) {
    let drive = db_to_lin(drive_db.clamp(0.0, 24.0));
    let wet = mix.clamp(0.0, 1.0);
    let dry = 1.0 - wet;
    let norm = drive.tanh().max(1e-4);
    for s in samples {
        let x = if s.is_finite() { *s } else { 0.0 };
        let sat = (x * drive).tanh() / norm;
        *s = (x * dry + sat * wet).clamp(-1.0, 1.0);
    }
}

/// Applies lo-fi bit-depth reduction and sample-rate decimation (bitcrusher).
pub fn apply_bitcrusher(samples: &mut [f32], bits: u8, downsample: usize) {
    let levels = (1u32 << bits.clamp(2, 16)) as f32 * 0.5;
    let step = downsample.clamp(1, 64);
    let mut held = 0.0f32;
    for (i, s) in samples.iter_mut().enumerate() {
        if i % step == 0 {
            let x = if s.is_finite() {
                s.clamp(-1.0, 1.0)
            } else {
                0.0
            };
            held = (x * levels).round() / levels;
        }
        *s = held.clamp(-1.0, 1.0);
    }
}

/// Simple lookahead-free peak limiter capping output at `ceiling_db` (typically `-0.3 dB`).
pub fn apply_peak_limiter(samples: &mut [f32], ceiling_db: f32, release_ms: f32, sample_rate: f32) {
    if sample_rate <= 0.0 {
        return;
    }
    let ceil = db_to_lin(ceiling_db.clamp(-24.0, 0.0));
    let rel_c = (-1.0 / (release_ms.max(5.0) * 0.001 * sample_rate)).exp();
    let mut gain = 1.0f32;
    for s in samples {
        let x = if s.is_finite() { *s } else { 0.0 };
        let abs_x = x.abs();
        let target_gain = if abs_x > ceil { ceil / abs_x } else { 1.0 };
        if target_gain < gain {
            gain = target_gain;
        } else {
            gain = target_gain + rel_c * (gain - target_gain);
        }
        *s = (x * gain).clamp(-ceil, ceil);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limiter_caps_and_bitcrusher_quantizes() {
        let mut sig = vec![1.5, -1.8, 0.5, 0.2];
        apply_peak_limiter(&mut sig, -6.0, 50.0, 48_000.0);
        let ceil = db_to_lin(-6.0);
        assert!(sig.iter().all(|&s| s.abs() <= ceil + 1e-4));
        apply_soft_saturation(&mut sig, 12.0, 1.0);
        apply_bitcrusher(&mut sig, 4, 2);
        assert!(sig[0] == sig[1]);
    }
}
