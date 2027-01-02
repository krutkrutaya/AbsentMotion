//! Chroma key, luma key, and difference matting operators for RGBA8 buffers.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChromaKeyParams {
    /// Target key color in RGB `[0..255]`.
    pub key_rgb: [u8; 3],
    /// Distance below which pixels are fully transparent (`0.0..=1.0`).
    pub threshold: f32,
    /// Softness ramp width above threshold (`0.01..=1.0`).
    pub softness: f32,
    /// Spill suppression factor (`0.0..=1.0`).
    pub spill_suppression: f32,
}

impl ChromaKeyParams {
    pub fn green_screen() -> Self {
        Self {
            key_rgb: [0, 210, 40],
            threshold: 0.25,
            softness: 0.18,
            spill_suppression: 0.65,
        }
    }

    pub fn blue_screen() -> Self {
        Self {
            key_rgb: [20, 60, 220],
            threshold: 0.25,
            softness: 0.18,
            spill_suppression: 0.65,
        }
    }
}

/// Applies YCbCr chroma keying in-place to an RGBA8 buffer.
pub fn apply_chroma_key(rgba: &mut [u8], params: ChromaKeyParams) {
    let (_, key_cb, key_cr) = rgb_to_ycbcr(
        params.key_rgb[0] as f32 / 255.0,
        params.key_rgb[1] as f32 / 255.0,
        params.key_rgb[2] as f32 / 255.0,
    );
    let thr = if params.threshold.is_finite() {
        params.threshold.clamp(0.0, 1.0)
    } else {
        0.25
    };
    let soft = if params.softness.is_finite() {
        params.softness.clamp(0.005, 1.0)
    } else {
        0.15
    };
    let spill = if params.spill_suppression.is_finite() {
        params.spill_suppression.clamp(0.0, 1.0)
    } else {
        0.0
    };

    for px in rgba.chunks_exact_mut(4) {
        let r = px[0] as f32 / 255.0;
        let g = px[1] as f32 / 255.0;
        let b = px[2] as f32 / 255.0;
        let (_, cb, cr) = rgb_to_ycbcr(r, g, b);
        let dist = ((cb - key_cb).powi(2) + (cr - key_cr).powi(2)).sqrt();
        let matte = smoothstep(thr, thr + soft, dist);
        let new_a = (px[3] as f32 * matte).round().clamp(0.0, 255.0) as u8;
        px[3] = new_a;

        if spill > 0.01 && matte < 0.99 {
            let mix = (1.0 - matte) * spill;
            let gray = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            px[0] = ((r + (gray - r) * mix) * 255.0).round().clamp(0.0, 255.0) as u8;
            px[1] = ((g + (gray - g) * mix) * 255.0).round().clamp(0.0, 255.0) as u8;
            px[2] = ((b + (gray - b) * mix) * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }
}

/// Applies luminance keying in-place (keys out dark values when `invert == false`).
pub fn apply_luma_key(rgba: &mut [u8], low: f32, high: f32, invert: bool) {
    let lo = low.clamp(0.0, 1.0);
    let hi = high.clamp(lo + 0.005, 1.0);
    for px in rgba.chunks_exact_mut(4) {
        let luma = (0.2126 * px[0] as f32 + 0.7152 * px[1] as f32 + 0.0722 * px[2] as f32) / 255.0;
        let mut matte = smoothstep(lo, hi, luma);
        if invert {
            matte = 1.0 - matte;
        }
        px[3] = (px[3] as f32 * matte).round().clamp(0.0, 255.0) as u8;
    }
}

fn rgb_to_ycbcr(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let y = 0.299 * r + 0.587 * g + 0.114 * b;
    let cb = 0.5 - 0.168_736 * r - 0.331_264 * g + 0.5 * b;
    let cr = 0.5 + 0.5 * r - 0.418_688 * g - 0.081_312 * b;
    (y, cb, cr)
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let span = (edge1 - edge0).max(1e-5);
    let t = ((x - edge0) / span).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn green_screen_keys_green_and_keeps_red() {
        let mut buf = vec![0, 210, 40, 255, 220, 30, 30, 255];
        apply_chroma_key(&mut buf, ChromaKeyParams::green_screen());
        assert_eq!(buf[3], 0);
        assert!(buf[7] > 200);
    }

    #[test]
    fn luma_key_removes_black() {
        let mut buf = vec![0, 0, 0, 255, 255, 255, 255, 255];
        apply_luma_key(&mut buf, 0.2, 0.5, false);
        assert_eq!(buf[3], 0);
        assert_eq!(buf[7], 255);
    }
}
