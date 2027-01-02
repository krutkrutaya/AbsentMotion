//! Software RGBA compositing with full Porter-Duff and Photoshop-style blend modes.

use crate::FrameBuffer;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompositeBlend {
    Normal,
    Multiply,
    Screen,
    Overlay,
    Darken,
    Lighten,
    ColorDodge,
    ColorBurn,
    HardLight,
    SoftLight,
    Difference,
    Exclusion,
    Add,
    Subtract,
}

#[inline]
fn blend_channel(mode: CompositeBlend, b: f32, s: f32) -> f32 {
    match mode {
        CompositeBlend::Normal => s,
        CompositeBlend::Multiply => b * s,
        CompositeBlend::Screen => 1.0 - (1.0 - b) * (1.0 - s),
        CompositeBlend::Overlay => {
            if b < 0.5 {
                2.0 * b * s
            } else {
                1.0 - 2.0 * (1.0 - b) * (1.0 - s)
            }
        }
        CompositeBlend::Darken => b.min(s),
        CompositeBlend::Lighten => b.max(s),
        CompositeBlend::ColorDodge => {
            if s >= 1.0 {
                1.0
            } else {
                (b / (1.0 - s)).min(1.0)
            }
        }
        CompositeBlend::ColorBurn => {
            if s <= 0.0 {
                0.0
            } else {
                (1.0 - (1.0 - b) / s).max(0.0)
            }
        }
        CompositeBlend::HardLight => {
            if s < 0.5 {
                2.0 * b * s
            } else {
                1.0 - 2.0 * (1.0 - b) * (1.0 - s)
            }
        }
        CompositeBlend::SoftLight => {
            if s <= 0.5 {
                b - (1.0 - 2.0 * s) * b * (1.0 - b)
            } else {
                let d = if b <= 0.25 {
                    ((16.0 * b - 12.0) * b + 4.0) * b
                } else {
                    b.sqrt()
                };
                b + (2.0 * s - 1.0) * (d - b)
            }
        }
        CompositeBlend::Difference => (b - s).abs(),
        CompositeBlend::Exclusion => b + s - 2.0 * b * s,
        CompositeBlend::Add => (b + s).min(1.0),
        CompositeBlend::Subtract => (b - s).max(0.0),
    }
}

/// Composite `src` onto `dst` at integer offset `(ox, oy)` using straight RGBA and `opacity`.
pub fn composite_layer(
    dst: &mut FrameBuffer,
    src: &FrameBuffer,
    ox: i32,
    oy: i32,
    mode: CompositeBlend,
    opacity: f32,
) {
    let op = if opacity.is_finite() {
        opacity.clamp(0.0, 1.0)
    } else {
        0.0
    };
    if op <= 0.0 {
        return;
    }
    let dw = dst.width as i32;
    let dh = dst.height as i32;
    for sy in 0..src.height as i32 {
        let dy = sy.saturating_add(oy);
        if dy < 0 || dy >= dh {
            continue;
        }
        for sx in 0..src.width as i32 {
            let dx = sx.saturating_add(ox);
            if dx < 0 || dx >= dw {
                continue;
            }
            let sp = src.pixel(sx as u32, sy as u32);
            let sa = (sp[3] as f32 / 255.0) * op;
            if sa <= 0.0 {
                continue;
            }
            let dp = dst.pixel(dx as u32, dy as u32);
            let da = dp[3] as f32 / 255.0;
            let oa = sa + da * (1.0 - sa);
            if oa <= 1e-6 {
                continue;
            }
            let mut out = [0u8; 4];
            for c in 0..3 {
                let b = dp[c] as f32 / 255.0;
                let s = sp[c] as f32 / 255.0;
                let blended = blend_channel(mode, b, s).clamp(0.0, 1.0);
                let mix = (1.0 - da) * s + da * blended;
                let val = (sa * mix + da * (1.0 - sa) * b) / oa;
                out[c] = (val.clamp(0.0, 1.0) * 255.0).round() as u8;
            }
            out[3] = (oa.clamp(0.0, 1.0) * 255.0).round() as u8;
            dst.set_pixel(dx as u32, dy as u32, out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiply_and_screen_behave_as_expected() {
        let mut dst = FrameBuffer::new(2, 2);
        let mut src = FrameBuffer::new(2, 2);
        dst.set_pixel(0, 0, [200, 200, 200, 255]);
        src.set_pixel(0, 0, [128, 128, 128, 255]);
        composite_layer(&mut dst, &src, 0, 0, CompositeBlend::Multiply, 1.0);
        let p = dst.pixel(0, 0);
        assert!(p[0] > 90 && p[0] < 110);

        let mut dst2 = FrameBuffer::new(1, 1);
        dst2.set_pixel(0, 0, [100, 100, 100, 255]);
        composite_layer(&mut dst2, &src, 0, 0, CompositeBlend::Screen, 1.0);
        assert!(dst2.pixel(0, 0)[0] > 160);
    }
}
