//! Optical vignette, letterbox/pillarbox framing bars, and safe-area border overlay.

use crate::FrameBuffer;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VignetteParams {
    pub strength: f32,
    pub inner_radius: f32,
    pub outer_radius: f32,
    pub roundness: f32,
}

impl Default for VignetteParams {
    fn default() -> Self {
        Self {
            strength: 0.5,
            inner_radius: 0.35,
            outer_radius: 1.05,
            roundness: 1.0,
        }
    }
}

/// Apply an elliptical smoothstep vignette in-place.
pub fn apply_vignette(frame: &mut FrameBuffer, p: VignetteParams) {
    let strength = p.strength.clamp(0.0, 1.0);
    if strength <= 0.0 || frame.width == 0 || frame.height == 0 {
        return;
    }
    let w = frame.width as f32;
    let h = frame.height as f32;
    let aspect = (w / h).max(0.01);
    let inner = p.inner_radius.max(0.0);
    let outer = p.outer_radius.max(inner + 0.01);
    let round = p.roundness.clamp(0.0, 2.0);

    for y in 0..frame.height {
        let ny = (y as f32 / h) * 2.0 - 1.0;
        for x in 0..frame.width {
            let mut nx = (x as f32 / w) * 2.0 - 1.0;
            nx *= 1.0 + (aspect - 1.0) * (1.0 - round * 0.5).clamp(0.0, 1.0);
            let d = (nx * nx + ny * ny).sqrt();
            let u = ((d - inner) / (outer - inner)).clamp(0.0, 1.0);
            let smooth = u * u * (3.0 - 2.0 * u);
            let factor = 1.0 - smooth * strength;
            let px = frame.pixel(x, y);
            frame.set_pixel(
                x,
                y,
                [
                    (px[0] as f32 * factor).round().clamp(0.0, 255.0) as u8,
                    (px[1] as f32 * factor).round().clamp(0.0, 255.0) as u8,
                    (px[2] as f32 * factor).round().clamp(0.0, 255.0) as u8,
                    px[3],
                ],
            );
        }
    }
}

/// Paint cinematic letterbox/pillarbox bars to match `target_aspect` (width / height).
pub fn apply_letterbox(frame: &mut FrameBuffer, target_aspect: f32, bar_rgba: [u8; 4]) {
    if frame.width == 0 || frame.height == 0 || !target_aspect.is_finite() || target_aspect <= 0.0 {
        return;
    }
    let cur_aspect = frame.width as f32 / frame.height as f32;
    if target_aspect > cur_aspect {
        let active_h = ((frame.width as f32 / target_aspect).round() as u32).min(frame.height);
        let bar = (frame.height - active_h) / 2;
        for y in 0..bar {
            for x in 0..frame.width {
                frame.set_pixel(x, y, bar_rgba);
                frame.set_pixel(x, frame.height - 1 - y, bar_rgba);
            }
        }
    } else if target_aspect < cur_aspect {
        let active_w = ((frame.height as f32 * target_aspect).round() as u32).min(frame.width);
        let bar = (frame.width - active_w) / 2;
        for y in 0..frame.height {
            for x in 0..bar {
                frame.set_pixel(x, y, bar_rgba);
                frame.set_pixel(frame.width - 1 - x, y, bar_rgba);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vignette_darkens_corners_more_than_center() {
        let mut fb = FrameBuffer::new(16, 16);
        for y in 0..16 {
            for x in 0..16 {
                fb.set_pixel(x, y, [200, 200, 200, 255]);
            }
        }
        apply_vignette(&mut fb, VignetteParams::default());
        assert!(fb.pixel(8, 8)[0] > fb.pixel(0, 0)[0]);
    }

    #[test]
    fn letterbox_paints_top_and_bottom_bars() {
        let mut fb = FrameBuffer::new(100, 100);
        for y in 0..100 {
            for x in 0..100 {
                fb.set_pixel(x, y, [255, 255, 255, 255]);
            }
        }
        apply_letterbox(&mut fb, 2.0, [0, 0, 0, 255]);
        assert_eq!(fb.pixel(50, 2), [0, 0, 0, 255]);
        assert_eq!(fb.pixel(50, 50), [255, 255, 255, 255]);
    }
}
