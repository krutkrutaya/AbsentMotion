//! Radial and directional chromatic aberration (RGB channel split) effect.

use crate::FrameBuffer;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChromaticParams {
    pub strength_px: f32,
    pub angle_deg: f32,
    pub radial: bool,
    pub center_x: f32,
    pub center_y: f32,
}

impl Default for ChromaticParams {
    fn default() -> Self {
        Self {
            strength_px: 3.0,
            angle_deg: 0.0,
            radial: true,
            center_x: 0.5,
            center_y: 0.5,
        }
    }
}

fn sample_channel_bilinear(frame: &FrameBuffer, x: f32, y: f32, ch: usize) -> u8 {
    let w = frame.width as i32;
    let h = frame.height as i32;
    if w <= 0 || h <= 0 {
        return 0;
    }
    let cx = x.clamp(0.0, (w - 1) as f32);
    let cy = y.clamp(0.0, (h - 1) as f32);
    let x0 = cx.floor() as i32;
    let y0 = cy.floor() as i32;
    let x1 = (x0 + 1).min(w - 1);
    let y1 = (y0 + 1).min(h - 1);
    let fx = cx - x0 as f32;
    let fy = cy - y0 as f32;

    let p00 = frame.pixel(x0 as u32, y0 as u32)[ch] as f32;
    let p10 = frame.pixel(x1 as u32, y0 as u32)[ch] as f32;
    let p01 = frame.pixel(x0 as u32, y1 as u32)[ch] as f32;
    let p11 = frame.pixel(x1 as u32, y1 as u32)[ch] as f32;
    let top = p00 + (p10 - p00) * fx;
    let bot = p01 + (p11 - p01) * fx;
    (top + (bot - top) * fy).round().clamp(0.0, 255.0) as u8
}

/// Apply chromatic aberration by offsetting Red and Blue channels relative to Green.
pub fn apply_chromatic_aberration(frame: &FrameBuffer, params: ChromaticParams) -> FrameBuffer {
    if frame.width == 0 || frame.height == 0 || params.strength_px.abs() < 1e-4 {
        return frame.clone();
    }
    let mut out = FrameBuffer::new(frame.width, frame.height);
    let w = frame.width as f32;
    let h = frame.height as f32;
    let cx = params.center_x * w;
    let cy = params.center_y * h;
    let max_dist = (cx * cx + cy * cy).sqrt().max(1.0);
    let (sin_a, cos_a) = params.angle_deg.to_radians().sin_cos();

    for y in 0..frame.height {
        for x in 0..frame.width {
            let (ox, oy) = if params.radial {
                let dx = x as f32 - cx;
                let dy = y as f32 - cy;
                let dist = (dx * dx + dy * dy).sqrt();
                let scale = (dist / max_dist) * params.strength_px;
                if dist > 1e-4 {
                    (dx / dist * scale, dy / dist * scale)
                } else {
                    (0.0, 0.0)
                }
            } else {
                (cos_a * params.strength_px, sin_a * params.strength_px)
            };
            let base = frame.pixel(x, y);
            let r = sample_channel_bilinear(frame, x as f32 + ox, y as f32 + oy, 0);
            let b = sample_channel_bilinear(frame, x as f32 - ox, y as f32 - oy, 2);
            out.set_pixel(x, y, [r, base[1], b, base[3]]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn directional_split_separates_red_and_blue() {
        let mut fb = FrameBuffer::new(8, 4);
        fb.set_pixel(4, 2, [255, 255, 255, 255]);
        let res = apply_chromatic_aberration(
            &fb,
            ChromaticParams {
                strength_px: 1.0,
                angle_deg: 0.0,
                radial: false,
                center_x: 0.5,
                center_y: 0.5,
            },
        );
        assert!(res.pixel(3, 2)[0] > 200);
        assert!(res.pixel(5, 2)[2] > 200);
    }
}
