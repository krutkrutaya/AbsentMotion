//! Software bloom / glow effect: luminance bright-pass, Gaussian blur, and additive/screen blend.

use crate::soft_fx::gaussian_blur;
use crate::FrameBuffer;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlowParams {
    /// Luminance threshold (`0.0..=1.0`) above which pixels contribute to the halo.
    pub threshold: f32,
    pub radius_px: f32,
    pub intensity: f32,
    pub tint_rgb: [f32; 3],
}

impl Default for GlowParams {
    fn default() -> Self {
        Self {
            threshold: 0.65,
            radius_px: 8.0,
            intensity: 1.0,
            tint_rgb: [1.0, 1.0, 1.0],
        }
    }
}

/// Extracts bright pixels exceeding `threshold` into a new `FrameBuffer`.
pub fn extract_bright_pass(src: &FrameBuffer, threshold: f32) -> FrameBuffer {
    let thr = if threshold.is_finite() {
        threshold.clamp(0.0, 1.0)
    } else {
        0.7
    };
    let mut out = FrameBuffer::new(src.width, src.height);
    for (sp, dp) in src.rgba.chunks_exact(4).zip(out.rgba.chunks_exact_mut(4)) {
        let luma = (0.2126 * sp[0] as f32 + 0.7152 * sp[1] as f32 + 0.0722 * sp[2] as f32) / 255.0;
        if luma > thr {
            let knee = ((luma - thr) / (1.0 - thr).max(0.05)).clamp(0.0, 1.0);
            dp[0] = (sp[0] as f32 * knee).round().clamp(0.0, 255.0) as u8;
            dp[1] = (sp[1] as f32 * knee).round().clamp(0.0, 255.0) as u8;
            dp[2] = (sp[2] as f32 * knee).round().clamp(0.0, 255.0) as u8;
            dp[3] = sp[3];
        }
    }
    out
}

/// Applies bloom/glow over `src` by blurring bright regions and additively compositing.
pub fn render_glow(src: &FrameBuffer, params: GlowParams) -> FrameBuffer {
    let bright = extract_bright_pass(src, params.threshold);
    let halo = gaussian_blur(&bright, params.radius_px);
    let gain = if params.intensity.is_finite() {
        params.intensity.clamp(0.0, 5.0)
    } else {
        1.0
    };
    let mut dst = src.clone();
    for (dp, hp) in dst.rgba.chunks_exact_mut(4).zip(halo.rgba.chunks_exact(4)) {
        for c in 0..3 {
            let add = hp[c] as f32 * gain * params.tint_rgb[c].clamp(0.0, 2.0);
            dp[c] = (dp[c] as f32 + add).round().clamp(0.0, 255.0) as u8;
        }
    }
    dst
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glow_adds_halo_around_bright_center() {
        let mut fb = FrameBuffer::new(16, 16);
        fb.set_pixel(8, 8, [255, 255, 255, 255]);
        let glowed = render_glow(
            &fb,
            GlowParams {
                threshold: 0.5,
                radius_px: 3.0,
                intensity: 1.5,
                tint_rgb: [1.0, 1.0, 1.0],
            },
        );
        assert!(glowed.pixel(9, 8)[0] > 0);
    }
}
