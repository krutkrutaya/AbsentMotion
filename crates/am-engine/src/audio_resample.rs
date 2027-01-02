//! Audio resampling, channel layout conversion, peak normalization, and fade envelopes.

/// Resamples a mono f32 buffer from `src_rate` to `dst_rate` using cubic Hermite interpolation.
pub fn resample_mono(input: &[f32], src_rate: u32, dst_rate: u32) -> Vec<f32> {
    if input.is_empty() || src_rate == 0 || dst_rate == 0 {
        return Vec::new();
    }
    if src_rate == dst_rate {
        return input.to_vec();
    }
    let ratio = src_rate as f64 / dst_rate as f64;
    let out_len = ((input.len() as f64 / ratio).round() as usize).max(1);
    let max_idx = (input.len() - 1) as isize;
    let mut out = Vec::with_capacity(out_len);

    for i in 0..out_len {
        let pos = i as f64 * ratio;
        let idx = pos.floor() as isize;
        let t = (pos - idx as f64) as f32;

        let sample = |k: isize| -> f32 {
            let clamped = k.clamp(0, max_idx) as usize;
            let v = input[clamped];
            if v.is_finite() {
                v
            } else {
                0.0
            }
        };

        let y0 = sample(idx - 1);
        let y1 = sample(idx);
        let y2 = sample(idx + 1);
        let y3 = sample(idx + 2);

        // Catmull-Rom cubic interpolation.
        let c0 = y1;
        let c1 = 0.5 * (y2 - y0);
        let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
        let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
        let v = ((c3 * t + c2) * t + c1) * t + c0;
        out.push(if v.is_finite() {
            v.clamp(-1.0, 1.0)
        } else {
            0.0
        });
    }
    out
}

pub fn mono_to_stereo(mono: &[f32]) -> Vec<f32> {
    let mut out = Vec::with_capacity(mono.len() * 2);
    for &s in mono {
        out.push(s);
        out.push(s);
    }
    out
}

pub fn stereo_to_mono(interleaved: &[f32]) -> Vec<f32> {
    interleaved
        .chunks_exact(2)
        .map(|f| (f[0] + f[1]) * 0.5)
        .collect()
}

/// Scales buffer so its peak amplitude reaches `target_peak` (clamped `0.0..=1.0`).
pub fn normalize_peak(samples: &mut [f32], target_peak: f32) {
    let peak = samples
        .iter()
        .copied()
        .filter(|s| s.is_finite())
        .map(f32::abs)
        .fold(0.0f32, f32::max);
    if peak <= 1e-6 {
        return;
    }
    let target = if target_peak.is_finite() {
        target_peak.clamp(0.0, 1.0)
    } else {
        1.0
    };
    let gain = target / peak;
    for s in samples {
        *s = (*s * gain).clamp(-1.0, 1.0);
    }
}

/// Applies linear or cosine fade-in / fade-out envelopes.
pub fn apply_fades(samples: &mut [f32], fade_in_samples: usize, fade_out_samples: usize) {
    let len = samples.len();
    if len == 0 {
        return;
    }
    let fi = fade_in_samples.min(len);
    for (i, s) in samples.iter_mut().take(fi).enumerate() {
        let t = (i as f32 + 0.5) / fi.max(1) as f32;
        *s *= 0.5 - 0.5 * (t * std::f32::consts::PI).cos();
    }
    let fo = fade_out_samples.min(len);
    for i in 0..fo {
        let idx = len - 1 - i;
        let t = (i as f32 + 0.5) / fo.max(1) as f32;
        samples[idx] *= 0.5 - 0.5 * (t * std::f32::consts::PI).cos();
    }
}

/// Trims leading and trailing samples whose magnitude falls below `threshold`.
pub fn trim_silence(samples: &[f32], threshold: f32) -> &[f32] {
    let thr = threshold.abs();
    let start = samples.iter().position(|&s| s.abs() > thr);
    let end = samples.iter().rposition(|&s| s.abs() > thr);
    match (start, end) {
        (Some(a), Some(b)) if a <= b => &samples[a..=b],
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resample_doubles_length() {
        let src: Vec<f32> = (0..100).map(|i| (i as f32 * 0.1).sin()).collect();
        let dst = resample_mono(&src, 24_000, 48_000);
        assert_eq!(dst.len(), 200);
    }

    #[test]
    fn normalize_and_trim_silence() {
        let mut buf = vec![0.0, 0.0, 0.25, -0.5, 0.1, 0.0];
        normalize_peak(&mut buf, 1.0);
        assert!((buf[3] + 1.0).abs() < 1e-4);
        assert_eq!(trim_silence(&buf, 0.01).len(), 3);
    }
}
