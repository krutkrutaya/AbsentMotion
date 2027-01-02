//! Morphological RGBA8 operators (dilate, erode, outline) and Sobel edge detection.

use crate::FrameBuffer;

pub fn morph_rgba8(src: &FrameBuffer, radius: u32, dilate: bool) -> FrameBuffer {
    let w = src.width as usize;
    let h = src.height as usize;
    let r = radius.clamp(1, 12) as isize;
    if w == 0 || h == 0 {
        return src.clone();
    }
    let mut tmp = FrameBuffer::new(src.width, src.height);
    let mut dst = FrameBuffer::new(src.width, src.height);

    for y in 0..h {
        for x in 0..w {
            let mut best = if dilate { [0u8; 4] } else { [255u8; 4] };
            for dx in -r..=r {
                let sx = (x as isize + dx).clamp(0, w as isize - 1) as usize;
                let i = (y * w + sx) * 4;
                for c in 0..4 {
                    best[c] = if dilate {
                        best[c].max(src.rgba[i + c])
                    } else {
                        best[c].min(src.rgba[i + c])
                    };
                }
            }
            let o = (y * w + x) * 4;
            tmp.rgba[o..o + 4].copy_from_slice(&best);
        }
    }
    for y in 0..h {
        for x in 0..w {
            let mut best = if dilate { [0u8; 4] } else { [255u8; 4] };
            for dy in -r..=r {
                let sy = (y as isize + dy).clamp(0, h as isize - 1) as usize;
                let i = (sy * w + x) * 4;
                for c in 0..4 {
                    best[c] = if dilate {
                        best[c].max(tmp.rgba[i + c])
                    } else {
                        best[c].min(tmp.rgba[i + c])
                    };
                }
            }
            let o = (y * w + x) * 4;
            dst.rgba[o..o + 4].copy_from_slice(&best);
        }
    }
    dst
}

/// Computes Sobel edge magnitude rendered as grayscale RGBA8 with preserved alpha.
pub fn sobel_edges(src: &FrameBuffer, strength: f32) -> FrameBuffer {
    let w = src.width as usize;
    let h = src.height as usize;
    let st = if strength.is_finite() {
        strength.clamp(0.1, 8.0)
    } else {
        1.0
    };
    let mut dst = FrameBuffer::new(src.width, src.height);
    if w == 0 || h == 0 {
        return dst;
    }

    let luma = |x: isize, y: isize| -> f32 {
        let sx = x.clamp(0, w as isize - 1) as usize;
        let sy = y.clamp(0, h as isize - 1) as usize;
        let i = (sy * w + sx) * 4;
        0.2126 * src.rgba[i] as f32
            + 0.7152 * src.rgba[i + 1] as f32
            + 0.0722 * src.rgba[i + 2] as f32
    };

    for y in 0..h as isize {
        for x in 0..w as isize {
            let gx = -luma(x - 1, y - 1) + luma(x + 1, y - 1) - 2.0 * luma(x - 1, y)
                + 2.0 * luma(x + 1, y)
                - luma(x - 1, y + 1)
                + luma(x + 1, y + 1);
            let gy = -luma(x - 1, y - 1) - 2.0 * luma(x, y - 1) - luma(x + 1, y - 1)
                + luma(x - 1, y + 1)
                + 2.0 * luma(x, y + 1)
                + luma(x + 1, y + 1);
            let mag = ((gx * gx + gy * gy).sqrt() * st).round().clamp(0.0, 255.0) as u8;
            let o = (y as usize * w + x as usize) * 4;
            dst.rgba[o] = mag;
            dst.rgba[o + 1] = mag;
            dst.rgba[o + 2] = mag;
            dst.rgba[o + 3] = src.rgba[o + 3];
        }
    }
    dst
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dilate_grows_and_sobel_detects_edge() {
        let mut fb = FrameBuffer::new(10, 10);
        for y in 3..7 {
            for x in 3..7 {
                fb.set_pixel(x, y, [255, 255, 255, 255]);
            }
        }
        let dil = morph_rgba8(&fb, 1, true);
        assert_eq!(dil.pixel(2, 5)[0], 255);
        let edges = sobel_edges(&fb, 1.0);
        assert!(edges.pixel(3, 5)[0] > 100);
    }
}
