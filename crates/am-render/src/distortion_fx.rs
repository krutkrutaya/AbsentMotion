//! Bilinear-sampled RGBA8 spatial distortion filters: swirl, ripple wave, bulge/pinch, lens.

use crate::FrameBuffer;

/// Samples `src` at floating-point pixel coordinates `(fx, fy)` using clamped bilinear filtering.
pub fn sample_bilinear(src: &FrameBuffer, fx: f32, fy: f32) -> [u8; 4] {
    if src.width == 0 || src.height == 0 {
        return [0, 0, 0, 0];
    }
    let max_x = (src.width - 1) as f32;
    let max_y = (src.height - 1) as f32;
    let x = fx.clamp(0.0, max_x);
    let y = fy.clamp(0.0, max_y);
    let x0 = x.floor() as u32;
    let y0 = y.floor() as u32;
    let x1 = (x0 + 1).min(src.width - 1);
    let y1 = (y0 + 1).min(src.height - 1);
    let wx = x - x0 as f32;
    let wy = y - y0 as f32;

    let p00 = src.pixel(x0, y0);
    let p10 = src.pixel(x1, y0);
    let p01 = src.pixel(x0, y1);
    let p11 = src.pixel(x1, y1);

    let mut out = [0u8; 4];
    for c in 0..4 {
        let top = p00[c] as f32 * (1.0 - wx) + p10[c] as f32 * wx;
        let bot = p01[c] as f32 * (1.0 - wx) + p11[c] as f32 * wx;
        out[c] = (top * (1.0 - wy) + bot * wy).round().clamp(0.0, 255.0) as u8;
    }
    out
}

/// Applies a swirl/twirl vortex warp centered at `(cx, cy)` within `radius`.
pub fn swirl_warp(src: &FrameBuffer, cx: f32, cy: f32, radius: f32, angle_deg: f32) -> FrameBuffer {
    let r = radius.max(1.0);
    let max_rad = angle_deg.to_radians();
    let mut dst = FrameBuffer::new(src.width, src.height);
    for y in 0..src.height {
        let dy = y as f32 - cy;
        for x in 0..src.width {
            let dx = x as f32 - cx;
            let dist = (dx * dx + dy * dy).sqrt();
            let (sx, sy) = if dist < r {
                let factor = (1.0 - dist / r).powi(2);
                let a = max_rad * factor;
                let (s, c) = a.sin_cos();
                (cx + dx * c - dy * s, cy + dx * s + dy * c)
            } else {
                (x as f32, y as f32)
            };
            dst.set_pixel(x, y, sample_bilinear(src, sx, sy));
        }
    }
    dst
}

/// Applies a radial bulge (`strength > 0`) or pinch (`strength < 0`) distortion.
pub fn bulge_pinch_warp(
    src: &FrameBuffer,
    cx: f32,
    cy: f32,
    radius: f32,
    strength: f32,
) -> FrameBuffer {
    let r = radius.max(1.0);
    let st = strength.clamp(-0.9, 0.9);
    let mut dst = FrameBuffer::new(src.width, src.height);
    for y in 0..src.height {
        let dy = y as f32 - cy;
        for x in 0..src.width {
            let dx = x as f32 - cx;
            let dist = (dx * dx + dy * dy).sqrt();
            let (sx, sy) = if dist < r && dist > 1e-4 {
                let norm = dist / r;
                let k = norm.powf(if st >= 0.0 {
                    1.0 + st
                } else {
                    1.0 / (1.0 - st)
                });
                let scale = k / norm;
                (cx + dx * scale, cy + dy * scale)
            } else {
                (x as f32, y as f32)
            };
            dst.set_pixel(x, y, sample_bilinear(src, sx, sy));
        }
    }
    dst
}

/// Applies horizontal/vertical sinusoidal ripple wave displacement.
pub fn wave_ripple_warp(
    src: &FrameBuffer,
    amplitude_px: f32,
    wavelength_px: f32,
    phase_rad: f32,
) -> FrameBuffer {
    let wl = wavelength_px.max(4.0);
    let freq = std::f32::consts::TAU / wl;
    let mut dst = FrameBuffer::new(src.width, src.height);
    for y in 0..src.height {
        let shift_x = (y as f32 * freq + phase_rad).sin() * amplitude_px;
        for x in 0..src.width {
            let shift_y = (x as f32 * freq + phase_rad).cos() * (amplitude_px * 0.5);
            dst.set_pixel(
                x,
                y,
                sample_bilinear(src, x as f32 + shift_x, y as f32 + shift_y),
            );
        }
    }
    dst
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warps_keep_dimensions_and_finite_pixels() {
        let mut fb = FrameBuffer::new(24, 24);
        fb.set_pixel(12, 12, [255, 255, 255, 255]);
        let sw = swirl_warp(&fb, 12.0, 12.0, 10.0, 90.0);
        let bp = bulge_pinch_warp(&fb, 12.0, 12.0, 10.0, 0.5);
        let wv = wave_ripple_warp(&fb, 2.0, 8.0, 0.0);
        assert_eq!(sw.width, 24);
        assert_eq!(bp.height, 24);
        assert_eq!(wv.rgba.len(), fb.rgba.len());
    }
}
