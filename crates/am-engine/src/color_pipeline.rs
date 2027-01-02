//! Color management pipeline: tone mapping (ACES Filmic, Reinhard, Hable),
//! gamut conversion matrices (Rec.709, Display-P3, Rec.2020), and 1D LUT generation.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToneMapOperator {
    None,
    Reinhard,
    #[default]
    AcesFilmic,
    HableUncharted2,
}

impl ToneMapOperator {
    #[inline]
    pub fn apply_channel(self, x: f32) -> f32 {
        let v = if x.is_finite() { x.max(0.0) } else { 0.0 };
        match self {
            Self::None => v.clamp(0.0, 1.0),
            Self::Reinhard => v / (1.0 + v),
            Self::AcesFilmic => {
                let a = 2.51;
                let b = 0.03;
                let c = 2.43;
                let d = 0.59;
                let e = 0.14;
                ((v * (a * v + b)) / (v * (c * v + d) + e)).clamp(0.0, 1.0)
            }
            Self::HableUncharted2 => {
                let raw = hable_curve(v * 2.0);
                let white_scale = 1.0 / hable_curve(11.2);
                (raw * white_scale).clamp(0.0, 1.0)
            }
        }
    }

    pub fn apply_rgb(self, rgb: [f32; 3], exposure_ev: f32) -> [f32; 3] {
        let gain = if exposure_ev.is_finite() {
            2.0f32.powf(exposure_ev.clamp(-10.0, 10.0))
        } else {
            1.0
        };
        [
            self.apply_channel(rgb[0] * gain),
            self.apply_channel(rgb[1] * gain),
            self.apply_channel(rgb[2] * gain),
        ]
    }
}

fn hable_curve(x: f32) -> f32 {
    let a = 0.15;
    let b = 0.50;
    let c = 0.10;
    let d = 0.20;
    let e = 0.02;
    let f = 0.30;
    ((x * (a * x + c * b) + d * e) / (x * (a * x + b) + d * f)) - e / f
}

/// 3x3 linear RGB gamut conversion matrix from Rec.709/sRGB to Display-P3.
pub const REC709_TO_DISPLAY_P3: [[f32; 3]; 3] = [
    [0.822_462, 0.177_538, 0.0],
    [0.033_194, 0.966_806, 0.0],
    [0.017_083, 0.072_397, 0.910_520],
];

/// 3x3 linear RGB gamut conversion matrix from Display-P3 to Rec.709/sRGB.
pub const DISPLAY_P3_TO_REC709: [[f32; 3]; 3] = [
    [1.224_940, -0.224_940, 0.0],
    [-0.042_057, 1.042_057, 0.0],
    [-0.019_638, -0.078_636, 1.098_274],
];

/// 3x3 linear RGB gamut conversion matrix from Rec.709 to Rec.2020.
pub const REC709_TO_REC2020: [[f32; 3]; 3] = [
    [0.627_404, 0.329_283, 0.043_313],
    [0.069_097, 0.919_540, 0.011_362],
    [0.016_391, 0.088_013, 0.895_595],
];

#[inline]
pub fn mul_mat3(m: [[f32; 3]; 3], v: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

/// Builds a 256-entry 8-bit gamma/contrast transfer table.
pub fn build_gamma_contrast_lut(gamma: f32, contrast: f32, brightness: f32) -> [u8; 256] {
    let g = if gamma.is_finite() {
        gamma.clamp(0.1, 5.0)
    } else {
        1.0
    };
    let c = if contrast.is_finite() {
        contrast.clamp(0.0, 4.0)
    } else {
        1.0
    };
    let b = if brightness.is_finite() {
        brightness.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let inv_g = 1.0 / g;
    let mut lut = [0u8; 256];
    for (i, slot) in lut.iter_mut().enumerate() {
        let x = i as f32 / 255.0;
        let with_bc = (x - 0.5) * c + 0.5 + b;
        let out = with_bc.clamp(0.0, 1.0).powf(inv_g);
        *slot = (out * 255.0).round().clamp(0.0, 255.0) as u8;
    }
    lut
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gamut_roundtrip_p3() {
        let src = [0.7, 0.3, 0.5];
        let p3 = mul_mat3(REC709_TO_DISPLAY_P3, src);
        let back = mul_mat3(DISPLAY_P3_TO_REC709, p3);
        for c in 0..3 {
            assert!((back[c] - src[c]).abs() < 1e-3);
        }
    }

    #[test]
    fn aces_maps_hdr_into_unit_range() {
        let out = ToneMapOperator::AcesFilmic.apply_rgb([10.0, 4.0, 0.5], 0.0);
        for c in out {
            assert!((0.0..=1.0).contains(&c));
        }
        assert!(out[0] > out[1] && out[1] > out[2]);
    }
}
