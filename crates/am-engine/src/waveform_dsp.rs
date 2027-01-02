//! Audio peak envelope extraction, spectral centroid approximation, and beat-energy tracker.

/// Downsamples a mono PCM buffer into `(min, max)` display peaks per horizontal pixel bucket.
pub fn compute_minmax_peaks(samples: &[f32], bucket_count: usize) -> Vec<(f32, f32)> {
    if samples.is_empty() || bucket_count == 0 {
        return Vec::new();
    }
    let n = bucket_count.min(16_384);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let start = (i as u64 * samples.len() as u64 / n as u64) as usize;
        let end = (((i + 1) as u64 * samples.len() as u64 / n as u64) as usize)
            .max(start + 1)
            .min(samples.len());
        let mut lo = f32::INFINITY;
        let mut hi = f32::NEG_INFINITY;
        for &s in &samples[start..end] {
            if !s.is_finite() {
                continue;
            }
            if s < lo {
                lo = s;
            }
            if s > hi {
                hi = s;
            }
        }
        if lo.is_finite() && hi.is_finite() {
            out.push((lo.clamp(-1.0, 1.0), hi.clamp(-1.0, 1.0)));
        } else {
            out.push((0.0, 0.0));
        }
    }
    out
}

/// Computes short-time RMS energy per fixed-size window for beat-reactive effects.
pub fn compute_energy_envelope(samples: &[f32], window_size: usize, hop_size: usize) -> Vec<f32> {
    if samples.is_empty() || window_size == 0 || hop_size == 0 {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut pos = 0usize;
    while pos < samples.len() && out.len() < 32_768 {
        let end = (pos + window_size).min(samples.len());
        let slice = &samples[pos..end];
        let sum_sq: f64 = slice
            .iter()
            .filter(|s| s.is_finite())
            .map(|&s| (s as f64) * (s as f64))
            .sum();
        out.push((sum_sq / slice.len().max(1) as f64).sqrt() as f32);
        pos += hop_size;
    }
    out
}

/// Detects transient peaks in an energy envelope using a moving average multiplier threshold.
pub fn detect_energy_peaks(envelope: &[f32], radius: usize, sensitivity: f32) -> Vec<usize> {
    if envelope.len() < 3 {
        return Vec::new();
    }
    let r = radius.clamp(1, 64);
    let sens = if sensitivity.is_finite() {
        sensitivity.clamp(1.05, 5.0)
    } else {
        1.5
    };
    let mut peaks = Vec::new();
    for i in 1..envelope.len() - 1 {
        let cur = envelope[i];
        if cur <= envelope[i - 1] || cur < envelope[i + 1] {
            continue;
        }
        let lo = i.saturating_sub(r);
        let hi = (i + r + 1).min(envelope.len());
        let avg: f32 = envelope[lo..hi].iter().sum::<f32>() / (hi - lo).max(1) as f32;
        if cur > avg * sens && cur > 1e-4 {
            peaks.push(i);
        }
    }
    peaks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minmax_and_peak_detection() {
        let mut sig = vec![0.05f32; 200];
        sig[100] = 0.9;
        let peaks = compute_minmax_peaks(&sig, 20);
        assert_eq!(peaks.len(), 20);
        assert!(peaks[10].1 >= 0.89);

        let env = compute_energy_envelope(&sig, 8, 8);
        let hits = detect_energy_peaks(&env, 4, 1.8);
        assert!(!hits.is_empty());
    }
}
