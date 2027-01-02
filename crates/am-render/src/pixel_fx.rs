//! Block pixelation, directional motion blur, and radial zoom blur software filters.

use crate::distortion_fx::sample_bilinear;
use crate::FrameBuffer;

/// Averages `block_size x block_size` cells into uniform mosaic tiles.
pub fn pixelate(src: &FrameBuffer, block_size: u32) -> FrameBuffer {
    let bs = block_size.clamp(2, 64);
    let mut dst = FrameBuffer::new(src.width, src.height);
    let w = src.width;
    let h = src.height;
    let mut by = 0;
    while by < h {
        let y_end = (by + bs).min(h);
        let mut bx = 0;
        while bx < w {
            let x_end = (bx + bs).min(w);
            let mut sum = [0u32; 4];
            let mut count = 0u32;
            for y in by..y_end {
                for x in bx..x_end {
                    let p = src.pixel(x, y);
                    for c in 0..4 {
                        sum[c] += p[c] as u32;
                    }
                    count += 1;
                }
            }
            let avg = [
                (sum[0] / count.max(1)) as u8,
                (sum[1] / count.max(1)) as u8,
                (sum[2] / count.max(1)) as u8,
                (sum[3] / count.max(1)) as u8,
            ];
            for y in by..y_end {
                for x in bx..x_end {
                    dst.set_pixel(x, y, avg);
                }
            }
            bx += bs;
        }
        by += bs;
    }
    dst
}

/// Applies directional linear motion blur along `angle_deg` of length `distance_px`.
pub fn directional_motion_blur(
    src: &FrameBuffer,
    angle_deg: f32,
    distance_px: f32,
    samples: usize,
) -> FrameBuffer {
    let count = samples.clamp(2, 32);
    let dist = distance_px.clamp(0.0, 128.0);
    if dist <= 0.1 {
        return src.clone();
    }
    let (s, c) = angle_deg.to_radians().sin_cos();
    let mut dst = FrameBuffer::new(src.width, src.height);
    for y in 0..src.height {
        for x in 0..src.width {
            let mut acc = [0.0f32; 4];
            for i in 0..count {
                let t = (i as f32 / (count - 1) as f32) - 0.5;
                let p = sample_bilinear(src, x as f32 + c * dist * t, y as f32 + s * dist * t);
                for ch in 0..4 {
                    acc[ch] += p[ch] as f32;
                }
            }
            dst.set_pixel(
                x,
                y,
                [
                    (acc[0] / count as f32).round().clamp(0.0, 255.0) as u8,
                    (acc[1] / count as f32).round().clamp(0.0, 255.0) as u8,
                    (acc[2] / count as f32).round().clamp(0.0, 255.0) as u8,
                    (acc[3] / count as f32).round().clamp(0.0, 255.0) as u8,
                ],
            );
        }
    }
    dst
}

/// Applies radial zoom blur emanating from `(cx, cy)`.
pub fn radial_zoom_blur(
    src: &FrameBuffer,
    cx: f32,
    cy: f32,
    strength: f32,
    samples: usize,
) -> FrameBuffer {
    let count = samples.clamp(2, 24);
    let st = strength.clamp(0.0, 0.5);
    if st <= 0.001 {
        return src.clone();
    }
    let mut dst = FrameBuffer::new(src.width, src.height);
    for y in 0..src.height {
        for x in 0..src.width {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let mut acc = [0.0f32; 4];
            for i in 0..count {
                let scale = 1.0 - st * (i as f32 / (count - 1) as f32);
                let p = sample_bilinear(src, cx + dx * scale, cy + dy * scale);
                for ch in 0..4 {
                    acc[ch] += p[ch] as f32;
                }
            }
            dst.set_pixel(
                x,
                y,
                [
                    (acc[0] / count as f32).round().clamp(0.0, 255.0) as u8,
                    (acc[1] / count as f32).round().clamp(0.0, 255.0) as u8,
                    (acc[2] / count as f32).round().clamp(0.0, 255.0) as u8,
                    (acc[3] / count as f32).round().clamp(0.0, 255.0) as u8,
                ],
            );
        }
    }
    dst
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixelate_and_motion_blur_work() {
        let mut fb = FrameBuffer::new(16, 16);
        fb.set_pixel(0, 0, [255, 0, 0, 255]);
        let pix = pixelate(&fb, 4);
        assert_eq!(pix.pixel(0, 0), pix.pixel(3, 3));
        let mb = directional_motion_blur(&fb, 0.0, 6.0, 7);
        assert!(mb.pixel(2, 0)[0] > 0);
        let rz = radial_zoom_blur(&fb, 8.0, 8.0, 0.2, 5);
        assert_eq!(rz.width, 16);
    }
}
