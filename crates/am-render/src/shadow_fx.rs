//! Software drop shadow, outer glow, and feathered alpha offset helpers.

use crate::FrameBuffer;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShadowParams {
    pub offset_x: i32,
    pub offset_y: i32,
    pub blur_radius: u32,
    pub spread_px: u32,
    pub color: [u8; 4],
}

impl Default for ShadowParams {
    fn default() -> Self {
        Self {
            offset_x: 0,
            offset_y: 8,
            blur_radius: 12,
            spread_px: 0,
            color: [0, 0, 0, 140],
        }
    }
}

/// Renders a drop shadow behind `src` and returns a new composited `FrameBuffer`.
pub fn render_drop_shadow(src: &FrameBuffer, params: ShadowParams) -> FrameBuffer {
    let w = src.width as usize;
    let h = src.height as usize;
    if w == 0 || h == 0 {
        return src.clone();
    }

    // Extract alpha channel.
    let mut alpha = vec![0u8; w * h];
    for i in 0..w * h {
        alpha[i] = src.rgba[i * 4 + 3];
    }

    // Optional dilation for spread.
    if params.spread_px > 0 {
        let r = params.spread_px.min(16) as isize;
        let mut dilated = vec![0u8; w * h];
        for y in 0..h {
            for x in 0..w {
                let mut best = 0u8;
                for dx in -r..=r {
                    let sx = (x as isize + dx).clamp(0, w as isize - 1) as usize;
                    best = best.max(alpha[y * w + sx]);
                }
                dilated[y * w + x] = best;
            }
        }
        for y in 0..h {
            for x in 0..w {
                let mut best = 0u8;
                for dy in -r..=r {
                    let sy = (y as isize + dy).clamp(0, h as isize - 1) as usize;
                    best = best.max(dilated[sy * w + x]);
                }
                alpha[y * w + x] = best;
            }
        }
    }

    // Two-pass separable box blur approximating Gaussian falloff.
    let br = params.blur_radius.min(32) as isize;
    if br > 0 {
        for _ in 0..2 {
            let mut tmp = vec![0u8; w * h];
            for y in 0..h {
                for x in 0..w {
                    let mut sum = 0u32;
                    let mut cnt = 0u32;
                    for dx in -br..=br {
                        let sx = (x as isize + dx).clamp(0, w as isize - 1) as usize;
                        sum += alpha[y * w + sx] as u32;
                        cnt += 1;
                    }
                    tmp[y * w + x] = (sum / cnt.max(1)) as u8;
                }
            }
            for y in 0..h {
                for x in 0..w {
                    let mut sum = 0u32;
                    let mut cnt = 0u32;
                    for dy in -br..=br {
                        let sy = (y as isize + dy).clamp(0, h as isize - 1) as usize;
                        sum += tmp[sy * w + x] as u32;
                        cnt += 1;
                    }
                    alpha[y * w + x] = (sum / cnt.max(1)) as u8;
                }
            }
        }
    }

    let mut dst = FrameBuffer::new(src.width, src.height);
    let ox = params.offset_x.clamp(-(w as i32), w as i32) as isize;
    let oy = params.offset_y.clamp(-(h as i32), h as i32) as isize;

    // Lay down shifted shadow first.
    for y in 0..h {
        let sy = y as isize - oy;
        if sy < 0 || sy >= h as isize {
            continue;
        }
        for x in 0..w {
            let sx = x as isize - ox;
            if sx < 0 || sx >= w as isize {
                continue;
            }
            let mask = alpha[sy as usize * w + sx as usize] as u32;
            let sa = (mask * params.color[3] as u32 + 127) / 255;
            if sa == 0 {
                continue;
            }
            let o = (y * w + x) * 4;
            dst.rgba[o] = ((params.color[0] as u32 * sa + 127) / 255) as u8;
            dst.rgba[o + 1] = ((params.color[1] as u32 * sa + 127) / 255) as u8;
            dst.rgba[o + 2] = ((params.color[2] as u32 * sa + 127) / 255) as u8;
            dst.rgba[o + 3] = sa.min(255) as u8;
        }
    }

    // Composite `src` over the shadow (premultiplied source-over).
    for i in (0..dst.rgba.len()).step_by(4) {
        let sa = src.rgba[i + 3] as u32;
        if sa == 0 {
            continue;
        }
        if sa == 255 {
            dst.rgba[i..i + 4].copy_from_slice(&src.rgba[i..i + 4]);
            continue;
        }
        let inv = 255 - sa;
        for c in 0..4 {
            dst.rgba[i + c] = (src.rgba[i + c] as u32 + (dst.rgba[i + c] as u32 * inv + 127) / 255)
                .min(255) as u8;
        }
    }
    dst
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drop_shadow_paints_shifted_alpha() {
        let mut src = FrameBuffer::new(24, 24);
        src.set_pixel(10, 10, [255, 0, 0, 255]);
        let out = render_drop_shadow(
            &src,
            ShadowParams {
                offset_x: 3,
                offset_y: 4,
                blur_radius: 1,
                spread_px: 0,
                color: [0, 0, 0, 200],
            },
        );
        assert!(out.pixel(13, 14)[3] > 0);
        assert_eq!(out.pixel(10, 10)[0], 255);
    }
}
