//! Audio waveform envelope extraction and onset energy detection.
//!
//! Ported conceptually from `shared/kotlin/app/absentmotion/audio/{Waveform,Beats}.kt`.

/// Peak and RMS amplitude pair for one timeline bucket.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WaveformBucket {
    pub peak: f32,
    pub rms: f32,
}

/// Downsample mono PCM samples (`-1.0..=1.0`) into `buckets` amplitude bins.
pub fn compute_waveform(samples: &[f32], buckets: usize) -> Vec<WaveformBucket> {
    if samples.is_empty() || buckets == 0 {
        return Vec::new();
    }
    let count = buckets.min(samples.len());
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let start = i * samples.len() / count;
        let end = ((i + 1) * samples.len() / count)
            .max(start + 1)
            .min(samples.len());
        let mut peak = 0.0f32;
        let mut sum_sq = 0.0f64;
        let mut valid = 0usize;
        for &s in &samples[start..end] {
            if !s.is_finite() {
                continue;
            }
            let v = s.clamp(-1.0, 1.0);
            peak = peak.max(v.abs());
            sum_sq += (v as f64) * (v as f64);
            valid += 1;
        }
        let rms = if valid == 0 {
            0.0
        } else {
            (sum_sq / valid as f64).sqrt() as f32
        };
        out.push(WaveformBucket { peak, rms });
    }
    out
}

/// Detect simple energy onset timestamps in milliseconds from a waveform envelope.
pub fn detect_onsets(
    waveform: &[WaveformBucket],
    bucket_ms: f32,
    threshold_ratio: f32,
    min_gap_ms: i32,
) -> Vec<i32> {
    if waveform.len() < 3 || !bucket_ms.is_finite() || bucket_ms <= 0.0 {
        return Vec::new();
    }
    let avg_rms: f32 = waveform.iter().map(|b| b.rms).sum::<f32>() / waveform.len() as f32;
    let thresh = avg_rms * threshold_ratio.max(1.0);
    let gap = min_gap_ms.max(0);
    let mut onsets = Vec::new();
    let mut last_ms = i32::MIN / 2;

    for i in 1..(waveform.len() - 1) {
        let cur = waveform[i].rms;
        let prev = waveform[i - 1].rms;
        let next = waveform[i + 1].rms;
        if cur > thresh && cur >= prev && cur >= next {
            let t_ms = (i as f32 * bucket_ms).round() as i32;
            if t_ms.saturating_sub(last_ms) >= gap {
                onsets.push(t_ms);
                last_ms = t_ms;
            }
        }
    }
    onsets
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waveform_and_onset_detection() {
        let mut pcm = vec![0.02f32; 1000];
        for i in 200..220 {
            pcm[i] = 0.9;
        }
        for i in 600..620 {
            pcm[i] = 0.95;
        }
        let wf = compute_waveform(&pcm, 50);
        assert_eq!(wf.len(), 50);
        assert!(wf.iter().any(|b| b.peak > 0.85));

        let onsets = detect_onsets(&wf, 20.0, 2.0, 100);
        assert_eq!(onsets.len(), 2);
    }
}
