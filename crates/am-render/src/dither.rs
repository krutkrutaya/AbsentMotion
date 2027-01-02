//! Ordered Bayer 4x4 dithering and anti-banding helpers for 8-bit/GIF export.

use crate::FrameBuffer;

const BAYER_4X4: [f32; 16] = [
    0.0 / 16.0,
    8.0 / 16.0,
    2.0 / 16.0,
    10.0 / 16.0,
    12.0 / 16.0,
    4.0 / 16.0,
    14.0 / 16.0,
    6.0 / 16.0,
    3.0 / 16.0,
    11.0 / 16.0,
    1.0 / 16.0,
    9.0 / 16.0,
    15.0 / 16.0,
    7.0 / 16.0,
    13.0 / 16.0,
    5.0 / 16.0,
];

/// Quantizes RGB channels to `levels` per channel using a 4x4 Bayer matrix.
pub fn apply_bayer_dither(buf: &mut FrameBuffer, levels: u8) {
    let w = buf.width as usize;
    let h = buf.height as usize;
    let lv = (levels.max(2) - 1) as f32;
    let spread = 255.0 / lv;

    for y in 0..h {
        let row_off = (y & 3) * 4;
        for x in 0..w {
            let threshold = BAYER_4X4[row_off + (x & 3)] - 0.5;
            let i = (y * w + x) * 4;
            for c in 0..3 {
                let v = buf.rgba[i + c] as f32 + threshold * spread;
                let q = ((v / 255.0).clamp(0.0, 1.0) * lv).round() / lv * 255.0;
                buf.rgba[i + c] = q.round().clamp(0.0, 255.0) as u8;
            }
        }
    }
}

/// Applies subtle triangular blue-noise-like dither (`±1 LSB`) to reduce 8-bit gradient banding.
pub fn deband_rgba8(buf: &mut FrameBuffer, strength: f32) {
    let st = if strength.is_finite() {
        strength.clamp(0.0, 4.0)
    } else {
        1.0
    };
    let w = buf.width as usize;
    for y in 0..buf.height as usize {
        let row_off = (y & 3) * 4;
        for x in 0..w {
            let d = (BAYER_4X4[row_off + (x & 3)] - 0.5) * 2.0 * st;
            let i = (y * w + x) * 4;
            for c in 0..3 {
                buf.rgba[i + c] = (buf.rgba[i + c] as f32 + d).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bayer_dither_quantizes_to_two_levels() {
        let mut fb = FrameBuffer::new(8, 8);
        for px in fb.rgba.chunks_exact_mut(4) {
            px.copy_from_slice(&[128, 128, 128, 255]);
        }
        apply_bayer_dither(&mut fb, 2);
        let whites = fb.rgba.chunks_exact(4).filter(|p| p[0] == 255).count();
        assert!(whites > 16 && whites < 48);
    }
}
