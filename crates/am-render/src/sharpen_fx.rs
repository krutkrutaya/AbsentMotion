//! Unsharp mask, high-pass sharpening, and clarity enhancement filters for RGBA8 frames.

use crate::soft_fx::gaussian_blur;
use crate::FrameBuffer;

/// Applies an unsharp mask (`amount` in `[0.0, 4.0]`, `threshold` in `[0..255]`).
pub fn unsharp_mask(src: &FrameBuffer, radius_px: f32, amount: f32, threshold: u8) -> FrameBuffer {
    let amt = if amount.is_finite() {
        amount.clamp(0.0, 4.0)
    } else {
        0.0
    };
    if amt <= 0.001 {
        return src.clone();
    }
    let blurred = gaussian_blur(src, radius_px);
    let mut dst = src.clone();
    let thr = threshold as i32;
    for (dp, bp) in dst
        .rgba
        .chunks_exact_mut(4)
        .zip(blurred.rgba.chunks_exact(4))
    {
        for c in 0..3 {
            let diff = dp[c] as i32 - bp[c] as i32;
            if diff.abs() >= thr {
                let v = dp[c] as f32 + diff as f32 * amt;
                dp[c] = v.round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    dst
}

/// High-pass detail filter centered around neutral mid-gray (`128`).
pub fn high_pass(src: &FrameBuffer, radius_px: f32) -> FrameBuffer {
    let blurred = gaussian_blur(src, radius_px);
    let mut dst = src.clone();
    for (dp, bp) in dst
        .rgba
        .chunks_exact_mut(4)
        .zip(blurred.rgba.chunks_exact(4))
    {
        for c in 0..3 {
            let v = (dp[c] as i32 - bp[c] as i32 + 128).clamp(0, 255);
            dp[c] = v as u8;
        }
    }
    dst
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsharp_mask_boosts_edge_contrast() {
        let mut fb = FrameBuffer::new(12, 12);
        for y in 0..12 {
            for x in 6..12 {
                fb.set_pixel(x, y, [200, 200, 200, 255]);
            }
        }
        let sharp = unsharp_mask(&fb, 2.0, 1.5, 0);
        assert!(sharp.pixel(6, 6)[0] > fb.pixel(6, 6)[0]);
        let hp = high_pass(&fb, 2.0);
        assert!(hp.pixel(0, 0)[0] >= 125 && hp.pixel(0, 0)[0] <= 131);
    }
}
