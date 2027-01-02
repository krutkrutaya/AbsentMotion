//! Mirror, tiles/repeat, and radial kaleidoscope spatial effects for RGBA8 frames.

use crate::distortion_fx::sample_bilinear;
use crate::FrameBuffer;

/// Mirrors `src` across the vertical center (`flip_x`) or horizontal center (`flip_y`).
pub fn apply_mirror(src: &FrameBuffer, mirror_x: bool, mirror_y: bool) -> FrameBuffer {
    let mut dst = src.clone();
    let w = src.width;
    let h = src.height;
    for y in 0..h {
        let sy = if mirror_y && y >= h / 2 { h - 1 - y } else { y };
        for x in 0..w {
            let sx = if mirror_x && x >= w / 2 { w - 1 - x } else { x };
            dst.set_pixel(x, y, src.pixel(sx, sy));
        }
    }
    dst
}

/// Repeats `src` into a `repeat_x x repeat_y` grid with optional alternating mirror tiling.
pub fn apply_tiles(src: &FrameBuffer, repeat_x: f32, repeat_y: f32, mirror: bool) -> FrameBuffer {
    let rx = repeat_x.clamp(0.5, 16.0);
    let ry = repeat_y.clamp(0.5, 16.0);
    let w = src.width.max(1) as f32;
    let h = src.height.max(1) as f32;
    let mut dst = FrameBuffer::new(src.width, src.height);

    for y in 0..src.height {
        let mut v = (y as f32 / h) * ry;
        let iy = v.floor() as i32;
        v = v.fract();
        if mirror && iy.rem_euclid(2) == 1 {
            v = 1.0 - v;
        }
        for x in 0..src.width {
            let mut u = (x as f32 / w) * rx;
            let ix = u.floor() as i32;
            u = u.fract();
            if mirror && ix.rem_euclid(2) == 1 {
                u = 1.0 - u;
            }
            dst.set_pixel(x, y, sample_bilinear(src, u * (w - 1.0), v * (h - 1.0)));
        }
    }
    dst
}

/// Applies an `N`-segment radial kaleidoscope symmetry warp centered at `(cx, cy)`.
pub fn apply_kaleidoscope(
    src: &FrameBuffer,
    cx: f32,
    cy: f32,
    segments: u32,
    rot_deg: f32,
) -> FrameBuffer {
    let segs = segments.clamp(2, 24) as f32;
    let slice = std::f32::consts::TAU / segs;
    let rot = rot_deg.to_radians();
    let mut dst = FrameBuffer::new(src.width, src.height);

    for y in 0..src.height {
        let dy = y as f32 - cy;
        for x in 0..src.width {
            let dx = x as f32 - cx;
            let r = (dx * dx + dy * dy).sqrt();
            let mut a = (dy.atan2(dx) - rot).rem_euclid(slice);
            if a > slice * 0.5 {
                a = slice - a;
            }
            a += rot;
            let sx = cx + a.cos() * r;
            let sy = cy + a.sin() * r;
            dst.set_pixel(x, y, sample_bilinear(src, sx, sy));
        }
    }
    dst
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mirror_tiles_and_kaleidoscope_preserve_dims() {
        let mut fb = FrameBuffer::new(16, 16);
        fb.set_pixel(2, 2, [255, 0, 0, 255]);
        let m = apply_mirror(&fb, true, false);
        assert_eq!(m.pixel(13, 2)[0], 255);
        let t = apply_tiles(&fb, 2.0, 2.0, true);
        assert_eq!(t.width, 16);
        let k = apply_kaleidoscope(&fb, 8.0, 8.0, 6, 0.0);
        assert_eq!(k.height, 16);
    }
}
