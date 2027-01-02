//! Software RGBA8 image filter kernels used by CPU fallback rendering and thumbnails.

use crate::FrameBuffer;

/// Applies a separable Gaussian blur with radius in pixels (clamped to `[0, 64]`).
pub fn gaussian_blur(src: &FrameBuffer, radius: f32) -> FrameBuffer {
    if src.width == 0 || src.height == 0 || !radius.is_finite() || radius <= 0.1 {
        return src.clone();
    }
    let sigma = (radius * 0.5).clamp(0.25, 32.0);
    let half = (radius.ceil() as usize).clamp(1, 64);
    let kernel = build_gaussian_kernel(half, sigma);

    let mut tmp = FrameBuffer::new(src.width, src.height);
    let mut dst = FrameBuffer::new(src.width, src.height);
    let w = src.width as usize;
    let h = src.height as usize;

    // Horizontal pass.
    for y in 0..h {
        for x in 0..w {
            let mut acc = [0.0f32; 4];
            for (k_idx, &weight) in kernel.iter().enumerate() {
                let offset = k_idx as isize - half as isize;
                let sx = (x as isize + offset).clamp(0, w as isize - 1) as usize;
                let i = (y * w + sx) * 4;
                for c in 0..4 {
                    acc[c] += src.rgba[i + c] as f32 * weight;
                }
            }
            let o = (y * w + x) * 4;
            for c in 0..4 {
                tmp.rgba[o + c] = acc[c].round().clamp(0.0, 255.0) as u8;
            }
        }
    }

    // Vertical pass.
    for y in 0..h {
        for x in 0..w {
            let mut acc = [0.0f32; 4];
            for (k_idx, &weight) in kernel.iter().enumerate() {
                let offset = k_idx as isize - half as isize;
                let sy = (y as isize + offset).clamp(0, h as isize - 1) as usize;
                let i = (sy * w + x) * 4;
                for c in 0..4 {
                    acc[c] += tmp.rgba[i + c] as f32 * weight;
                }
            }
            let o = (y * w + x) * 4;
            for c in 0..4 {
                dst.rgba[o + c] = acc[c].round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    dst
}

fn build_gaussian_kernel(half: usize, sigma: f32) -> Vec<f32> {
    let size = half * 2 + 1;
    let mut k = Vec::with_capacity(size);
    let denom = 2.0 * sigma * sigma;
    let mut sum = 0.0f32;
    for i in 0..size {
        let d = i as f32 - half as f32;
        let v = (-(d * d) / denom).exp();
        k.push(v);
        sum += v;
    }
    if sum > 1e-6 {
        for v in &mut k {
            *v /= sum;
        }
    }
    k
}

/// Applies a 3x3 convolution kernel to RGB channels, preserving alpha.
pub fn convolve_3x3(src: &FrameBuffer, kernel: [f32; 9], bias: f32) -> FrameBuffer {
    let mut dst = src.clone();
    let w = src.width as usize;
    let h = src.height as usize;
    if w == 0 || h == 0 {
        return dst;
    }
    for y in 0..h {
        for x in 0..w {
            let mut acc = [bias; 3];
            for ky in 0..3 {
                let sy = (y as isize + ky as isize - 1).clamp(0, h as isize - 1) as usize;
                for kx in 0..3 {
                    let sx = (x as isize + kx as isize - 1).clamp(0, w as isize - 1) as usize;
                    let weight = kernel[ky * 3 + kx];
                    let i = (sy * w + sx) * 4;
                    acc[0] += src.rgba[i] as f32 * weight;
                    acc[1] += src.rgba[i + 1] as f32 * weight;
                    acc[2] += src.rgba[i + 2] as f32 * weight;
                }
            }
            let o = (y * w + x) * 4;
            dst.rgba[o] = acc[0].round().clamp(0.0, 255.0) as u8;
            dst.rgba[o + 1] = acc[1].round().clamp(0.0, 255.0) as u8;
            dst.rgba[o + 2] = acc[2].round().clamp(0.0, 255.0) as u8;
        }
    }
    dst
}

pub fn sharpen(src: &FrameBuffer, amount: f32) -> FrameBuffer {
    let a = if amount.is_finite() {
        amount.clamp(0.0, 4.0)
    } else {
        0.0
    };
    convolve_3x3(
        src,
        [0.0, -a, 0.0, -a, 1.0 + 4.0 * a, -a, 0.0, -a, 0.0],
        0.0,
    )
}

/// Applies a 4x5 RGBA color matrix (row-major, translation in 0..255 units).
pub fn apply_color_matrix(buf: &mut FrameBuffer, m: [f32; 20]) {
    for px in buf.rgba.chunks_exact_mut(4) {
        let r = px[0] as f32;
        let g = px[1] as f32;
        let b = px[2] as f32;
        let a = px[3] as f32;
        px[0] = (m[0] * r + m[1] * g + m[2] * b + m[3] * a + m[4])
            .round()
            .clamp(0.0, 255.0) as u8;
        px[1] = (m[5] * r + m[6] * g + m[7] * b + m[8] * a + m[9])
            .round()
            .clamp(0.0, 255.0) as u8;
        px[2] = (m[10] * r + m[11] * g + m[12] * b + m[13] * a + m[14])
            .round()
            .clamp(0.0, 255.0) as u8;
        px[3] = (m[15] * r + m[16] * g + m[17] * b + m[18] * a + m[19])
            .round()
            .clamp(0.0, 255.0) as u8;
    }
}

/// Applies radial vignette darkening (`strength` in `[0, 1]`, `softness` in `[0.05, 1]`).
pub fn apply_vignette(buf: &mut FrameBuffer, strength: f32, softness: f32) {
    let w = buf.width as f32;
    let h = buf.height as f32;
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let st = if strength.is_finite() {
        strength.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let sf = if softness.is_finite() {
        softness.clamp(0.05, 1.0)
    } else {
        0.5
    };
    let cx = w * 0.5;
    let cy = h * 0.5;
    let inv_r = 1.0 / (cx * cx + cy * cy).sqrt().max(1e-4);

    for y in 0..buf.height {
        let dy = y as f32 - cy;
        for x in 0..buf.width {
            let dx = x as f32 - cx;
            let dist = (dx * dx + dy * dy).sqrt() * inv_r;
            let edge = ((dist - (1.0 - sf)) / sf).clamp(0.0, 1.0);
            let smooth = edge * edge * (3.0 - 2.0 * edge);
            let gain = 1.0 - st * smooth;
            let i = ((y * buf.width + x) * 4) as usize;
            buf.rgba[i] = (buf.rgba[i] as f32 * gain).round().clamp(0.0, 255.0) as u8;
            buf.rgba[i + 1] = (buf.rgba[i + 1] as f32 * gain).round().clamp(0.0, 255.0) as u8;
            buf.rgba[i + 2] = (buf.rgba[i + 2] as f32 * gain).round().clamp(0.0, 255.0) as u8;
        }
    }
}

/// Shifts red and blue channels horizontally by `offset_px`.
pub fn chromatic_aberration(src: &FrameBuffer, offset_px: i32) -> FrameBuffer {
    let mut dst = src.clone();
    let w = src.width as isize;
    let h = src.height as usize;
    let shift = offset_px.clamp(-64, 64) as isize;
    if shift == 0 || w == 0 || h == 0 {
        return dst;
    }
    for y in 0..h {
        for x in 0..w {
            let rx = (x - shift).clamp(0, w - 1) as usize;
            let bx = (x + shift).clamp(0, w - 1) as usize;
            let o = (y * w as usize + x as usize) * 4;
            dst.rgba[o] = src.rgba[(y * w as usize + rx) * 4];
            dst.rgba[o + 2] = src.rgba[(y * w as usize + bx) * 4 + 2];
        }
    }
    dst
}

/// Reduces RGB channels to `levels` discrete steps (`[2, 256]`).
pub fn posterize(buf: &mut FrameBuffer, levels: u8) {
    let lv = (levels.max(2) - 1) as f32;
    for px in buf.rgba.chunks_exact_mut(4) {
        for c in 0..3 {
            let v = px[c] as f32 / 255.0;
            px[c] = ((v * lv).round() / lv * 255.0).clamp(0.0, 255.0) as u8;
        }
    }
}

/// Deterministic film grain using integer hash noise.
pub fn apply_grain(buf: &mut FrameBuffer, amount: f32, seed: u32) {
    let amt = if amount.is_finite() {
        amount.clamp(0.0, 1.0) * 64.0
    } else {
        0.0
    };
    if amt <= 0.01 {
        return;
    }
    for (idx, px) in buf.rgba.chunks_exact_mut(4).enumerate() {
        let mut h = (idx as u32).wrapping_mul(0x9E37_79B1).wrapping_add(seed);
        h ^= h >> 15;
        h = h.wrapping_mul(0x2C1B_3C6D);
        h ^= h >> 12;
        let n = ((h & 0xFFFF) as f32 / 32767.5) - 1.0;
        let delta = n * amt;
        px[0] = (px[0] as f32 + delta).round().clamp(0.0, 255.0) as u8;
        px[1] = (px[1] as f32 + delta).round().clamp(0.0, 255.0) as u8;
        px[2] = (px[2] as f32 + delta).round().clamp(0.0, 255.0) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gaussian_blur_spreads_center_pixel() {
        let mut fb = FrameBuffer::new(15, 15);
        fb.set_pixel(7, 7, [255, 255, 255, 255]);
        let blurred = gaussian_blur(&fb, 3.0);
        assert!(blurred.pixel(7, 7)[0] < 255);
        assert!(blurred.pixel(8, 7)[0] > 0);
    }

    #[test]
    fn vignette_darkens_corners_more_than_center() {
        let mut fb = FrameBuffer::new(32, 32);
        for px in fb.rgba.chunks_exact_mut(4) {
            px.copy_from_slice(&[200, 200, 200, 255]);
        }
        apply_vignette(&mut fb, 0.8, 0.6);
        assert!(fb.pixel(16, 16)[0] > fb.pixel(0, 0)[0]);
    }
}
