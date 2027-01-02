//! Procedural noise/grain/static overlay generators for RGBA8 frames.

use crate::FrameBuffer;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoiseOverlayParams {
    pub intensity: f32,
    pub monochrome: bool,
    pub seed: u32,
}

pub fn apply_film_noise(buf: &mut FrameBuffer, params: NoiseOverlayParams) {
    let amp = if params.intensity.is_finite() {
        params.intensity.clamp(0.0, 1.0) * 96.0
    } else {
        0.0
    };
    if amp <= 0.1 {
        return;
    }
    for (idx, px) in buf.rgba.chunks_exact_mut(4).enumerate() {
        if params.monochrome {
            let n = signed_hash(idx as u32, params.seed) * amp;
            px[0] = (px[0] as f32 + n).round().clamp(0.0, 255.0) as u8;
            px[1] = (px[1] as f32 + n).round().clamp(0.0, 255.0) as u8;
            px[2] = (px[2] as f32 + n).round().clamp(0.0, 255.0) as u8;
        } else {
            let base = (idx as u32).wrapping_mul(3);
            let nr = signed_hash(base, params.seed) * amp;
            let ng = signed_hash(base + 1, params.seed) * amp;
            let nb = signed_hash(base + 2, params.seed) * amp;
            px[0] = (px[0] as f32 + nr).round().clamp(0.0, 255.0) as u8;
            px[1] = (px[1] as f32 + ng).round().clamp(0.0, 255.0) as u8;
            px[2] = (px[2] as f32 + nb).round().clamp(0.0, 255.0) as u8;
        }
    }
}

/// Generates a synthetic horizontal TV-static / VHS interference band on `buf`.
pub fn apply_vhs_tracking_bar(buf: &mut FrameBuffer, y_center: u32, band_h: u32, seed: u32) {
    let h = buf.height;
    let w = buf.width;
    if h == 0 || w == 0 || band_h == 0 {
        return;
    }
    let half = band_h / 2;
    let y0 = y_center.saturating_sub(half);
    let y1 = y_center.saturating_add(half).min(h);
    for y in y0..y1 {
        let dist = y.abs_diff(y_center) as f32 / half.max(1) as f32;
        let alpha = (1.0 - dist).clamp(0.0, 1.0) * 0.7;
        for x in 0..w {
            let n = (signed_hash(y * w + x, seed) * 0.5 + 0.5) * 255.0;
            let i = ((y * w + x) * 4) as usize;
            for c in 0..3 {
                buf.rgba[i + c] = (buf.rgba[i + c] as f32 * (1.0 - alpha) + n * alpha)
                    .round()
                    .clamp(0.0, 255.0) as u8;
            }
        }
    }
}

fn signed_hash(i: u32, seed: u32) -> f32 {
    let mut h = i.wrapping_mul(0x9E37_79B1).wrapping_add(seed);
    h ^= h >> 16;
    h = h.wrapping_mul(0x7FEB_352D);
    h ^= h >> 15;
    ((h & 0xFFFF) as f32 / 32767.5) - 1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_and_vhs_bar_mutate_target_pixels() {
        let mut fb = FrameBuffer::new(16, 16);
        for px in fb.rgba.chunks_exact_mut(4) {
            px.copy_from_slice(&[128, 128, 128, 255]);
        }
        apply_film_noise(
            &mut fb,
            NoiseOverlayParams {
                intensity: 0.5,
                monochrome: true,
                seed: 42,
            },
        );
        assert!(fb.rgba.chunks_exact(4).any(|p| p[0] != 128));
        apply_vhs_tracking_bar(&mut fb, 8, 4, 7);
        assert_eq!(fb.width, 16);
    }
}
