//! Full W3C Compositing & Blending Level 1 formulas in normalized linear/sRGB float space.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BlendOp {
    #[default]
    Normal,
    Multiply,
    Screen,
    Overlay,
    Darken,
    Lighten,
    ColorDodge,
    ColorBurn,
    HardLight,
    SoftLight,
    Difference,
    Exclusion,
    LinearDodge,
    LinearBurn,
    Subtract,
    Divide,
}

impl BlendOp {
    pub fn parse(name: &str) -> Self {
        match name.trim().to_ascii_lowercase().as_str() {
            "multiply" => Self::Multiply,
            "screen" => Self::Screen,
            "overlay" => Self::Overlay,
            "darken" => Self::Darken,
            "lighten" => Self::Lighten,
            "colordodge" | "color_dodge" | "color-dodge" => Self::ColorDodge,
            "colorburn" | "color_burn" | "color-burn" => Self::ColorBurn,
            "hardlight" | "hard_light" | "hard-light" => Self::HardLight,
            "softlight" | "soft_light" | "soft-light" => Self::SoftLight,
            "difference" => Self::Difference,
            "exclusion" => Self::Exclusion,
            "lineardodge" | "linear_dodge" | "add" => Self::LinearDodge,
            "linearburn" | "linear_burn" => Self::LinearBurn,
            "subtract" => Self::Subtract,
            "divide" => Self::Divide,
            _ => Self::Normal,
        }
    }

    #[inline]
    pub fn blend_channel(self, backdrop: f32, source: f32) -> f32 {
        let cb = backdrop.clamp(0.0, 1.0);
        let cs = source.clamp(0.0, 1.0);
        let out = match self {
            Self::Normal => cs,
            Self::Multiply => cb * cs,
            Self::Screen => cb + cs - cb * cs,
            Self::Overlay => {
                if cb <= 0.5 {
                    2.0 * cb * cs
                } else {
                    1.0 - 2.0 * (1.0 - cb) * (1.0 - cs)
                }
            }
            Self::Darken => cb.min(cs),
            Self::Lighten => cb.max(cs),
            Self::ColorDodge => {
                if cb <= 0.0 {
                    0.0
                } else if cs >= 1.0 {
                    1.0
                } else {
                    (cb / (1.0 - cs)).min(1.0)
                }
            }
            Self::ColorBurn => {
                if cb >= 1.0 {
                    1.0
                } else if cs <= 0.0 {
                    0.0
                } else {
                    1.0 - ((1.0 - cb) / cs).min(1.0)
                }
            }
            Self::HardLight => {
                if cs <= 0.5 {
                    2.0 * cb * cs
                } else {
                    1.0 - 2.0 * (1.0 - cb) * (1.0 - cs)
                }
            }
            Self::SoftLight => {
                if cs <= 0.5 {
                    cb - (1.0 - 2.0 * cs) * cb * (1.0 - cb)
                } else {
                    let d = if cb <= 0.25 {
                        ((16.0 * cb - 12.0) * cb + 4.0) * cb
                    } else {
                        cb.sqrt()
                    };
                    cb + (2.0 * cs - 1.0) * (d - cb)
                }
            }
            Self::Difference => (cb - cs).abs(),
            Self::Exclusion => cb + cs - 2.0 * cb * cs,
            Self::LinearDodge => (cb + cs).min(1.0),
            Self::LinearBurn => (cb + cs - 1.0).max(0.0),
            Self::Subtract => (cb - cs).max(0.0),
            Self::Divide => {
                if cs <= 1e-5 {
                    1.0
                } else {
                    (cb / cs).min(1.0)
                }
            }
        };
        if out.is_finite() {
            out.clamp(0.0, 1.0)
        } else {
            cb
        }
    }

    /// Porter-Duff Source-Over compositing with a separable blend mode (straight alpha RGBA float).
    pub fn composite_rgba(self, dst: [f32; 4], src: [f32; 4]) -> [f32; 4] {
        let da = dst[3].clamp(0.0, 1.0);
        let sa = src[3].clamp(0.0, 1.0);
        let out_a = sa + da * (1.0 - sa);
        if out_a <= 1e-6 {
            return [0.0; 4];
        }
        let inv_oa = 1.0 / out_a;
        let mut out = [0.0f32; 4];
        for c in 0..3 {
            let b = self.blend_channel(dst[c], src[c]);
            let num = (1.0 - sa) * da * dst[c] + (1.0 - da) * sa * src[c] + da * sa * b;
            out[c] = (num * inv_oa).clamp(0.0, 1.0);
        }
        out[3] = out_a;
        out
    }
}

pub fn premultiply_rgba(c: [f32; 4]) -> [f32; 4] {
    let a = c[3].clamp(0.0, 1.0);
    [c[0] * a, c[1] * a, c[2] * a, a]
}

pub fn unpremultiply_rgba(c: [f32; 4]) -> [f32; 4] {
    let a = c[3].clamp(0.0, 1.0);
    if a <= 1e-6 {
        return [0.0; 4];
    }
    let inv = 1.0 / a;
    [
        (c[0] * inv).clamp(0.0, 1.0),
        (c[1] * inv).clamp(0.0, 1.0),
        (c[2] * inv).clamp(0.0, 1.0),
        a,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiply_and_screen_identities() {
        assert!((BlendOp::Multiply.blend_channel(0.6, 1.0) - 0.6).abs() < 1e-5);
        assert!((BlendOp::Screen.blend_channel(0.6, 0.0) - 0.6).abs() < 1e-5);
        assert!((BlendOp::Difference.blend_channel(0.7, 0.7)).abs() < 1e-5);
    }

    #[test]
    fn composite_handles_transparent_pixels() {
        let out = BlendOp::Multiply.composite_rgba([0.0; 4], [0.0; 4]);
        assert_eq!(out, [0.0; 4]);
        let solid = BlendOp::Normal.composite_rgba([1.0, 0.0, 0.0, 1.0], [0.0, 0.0, 1.0, 0.5]);
        assert_eq!(solid[3], 1.0);
        assert!((solid[0] - 0.5).abs() < 1e-4);
        assert!((solid[2] - 0.5).abs() < 1e-4);
    }
}
