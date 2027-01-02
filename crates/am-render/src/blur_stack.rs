//! Fast separable box blur / iterated Gaussian approximation over `FrameBuffer`.

use crate::FrameBuffer;

fn box_blur_h(src: &[u8], dst: &mut [u8], width: usize, height: usize, radius: usize) {
    let r = radius.min(width.saturating_sub(1));
    let win = (r * 2 + 1) as f32;
    for y in 0..height {
        let row = y * width * 4;
        let mut acc = [0.0f32; 4];
        for dx in -(r as isize)..=(r as isize) {
            let sx = dx.clamp(0, width as isize - 1) as usize;
            let i = row + sx * 4;
            for c in 0..4 {
                acc[c] += src[i + c] as f32;
            }
        }
        for x in 0..width {
            let oi = row + x * 4;
            for c in 0..4 {
                dst[oi + c] = (acc[c] / win).round().clamp(0.0, 255.0) as u8;
            }
            let x_rem = (x as isize - r as isize).clamp(0, width as isize - 1) as usize;
            let x_add = (x as isize + r as isize + 1).clamp(0, width as isize - 1) as usize;
            let ri = row + x_rem * 4;
            let ai = row + x_add * 4;
            for c in 0..4 {
                acc[c] += src[ai + c] as f32 - src[ri + c] as f32;
            }
        }
    }
}

fn box_blur_v(src: &[u8], dst: &mut [u8], width: usize, height: usize, radius: usize) {
    let r = radius.min(height.saturating_sub(1));
    let win = (r * 2 + 1) as f32;
    for x in 0..width {
        let mut acc = [0.0f32; 4];
        for dy in -(r as isize)..=(r as isize) {
            let sy = dy.clamp(0, height as isize - 1) as usize;
            let i = (sy * width + x) * 4;
            for c in 0..4 {
                acc[c] += src[i + c] as f32;
            }
        }
        for y in 0..height {
            let oi = (y * width + x) * 4;
            for c in 0..4 {
                dst[oi + c] = (acc[c] / win).round().clamp(0.0, 255.0) as u8;
            }
            let y_rem = (y as isize - r as isize).clamp(0, height as isize - 1) as usize;
            let y_add = (y as isize + r as isize + 1).clamp(0, height as isize - 1) as usize;
            let ri = (y_rem * width + x) * 4;
            let ai = (y_add * width + x) * 4;
            for c in 0..4 {
                acc[c] += src[ai + c] as f32 - src[ri + c] as f32;
            }
        }
    }
}

/// Apply `passes` iterations of separable box blur (3 passes approximate a Gaussian blur).
pub fn stack_blur(frame: &FrameBuffer, radius: usize, passes: usize) -> FrameBuffer {
    if frame.width == 0 || frame.height == 0 || radius == 0 || passes == 0 {
        return frame.clone();
    }
    let w = frame.width as usize;
    let h = frame.height as usize;
    let r = radius.min(128);
    let p = passes.min(8);
    let mut a = frame.rgba.clone();
    let mut b = vec![0u8; a.len()];
    for _ in 0..p {
        box_blur_h(&a, &mut b, w, h, r);
        box_blur_v(&b, &mut a, w, h, r);
    }
    FrameBuffer {
        width: frame.width,
        height: frame.height,
        rgba: a,
    }
}

/// Directional horizontal/vertical motion blur approximation.
pub fn directional_blur(frame: &FrameBuffer, radius_x: usize, radius_y: usize) -> FrameBuffer {
    if frame.width == 0 || frame.height == 0 || (radius_x == 0 && radius_y == 0) {
        return frame.clone();
    }
    let w = frame.width as usize;
    let h = frame.height as usize;
    let mut a = frame.rgba.clone();
    let mut b = vec![0u8; a.len()];
    if radius_x > 0 {
        box_blur_h(&a, &mut b, w, h, radius_x.min(128));
        std::mem::swap(&mut a, &mut b);
    }
    if radius_y > 0 {
        box_blur_v(&a, &mut b, w, h, radius_y.min(128));
        std::mem::swap(&mut a, &mut b);
    }
    FrameBuffer {
        width: frame.width,
        height: frame.height,
        rgba: a,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stack_blur_spreads_center_impulse() {
        let mut fb = FrameBuffer::new(9, 9);
        fb.set_pixel(4, 4, [255, 255, 255, 255]);
        let blurred = stack_blur(&fb, 1, 2);
        assert!(blurred.pixel(4, 4)[0] < 255);
        assert!(blurred.pixel(3, 4)[0] > 0);
        assert!(blurred.pixel(4, 5)[0] > 0);
    }
}
