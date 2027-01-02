//! 2D Signed Distance Field (SDF) primitives, CSG operators, and anti-aliased rasterization.

use crate::FrameBuffer;

#[inline]
pub fn sd_circle(px: f32, py: f32, radius: f32) -> f32 {
    (px * px + py * py).sqrt() - radius
}

#[inline]
pub fn sd_rounded_box(px: f32, py: f32, half_w: f32, half_h: f32, radius: f32) -> f32 {
    let r = radius.clamp(0.0, half_w.min(half_h).max(0.0));
    let qx = px.abs() - half_w + r;
    let qy = py.abs() - half_h + r;
    let out_d = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    let in_d = qx.max(qy).min(0.0);
    out_d + in_d - r
}

#[inline]
pub fn sd_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let pax = px - ax;
    let pay = py - ay;
    let bax = bx - ax;
    let bay = by - ay;
    let denom = bax * bax + bay * bay;
    let h = if denom <= 1e-6 {
        0.0
    } else {
        ((pax * bax + pay * bay) / denom).clamp(0.0, 1.0)
    };
    let dx = pax - bax * h;
    let dy = pay - bay * h;
    (dx * dx + dy * dy).sqrt()
}

/// Polynomial smooth minimum (`smin`) for organic SDF blending.
#[inline]
pub fn smin(a: f32, b: f32, k: f32) -> f32 {
    if k <= 1e-5 {
        return a.min(b);
    }
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

#[inline]
pub fn op_union(d1: f32, d2: f32) -> f32 {
    d1.min(d2)
}

#[inline]
pub fn op_subtract(d1: f32, d2: f32) -> f32 {
    d1.max(-d2)
}

#[inline]
pub fn op_intersect(d1: f32, d2: f32) -> f32 {
    d1.max(d2)
}

/// Renders an anti-aliased SDF closure onto `buf` with `fill_rgba` and optional `aa_px`.
pub fn render_sdf<F>(buf: &mut FrameBuffer, fill_rgba: [u8; 4], aa_px: f32, sdf: F)
where
    F: Fn(f32, f32) -> f32,
{
    let w = buf.width as usize;
    let h = buf.height as usize;
    let aa = aa_px.max(0.5);
    for y in 0..h {
        let py = y as f32 + 0.5;
        for x in 0..w {
            let px = x as f32 + 0.5;
            let d = sdf(px, py);
            let cov = (0.5 - d / aa).clamp(0.0, 1.0);
            if cov <= 0.001 {
                continue;
            }
            let sa = (fill_rgba[3] as f32 * cov).round().clamp(0.0, 255.0) as u32;
            if sa == 0 {
                continue;
            }
            let inv = 255 - sa;
            let i = (y * w + x) * 4;
            buf.rgba[i] =
                ((fill_rgba[0] as u32 * sa + buf.rgba[i] as u32 * inv + 127) / 255).min(255) as u8;
            buf.rgba[i + 1] = ((fill_rgba[1] as u32 * sa + buf.rgba[i + 1] as u32 * inv + 127)
                / 255)
                .min(255) as u8;
            buf.rgba[i + 2] = ((fill_rgba[2] as u32 * sa + buf.rgba[i + 2] as u32 * inv + 127)
                / 255)
                .min(255) as u8;
            buf.rgba[i + 3] = (sa + (buf.rgba[i + 3] as u32 * inv + 127) / 255).min(255) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sdf_circle_and_rounded_box() {
        assert!(sd_circle(0.0, 0.0, 10.0) < 0.0);
        assert!(sd_circle(20.0, 0.0, 10.0) > 0.0);
        let mut fb = FrameBuffer::new(32, 32);
        render_sdf(&mut fb, [255, 128, 0, 255], 1.5, |x, y| {
            sd_rounded_box(x - 16.0, y - 16.0, 10.0, 8.0, 3.0)
        });
        assert!(fb.pixel(16, 16)[0] > 200);
        assert_eq!(fb.pixel(0, 0)[3], 0);
    }
}
