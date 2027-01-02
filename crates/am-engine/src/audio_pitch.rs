//! Simple granular/resampling pitch-shift and time-stretch helpers for audio tracks.

use crate::audio_resample::resample_mono;

/// Shifts pitch by `semitones` (changing duration unless time-stretched separately).
pub fn pitch_shift_varispeed(samples: &[f32], sample_rate: u32, semitones: f32) -> Vec<f32> {
    if samples.is_empty() || sample_rate == 0 || !semitones.is_finite() {
        return samples.to_vec();
    }
    let ratio = 2.0f64.powf(semitones.clamp(-24.0, 24.0) as f64 / 12.0);
    let virtual_rate = ((sample_rate as f64) * ratio)
        .round()
        .clamp(1000.0, 384_000.0) as u32;
    resample_mono(samples, virtual_rate, sample_rate)
}

/// Applies overlap-add triangular grain time-stretching (`rate > 1.0` speeds up, `< 1.0` slows down).
pub fn time_stretch_ola(samples: &[f32], grain_size: usize, rate: f32) -> Vec<f32> {
    if samples.is_empty() || !rate.is_finite() || rate <= 0.1 {
        return samples.to_vec();
    }
    let g = grain_size.clamp(64, 8192);
    let hop_out = (g / 2).max(1);
    let hop_in = ((hop_out as f32) * rate.clamp(0.25, 4.0)).round().max(1.0) as usize;
    let out_len = ((samples.len() as f64) / rate.clamp(0.25, 4.0) as f64).ceil() as usize;
    let mut out = vec![0.0f32; out_len + g];
    let mut norm = vec![0.0f32; out_len + g];

    let mut in_pos = 0usize;
    let mut out_pos = 0usize;
    while in_pos < samples.len() && out_pos < out_len {
        let take = (samples.len() - in_pos).min(g);
        for i in 0..take {
            let tri = 1.0 - (2.0 * (i as f32 + 0.5) / g as f32 - 1.0).abs();
            out[out_pos + i] += samples[in_pos + i] * tri;
            norm[out_pos + i] += tri;
        }
        in_pos = in_pos.saturating_add(hop_in);
        out_pos = out_pos.saturating_add(hop_out);
    }

    out.truncate(out_len);
    for (o, n) in out.iter_mut().zip(norm.iter()) {
        if *n > 1e-4 {
            *o = (*o / *n).clamp(-1.0, 1.0);
        } else {
            *o = 0.0;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn varispeed_octave_up_halves_length() {
        let sig: Vec<f32> = (0..1000).map(|i| (i as f32 * 0.1).sin()).collect();
        let up = pitch_shift_varispeed(&sig, 48_000, 12.0);
        assert!((up.len() as i32 - 500).abs() <= 2);
        let stretched = time_stretch_ola(&sig, 256, 2.0);
        assert!(stretched.len() <= 505);
    }
}
