//! Software RGBA8 layer compositor with standard Porter-Duff and Photoshop blend modes.

/// Supported software compositing blend modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SoftBlend {
    #[default]
    Normal,
    Multiply,
    Screen,
    Overlay,
    Darken,
    Lighten,
    Add,
    Subtract,
    Difference,
    Exclusion,
    SoftLight,
    HardLight,
}

impl SoftBlend {
    /// Parse a blend mode name (defaults to [`Self::Normal`]).
    pub fn parse(name: &str) -> Self {
        match name.trim().to_ascii_lowercase().as_str() {
            "multiply" => Self::Multiply,
            "screen" => Self::Screen,
            "overlay" => Self::Overlay,
            "darken" => Self::Darken,
            "lighten" => Self::Lighten,
            "add" | "linear_dodge" => Self::Add,
            "subtract" => Self::Subtract,
            "difference" => Self::Difference,
            "exclusion" => Self::Exclusion,
            "soft_light" | "softlight" => Self::SoftLight,
            "hard_light" | "hardlight" => Self::HardLight,
            _ => Self::Normal,
        }
    }

    #[inline]
    fn channel(self, dst: f32, src: f32) -> f32 {
        match self {
            Self::Normal => src,
            Self::Multiply => dst * src,
            Self::Screen => 1.0 - (1.0 - dst) * (1.0 - src),
            Self::Overlay => {
                if dst < 0.5 {
                    2.0 * dst * src
                } else {
                    1.0 - 2.0 * (1.0 - dst) * (1.0 - src)
                }
            }
            Self::Darken => dst.min(src),
            Self::Lighten => dst.max(src),
            Self::Add => (dst + src).min(1.0),
            Self::Subtract => (dst - src).max(0.0),
            Self::Difference => (dst - src).abs(),
            Self::Exclusion => dst + src - 2.0 * dst * src,
            Self::SoftLight => {
                if src <= 0.5 {
                    dst - (1.0 - 2.0 * src) * dst * (1.0 - dst)
                } else {
                    let g = if dst <= 0.25 {
                        ((16.0 * dst - 12.0) * dst + 4.0) * dst
                    } else {
                        dst.sqrt()
                    };
                    dst + (2.0 * src - 1.0) * (g - dst)
                }
            }
            Self::HardLight => {
                if src < 0.5 {
                    2.0 * dst * src
                } else {
                    1.0 - 2.0 * (1.0 - dst) * (1.0 - src)
                }
            }
        }
    }
}

/// Composite a single straight-alpha RGBA8 source pixel over `dst` with `blend` and `opacity`.
#[inline]
pub fn blend_pixel(dst: [u8; 4], src: [u8; 4], blend: SoftBlend, opacity: f32) -> [u8; 4] {
    let op = if opacity.is_finite() {
        opacity.clamp(0.0, 1.0)
    } else {
        1.0
    };
    let sa = (src[3] as f32 / 255.0) * op;
    if sa <= 1e-5 {
        return dst;
    }
    let da = dst[3] as f32 / 255.0;
    let out_a = sa + da * (1.0 - sa);
    if out_a <= 1e-5 {
        return [0, 0, 0, 0];
    }
    let mut out = [0u8; 4];
    for c in 0..3 {
        let sc = src[c] as f32 / 255.0;
        let dc = dst[c] as f32 / 255.0;
        let bc = blend.channel(dc, sc);
        let blended = (1.0 - da) * sc + da * bc;
        let final_c = (sa * blended + da * (1.0 - sa) * dc) / out_a;
        out[c] = (final_c.clamp(0.0, 1.0) * 255.0).round() as u8;
    }
    out[3] = (out_a.clamp(0.0, 1.0) * 255.0).round() as u8;
    out
}

/// Composite `src` RGBA8 buffer over `dst` at `(offset_x, offset_y)`.
#[allow(clippy::too_many_arguments)]
pub fn composite_buffer(
    dst: &mut [u8],
    dst_w: usize,
    dst_h: usize,
    src: &[u8],
    src_w: usize,
    src_h: usize,
    offset_x: isize,
    offset_y: isize,
    blend: SoftBlend,
    opacity: f32,
) {
    let Some(dst_expected) = dst_w.checked_mul(dst_h).and_then(|p| p.checked_mul(4)) else {
        return;
    };
    let Some(src_expected) = src_w.checked_mul(src_h).and_then(|p| p.checked_mul(4)) else {
        return;
    };
    if dst.len() < dst_expected || src.len() < src_expected {
        return;
    }
    for sy in 0..src_h {
        let dy = sy as isize + offset_y;
        if dy < 0 || dy as usize >= dst_h {
            continue;
        }
        for sx in 0..src_w {
            let dx = sx as isize + offset_x;
            if dx < 0 || dx as usize >= dst_w {
                continue;
            }
            let si = (sy * src_w + sx) * 4;
            let di = (dy as usize * dst_w + dx as usize) * 4;
            let dpx = [dst[di], dst[di + 1], dst[di + 2], dst[di + 3]];
            let spx = [src[si], src[si + 1], src[si + 2], src[si + 3]];
            let out = blend_pixel(dpx, spx, blend, opacity);
            dst[di..di + 4].copy_from_slice(&out);
        }
    }
}

/// Apply an 8-bit grayscale alpha mask buffer in-place to an RGBA8 image.
pub fn apply_alpha_mask(rgba: &mut [u8], mask_luma: &[u8], invert: bool) {
    for (px, &m) in rgba.chunks_exact_mut(4).zip(mask_luma.iter()) {
        let f = if invert {
            (255 - m) as f32 / 255.0
        } else {
            m as f32 / 255.0
        };
        px[3] = ((px[3] as f32) * f).round().clamp(0.0, 255.0) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blend_modes_produce_expected_channels() {
        let white = [255, 255, 255, 255];
        let red = [255, 0, 0, 255];
        assert_eq!(blend_pixel(white, red, SoftBlend::Multiply, 1.0), red);
        assert_eq!(blend_pixel(red, white, SoftBlend::Screen, 1.0), white);
        assert_eq!(
            blend_pixel(white, red, SoftBlend::Difference, 1.0),
            [0, 255, 255, 255]
        );
    }

    #[test]
    fn composite_and_alpha_mask_clip_safely() {
        let mut dst = vec![0u8; 4 * 4 * 4];
        let src = vec![255, 128, 0, 255].repeat(4);
        composite_buffer(&mut dst, 4, 4, &src, 2, 2, -1, -1, SoftBlend::Normal, 1.0);
        assert_eq!(&dst[0..4], &[255, 128, 0, 255]);
        apply_alpha_mask(&mut dst, &[128], false);
        assert_eq!(dst[3], 128);
    }
}
