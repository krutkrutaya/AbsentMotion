//! Stylized CRT scanlines and rotated dot halftone post-process filters.

use crate::FrameBuffer;

/// Darkens alternating horizontal rows to emulate a CRT monitor.
pub fn apply_scanlines(buf: &mut FrameBuffer, spacing_px: u32, darkness: f32) {
    let step = spacing_px.clamp(2, 16) as usize;
    let gain = 1.0 - darkness.clamp(0.0, 0.95);
    let w = buf.width as usize;
    for y in 0..buf.height as usize {
        if y % step == 0 {
            continue;
        }
        let row = y * w * 4;
        for x in 0..w {
            let i = row + x * 4;
            buf.rgba[i] = (buf.rgba[i] as f32 * gain).round().clamp(0.0, 255.0) as u8;
            buf.rgba[i + 1] = (buf.rgba[i + 1] as f32 * gain).round().clamp(0.0, 255.0) as u8;
            buf.rgba[i + 2] = (buf.rgba[i + 2] as f32 * gain).round().clamp(0.0, 255.0) as u8;
        }
    }
}

/// Applies a grayscale rotated dot halftone pattern onto `buf`.
pub fn apply_halftone(buf: &mut FrameBuffer, cell_size: f32, angle_deg: f32) {
    let cs = if cell_size.is_finite() {
        cell_size.clamp(3.0, 64.0)
    } else {
        8.0
    };
    let (sin_a, cos_a) = angle_deg.to_radians().sin_cos();
    let w = buf.width as usize;
    let h = buf.height as usize;

    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) * 4;
            let luma = (0.2126 * buf.rgba[i] as f32
                + 0.7152 * buf.rgba[i + 1] as f32
                + 0.0722 * buf.rgba[i + 2] as f32)
                / 255.0;
            let rx = (x as f32 * cos_a - y as f32 * sin_a) / cs;
            let ry = (x as f32 * sin_a + y as f32 * cos_a) / cs;
            let fx = rx.rem_euclid(1.0) - 0.5;
            let fy = ry.rem_euclid(1.0) - 0.5;
            let dist = (fx * fx + fy * fy).sqrt();
            let radius = (1.0 - luma).sqrt() * 0.5;
            let v = if dist > radius { 255u8 } else { 0u8 };
            buf.rgba[i] = v;
            buf.rgba[i + 1] = v;
            buf.rgba[i + 2] = v;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scanlines_and_halftone_modify_pixels() {
        let mut fb = FrameBuffer::new(16, 16);
        for px in fb.rgba.chunks_exact_mut(4) {
            px.copy_from_slice(&[200, 200, 200, 255]);
        }
        apply_scanlines(&mut fb, 2, 0.5);
        assert!(fb.pixel(0, 1)[0] < fb.pixel(0, 0)[0]);
        apply_halftone(&mut fb, 6.0, 45.0);
        assert!(fb.rgba.chunks_exact(4).any(|p| p[0] == 255));
    }
}
