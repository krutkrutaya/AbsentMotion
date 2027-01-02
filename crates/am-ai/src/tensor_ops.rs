//! Image tensor pre/post-processing utilities for AI pipelines:
//! RGBA8 <-> NCHW f32 conversion, bilinear resize, alpha feathering, and chroma despill.

#[derive(Debug, Clone, PartialEq)]
pub struct ImageTensor {
    pub width: usize,
    pub height: usize,
    /// Planar RGB float data in `NCHW` layout (`[3][height][width]`).
    pub data: Vec<f32>,
}

impl ImageTensor {
    pub fn from_rgba8(
        rgba: &[u8],
        width: usize,
        height: usize,
        mean: [f32; 3],
        std: [f32; 3],
    ) -> Option<Self> {
        let expected = width.checked_mul(height)?.checked_mul(4)?;
        if rgba.len() < expected || width == 0 || height == 0 {
            return None;
        }
        let plane = width.checked_mul(height)?;
        let mut data = vec![0.0f32; plane.checked_mul(3)?];
        let inv_std = [
            if std[0].abs() > 1e-6 {
                1.0 / std[0]
            } else {
                1.0
            },
            if std[1].abs() > 1e-6 {
                1.0 / std[1]
            } else {
                1.0
            },
            if std[2].abs() > 1e-6 {
                1.0 / std[2]
            } else {
                1.0
            },
        ];
        for i in 0..plane {
            let p = i * 4;
            data[i] = (rgba[p] as f32 / 255.0 - mean[0]) * inv_std[0];
            data[plane + i] = (rgba[p + 1] as f32 / 255.0 - mean[1]) * inv_std[1];
            data[plane * 2 + i] = (rgba[p + 2] as f32 / 255.0 - mean[2]) * inv_std[2];
        }
        Some(Self {
            width,
            height,
            data,
        })
    }

    pub fn to_rgba8(&self, mean: [f32; 3], std: [f32; 3]) -> Vec<u8> {
        let plane = self.width * self.height;
        let mut out = vec![255u8; plane * 4];
        for i in 0..plane {
            let r = self.data[i] * std[0] + mean[0];
            let g = self.data[plane + i] * std[1] + mean[1];
            let b = self.data[plane * 2 + i] * std[2] + mean[2];
            out[i * 4] = (r * 255.0).round().clamp(0.0, 255.0) as u8;
            out[i * 4 + 1] = (g * 255.0).round().clamp(0.0, 255.0) as u8;
            out[i * 4 + 2] = (b * 255.0).round().clamp(0.0, 255.0) as u8;
            out[i * 4 + 3] = 255;
        }
        out
    }
}

/// Resizes an RGBA8 buffer using bilinear interpolation.
pub fn resize_rgba_bilinear(
    src: &[u8],
    src_w: usize,
    src_h: usize,
    dst_w: usize,
    dst_h: usize,
) -> Vec<u8> {
    if src_w == 0 || src_h == 0 || dst_w == 0 || dst_h == 0 {
        return Vec::new();
    }
    if src.len() < src_w * src_h * 4 {
        return Vec::new();
    }
    let mut dst = vec![0u8; dst_w * dst_h * 4];
    let x_scale = src_w as f32 / dst_w as f32;
    let y_scale = src_h as f32 / dst_h as f32;

    for dy in 0..dst_h {
        let sy = ((dy as f32 + 0.5) * y_scale - 0.5).clamp(0.0, (src_h - 1) as f32);
        let y0 = sy.floor() as usize;
        let y1 = (y0 + 1).min(src_h - 1);
        let wy = sy - y0 as f32;

        for dx in 0..dst_w {
            let sx = ((dx as f32 + 0.5) * x_scale - 0.5).clamp(0.0, (src_w - 1) as f32);
            let x0 = sx.floor() as usize;
            let x1 = (x0 + 1).min(src_w - 1);
            let wx = sx - x0 as f32;

            let i00 = (y0 * src_w + x0) * 4;
            let i10 = (y0 * src_w + x1) * 4;
            let i01 = (y1 * src_w + x0) * 4;
            let i11 = (y1 * src_w + x1) * 4;
            let o = (dy * dst_w + dx) * 4;

            for c in 0..4 {
                let top = src[i00 + c] as f32 * (1.0 - wx) + src[i10 + c] as f32 * wx;
                let bot = src[i01 + c] as f32 * (1.0 - wx) + src[i11 + c] as f32 * wx;
                dst[o + c] = (top * (1.0 - wy) + bot * wy).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    dst
}

/// Reduces green-screen spill by clamping green to the average of red and blue.
pub fn despill_green(rgba: &mut [u8], strength: f32) {
    let s = if strength.is_finite() {
        strength.clamp(0.0, 1.0)
    } else {
        0.0
    };
    if s <= 0.001 {
        return;
    }
    for px in rgba.chunks_exact_mut(4) {
        let r = px[0] as f32;
        let g = px[1] as f32;
        let b = px[2] as f32;
        let limit = (r + b) * 0.5;
        if g > limit {
            px[1] = (g + (limit - g) * s).round().clamp(0.0, 255.0) as u8;
        }
    }
}

/// Smooths a single-channel alpha matte with a fast box blur pass.
pub fn feather_matte(matte: &[u8], width: usize, height: usize, radius: usize) -> Vec<u8> {
    if width == 0 || height == 0 || matte.len() < width * height || radius == 0 {
        return matte.to_vec();
    }
    let r = radius.min(32) as isize;
    let mut tmp = vec![0u8; width * height];
    let mut out = vec![0u8; width * height];

    for y in 0..height {
        for x in 0..width {
            let mut sum = 0u32;
            let mut cnt = 0u32;
            for dx in -r..=r {
                let sx = (x as isize + dx).clamp(0, width as isize - 1) as usize;
                sum += matte[y * width + sx] as u32;
                cnt += 1;
            }
            tmp[y * width + x] = (sum / cnt.max(1)) as u8;
        }
    }
    for y in 0..height {
        for x in 0..width {
            let mut sum = 0u32;
            let mut cnt = 0u32;
            for dy in -r..=r {
                let sy = (y as isize + dy).clamp(0, height as isize - 1) as usize;
                sum += tmp[sy * width + x] as u32;
                cnt += 1;
            }
            out[y * width + x] = (sum / cnt.max(1)) as u8;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tensor_roundtrip_matches_pixels() {
        let src = vec![255, 128, 0, 255, 0, 64, 255, 255];
        let mean = [0.5, 0.5, 0.5];
        let std = [0.5, 0.5, 0.5];
        let t = ImageTensor::from_rgba8(&src, 2, 1, mean, std).unwrap();
        let back = t.to_rgba8(mean, std);
        assert_eq!(back, src);
    }

    #[test]
    fn resize_and_despill_work() {
        let src = vec![
            0, 255, 0, 255, 255, 0, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255,
        ];
        let mut resized = resize_rgba_bilinear(&src, 2, 2, 4, 4);
        assert_eq!(resized.len(), 64);
        despill_green(&mut resized, 1.0);
        assert_eq!(resized[1], 0);
    }
}
