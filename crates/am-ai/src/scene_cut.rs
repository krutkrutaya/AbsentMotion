//! Histogram-difference scene-cut detector for automatic shot splitting.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneCutConfig {
    /// Mean normalized L1 histogram difference threshold in `(0, 2]`.
    pub threshold: f32,
    /// Minimum spacing between consecutive cuts in milliseconds.
    pub min_shot_ms: i32,
}

impl Default for SceneCutConfig {
    fn default() -> Self {
        Self {
            threshold: 0.45,
            min_shot_ms: 400,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneCutEvent {
    pub frame_index: usize,
    pub time_ms: i32,
    pub score: f32,
}

/// Compute a 32-bin normalized luma histogram from an 8-bit grayscale frame.
pub fn luma_histogram_32(luma: &[u8]) -> [f32; 32] {
    let mut hist = [0u32; 32];
    if luma.is_empty() {
        return [0.0; 32];
    }
    for &v in luma {
        let bin = (v >> 3) as usize;
        hist[bin] = hist[bin].saturating_add(1);
    }
    let inv = 1.0 / luma.len() as f32;
    let mut out = [0.0f32; 32];
    for i in 0..32 {
        out[i] = hist[i] as f32 * inv;
    }
    out
}

/// Compute L1 distance between two normalized 32-bin histograms (in `[0, 2]`).
pub fn histogram_diff(a: &[f32; 32], b: &[f32; 32]) -> f32 {
    let mut sum = 0.0f32;
    for i in 0..32 {
        sum += (a[i] - b[i]).abs();
    }
    sum
}

/// Detect shot boundaries across a sequence of `(time_ms, histogram)` frames.
pub fn detect_scene_cuts(
    frames: &[(i32, [f32; 32])],
    config: SceneCutConfig,
) -> Vec<SceneCutEvent> {
    if frames.len() < 2 {
        return Vec::new();
    }
    let thresh = config.threshold.clamp(0.01, 2.0);
    let min_gap = config.min_shot_ms.max(0);
    let mut cuts = Vec::new();
    let mut last_cut_ms: Option<i32> = None;

    for i in 1..frames.len() {
        let score = histogram_diff(&frames[i - 1].1, &frames[i].1);
        let t = frames[i].0;
        let far_enough = last_cut_ms.is_none_or(|prev| t.saturating_sub(prev) >= min_gap);
        if score >= thresh && far_enough {
            cuts.push(SceneCutEvent {
                frame_index: i,
                time_ms: t,
                score,
            });
            last_cut_ms = Some(t);
        }
    }
    cuts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_hard_cut_and_respects_min_shot_gap() {
        let dark = luma_histogram_32(&[10u8; 64]);
        let bright = luma_histogram_32(&[240u8; 64]);
        let seq = vec![
            (0, dark),
            (100, dark),
            (200, bright),
            (300, dark), // suppressed by min_shot_ms=400
            (800, bright),
        ];
        let cuts = detect_scene_cuts(&seq, SceneCutConfig::default());
        assert_eq!(cuts.len(), 2);
        assert_eq!(cuts[0].frame_index, 2);
        assert_eq!(cuts[1].frame_index, 4);
    }
}
