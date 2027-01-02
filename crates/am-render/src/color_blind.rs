//! Color vision deficiency (CVD) simulation filter for accessibility preview checking.

use crate::FrameBuffer;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorBlindMode {
    Normal,
    Protanopia,
    Deuteranopia,
    Tritanopia,
    Achromatopsia,
}

impl ColorBlindMode {
    pub fn matrix(self) -> [[f32; 3]; 3] {
        match self {
            Self::Normal => [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            Self::Protanopia => [
                [0.567, 0.433, 0.0],
                [0.558, 0.442, 0.0],
                [0.0, 0.242, 0.758],
            ],
            Self::Deuteranopia => [
                [0.625, 0.375, 0.0],
                [0.700, 0.300, 0.0],
                [0.0, 0.300, 0.700],
            ],
            Self::Tritanopia => [
                [0.950, 0.050, 0.0],
                [0.0, 0.433, 0.567],
                [0.0, 0.475, 0.525],
            ],
            Self::Achromatopsia => [
                [0.299, 0.587, 0.114],
                [0.299, 0.587, 0.114],
                [0.299, 0.587, 0.114],
            ],
        }
    }
}

pub fn apply_color_blind_sim(buf: &mut FrameBuffer, mode: ColorBlindMode) {
    if mode == ColorBlindMode::Normal {
        return;
    }
    let m = mode.matrix();
    for px in buf.rgba.chunks_exact_mut(4) {
        let r = px[0] as f32;
        let g = px[1] as f32;
        let b = px[2] as f32;
        px[0] = (m[0][0] * r + m[0][1] * g + m[0][2] * b)
            .round()
            .clamp(0.0, 255.0) as u8;
        px[1] = (m[1][0] * r + m[1][1] * g + m[1][2] * b)
            .round()
            .clamp(0.0, 255.0) as u8;
        px[2] = (m[2][0] * r + m[2][1] * g + m[2][2] * b)
            .round()
            .clamp(0.0, 255.0) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn achromatopsia_desaturates_red() {
        let mut fb = FrameBuffer::new(2, 2);
        for px in fb.rgba.chunks_exact_mut(4) {
            px.copy_from_slice(&[255, 0, 0, 255]);
        }
        apply_color_blind_sim(&mut fb, ColorBlindMode::Achromatopsia);
        let p = fb.pixel(0, 0);
        assert_eq!(p[0], p[1]);
        assert_eq!(p[1], p[2]);
    }
}
