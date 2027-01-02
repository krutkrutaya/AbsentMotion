//! Software color grading filters: Levels, Exposure/Offset/Gamma, Vibrance, and Hue/Sat.

use crate::FrameBuffer;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LevelsParams {
    pub in_black: f32,
    pub in_white: f32,
    pub gamma: f32,
    pub out_black: f32,
    pub out_white: f32,
}

impl Default for LevelsParams {
    fn default() -> Self {
        Self {
            in_black: 0.0,
            in_white: 1.0,
            gamma: 1.0,
            out_black: 0.0,
            out_white: 1.0,
        }
    }
}

impl LevelsParams {
    pub fn build_lut(&self) -> [u8; 256] {
        let ib = self.in_black.clamp(0.0, 0.99);
        let iw = self.in_white.clamp(ib + 0.01, 1.0);
        let ob = self.out_black.clamp(0.0, 1.0);
        let ow = self.out_white.clamp(0.0, 1.0);
        let inv_g = 1.0 / self.gamma.clamp(0.1, 5.0);
        let mut lut = [0u8; 256];
        for (i, slot) in lut.iter_mut().enumerate() {
            let x = i as f32 / 255.0;
            let norm = ((x - ib) / (iw - ib)).clamp(0.0, 1.0);
            let curved = norm.powf(inv_g);
            let out = ob + curved * (ow - ob);
            *slot = (out * 255.0).round().clamp(0.0, 255.0) as u8;
        }
        lut
    }
}

pub fn apply_levels(buf: &mut FrameBuffer, params: LevelsParams) {
    let lut = params.build_lut();
    for px in buf.rgba.chunks_exact_mut(4) {
        px[0] = lut[px[0] as usize];
        px[1] = lut[px[1] as usize];
        px[2] = lut[px[2] as usize];
    }
}

/// Applies exposure (EV stops), black offset, and gamma correction.
pub fn apply_exposure(buf: &mut FrameBuffer, ev: f32, offset: f32, gamma: f32) {
    let gain = if ev.is_finite() {
        2.0f32.powf(ev.clamp(-8.0, 8.0))
    } else {
        1.0
    };
    let off = if offset.is_finite() {
        offset.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let inv_g = 1.0 / gamma.clamp(0.1, 5.0);
    for px in buf.rgba.chunks_exact_mut(4) {
        for c in 0..3 {
            let v = (px[c] as f32 / 255.0) * gain + off;
            px[c] = (v.clamp(0.0, 1.0).powf(inv_g) * 255.0).round() as u8;
        }
    }
}

/// Adjusts saturation intelligently, boosting muted colors more strongly than already vivid ones.
pub fn apply_vibrance(buf: &mut FrameBuffer, amount: f32) {
    let amt = if amount.is_finite() {
        amount.clamp(-1.0, 2.0)
    } else {
        0.0
    };
    for px in buf.rgba.chunks_exact_mut(4) {
        let r = px[0] as f32 / 255.0;
        let g = px[1] as f32 / 255.0;
        let b = px[2] as f32 / 255.0;
        let avg = (r + g + b) / 3.0;
        let max_c = r.max(g).max(b);
        let boost = (max_c - avg) * (-amt * 3.0);
        let scale = 1.0 + amt * (1.0 - max_c + avg) * 0.5 + boost * 0.0;
        px[0] = ((avg + (r - avg) * scale) * 255.0)
            .round()
            .clamp(0.0, 255.0) as u8;
        px[1] = ((avg + (g - avg) * scale) * 255.0)
            .round()
            .clamp(0.0, 255.0) as u8;
        px[2] = ((avg + (b - avg) * scale) * 255.0)
            .round()
            .clamp(0.0, 255.0) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_and_exposure_scale_values() {
        let mut fb = FrameBuffer::new(2, 2);
        for px in fb.rgba.chunks_exact_mut(4) {
            px.copy_from_slice(&[128, 128, 128, 255]);
        }
        apply_exposure(&mut fb, 1.0, 0.0, 1.0);
        assert!(fb.pixel(0, 0)[0] >= 250);
        let lut = LevelsParams::default().build_lut();
        assert_eq!(lut[128], 128);
    }
}
