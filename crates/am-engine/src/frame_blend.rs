//! Temporal frame blending, motion-blur subframe accumulation, and onion-skin compositing.

/// Linearly blends two equal-sized RGBA8 frames (`t = 0.0` returns `a`, `t = 1.0` returns `b`).
pub fn blend_frames_rgba8(a: &[u8], b: &[u8], t: f32) -> Vec<u8> {
    let len = a.len().min(b.len());
    let u = if t.is_finite() {
        t.clamp(0.0, 1.0)
    } else {
        0.5
    };
    let inv = 1.0 - u;
    let mut out = vec![0u8; len];
    for i in 0..len {
        out[i] = (a[i] as f32 * inv + b[i] as f32 * u)
            .round()
            .clamp(0.0, 255.0) as u8;
    }
    out
}

/// Averages multiple equal-sized RGBA8 subframes for temporal motion blur.
pub fn accumulate_subframes(frames: &[&[u8]]) -> Vec<u8> {
    if frames.is_empty() {
        return Vec::new();
    }
    let len = frames.iter().map(|f| f.len()).min().unwrap_or(0);
    if len == 0 {
        return Vec::new();
    }
    let mut acc = vec![0u32; len];
    for f in frames {
        for (i, &b) in f.iter().take(len).enumerate() {
            acc[i] += b as u32;
        }
    }
    let n = frames.len() as u32;
    acc.into_iter()
        .map(|s| ((s + n / 2) / n).min(255) as u8)
        .collect()
}

/// Tints an onion-skin reference frame with `tint_rgb` and scales alpha by `opacity`.
pub fn tint_onion_skin(src: &[u8], tint_rgb: [u8; 3], opacity: f32) -> Vec<u8> {
    let op = if opacity.is_finite() {
        opacity.clamp(0.0, 1.0)
    } else {
        0.3
    };
    let mut out = vec![0u8; src.len()];
    for (sp, dp) in src.chunks_exact(4).zip(out.chunks_exact_mut(4)) {
        let luma = (0.2126 * sp[0] as f32 + 0.7152 * sp[1] as f32 + 0.0722 * sp[2] as f32) / 255.0;
        dp[0] = (tint_rgb[0] as f32 * luma).round().clamp(0.0, 255.0) as u8;
        dp[1] = (tint_rgb[1] as f32 * luma).round().clamp(0.0, 255.0) as u8;
        dp[2] = (tint_rgb[2] as f32 * luma).round().clamp(0.0, 255.0) as u8;
        dp[3] = (sp[3] as f32 * op).round().clamp(0.0, 255.0) as u8;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blend_and_accumulate_average_correctly() {
        let a = vec![0, 0, 0, 255];
        let b = vec![200, 100, 50, 255];
        assert_eq!(blend_frames_rgba8(&a, &b, 0.5), vec![100, 50, 25, 255]);
        assert_eq!(accumulate_subframes(&[&a, &b]), vec![100, 50, 25, 255]);
    }
}
