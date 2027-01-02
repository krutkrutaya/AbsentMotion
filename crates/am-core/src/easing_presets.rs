//! Standard library of named cubic-bezier easing presets for keyframes and UI transitions.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EasingPreset {
    pub id: &'static str,
    pub label: &'static str,
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
}

impl EasingPreset {
    pub fn sample_y(&self, x: f32) -> f32 {
        let target = x.clamp(0.0, 1.0);
        let mut t = target;
        for _ in 0..8 {
            let bx = bezier_1d(t, self.x1, self.x2) - target;
            if bx.abs() < 1e-4 {
                break;
            }
            let d = bezier_1d_deriv(t, self.x1, self.x2);
            if d.abs() < 1e-5 {
                break;
            }
            t = (t - bx / d).clamp(0.0, 1.0);
        }
        bezier_1d(t, self.y1, self.y2)
    }

    pub fn reversed(&self) -> [f32; 4] {
        [1.0 - self.x2, 1.0 - self.y2, 1.0 - self.x1, 1.0 - self.y1]
    }
}

pub const EASING_PRESETS: &[EasingPreset] = &[
    EasingPreset {
        id: "linear",
        label: "Linear",
        x1: 0.0,
        y1: 0.0,
        x2: 1.0,
        y2: 1.0,
    },
    EasingPreset {
        id: "ease",
        label: "Ease",
        x1: 0.25,
        y1: 0.1,
        x2: 0.25,
        y2: 1.0,
    },
    EasingPreset {
        id: "ease_in_sine",
        label: "Ease In Sine",
        x1: 0.12,
        y1: 0.0,
        x2: 0.39,
        y2: 0.0,
    },
    EasingPreset {
        id: "ease_out_sine",
        label: "Ease Out Sine",
        x1: 0.61,
        y1: 1.0,
        x2: 0.88,
        y2: 1.0,
    },
    EasingPreset {
        id: "ease_in_out_sine",
        label: "Ease In-Out Sine",
        x1: 0.37,
        y1: 0.0,
        x2: 0.63,
        y2: 1.0,
    },
    EasingPreset {
        id: "ease_in_quad",
        label: "Ease In Quad",
        x1: 0.11,
        y1: 0.0,
        x2: 0.5,
        y2: 0.0,
    },
    EasingPreset {
        id: "ease_out_quad",
        label: "Ease Out Quad",
        x1: 0.5,
        y1: 1.0,
        x2: 0.89,
        y2: 1.0,
    },
    EasingPreset {
        id: "ease_in_out_quad",
        label: "Ease In-Out Quad",
        x1: 0.45,
        y1: 0.0,
        x2: 0.55,
        y2: 1.0,
    },
    EasingPreset {
        id: "ease_in_cubic",
        label: "Ease In Cubic",
        x1: 0.32,
        y1: 0.0,
        x2: 0.67,
        y2: 0.0,
    },
    EasingPreset {
        id: "ease_out_cubic",
        label: "Ease Out Cubic",
        x1: 0.33,
        y1: 1.0,
        x2: 0.68,
        y2: 1.0,
    },
    EasingPreset {
        id: "ease_in_out_cubic",
        label: "Ease In-Out Cubic",
        x1: 0.65,
        y1: 0.0,
        x2: 0.35,
        y2: 1.0,
    },
    EasingPreset {
        id: "ease_in_quart",
        label: "Ease In Quart",
        x1: 0.5,
        y1: 0.0,
        x2: 0.75,
        y2: 0.0,
    },
    EasingPreset {
        id: "ease_out_quart",
        label: "Ease Out Quart",
        x1: 0.25,
        y1: 1.0,
        x2: 0.5,
        y2: 1.0,
    },
    EasingPreset {
        id: "ease_in_out_quart",
        label: "Ease In-Out Quart",
        x1: 0.76,
        y1: 0.0,
        x2: 0.24,
        y2: 1.0,
    },
    EasingPreset {
        id: "ease_in_quint",
        label: "Ease In Quint",
        x1: 0.64,
        y1: 0.0,
        x2: 0.78,
        y2: 0.0,
    },
    EasingPreset {
        id: "ease_out_quint",
        label: "Ease Out Quint",
        x1: 0.22,
        y1: 1.0,
        x2: 0.36,
        y2: 1.0,
    },
    EasingPreset {
        id: "ease_in_out_quint",
        label: "Ease In-Out Quint",
        x1: 0.83,
        y1: 0.0,
        x2: 0.17,
        y2: 1.0,
    },
    EasingPreset {
        id: "ease_in_expo",
        label: "Ease In Expo",
        x1: 0.7,
        y1: 0.0,
        x2: 0.84,
        y2: 0.0,
    },
    EasingPreset {
        id: "ease_out_expo",
        label: "Ease Out Expo",
        x1: 0.16,
        y1: 1.0,
        x2: 0.3,
        y2: 1.0,
    },
    EasingPreset {
        id: "ease_in_out_expo",
        label: "Ease In-Out Expo",
        x1: 0.87,
        y1: 0.0,
        x2: 0.13,
        y2: 1.0,
    },
    EasingPreset {
        id: "ease_out_back",
        label: "Ease Out Back",
        x1: 0.34,
        y1: 1.56,
        x2: 0.64,
        y2: 1.0,
    },
    EasingPreset {
        id: "ease_in_back",
        label: "Ease In Back",
        x1: 0.36,
        y1: 0.0,
        x2: 0.66,
        y2: -0.56,
    },
    EasingPreset {
        id: "ease_in_out_back",
        label: "Ease In-Out Back",
        x1: 0.68,
        y1: -0.6,
        x2: 0.32,
        y2: 1.6,
    },
    EasingPreset {
        id: "material_standard",
        label: "Material Standard",
        x1: 0.2,
        y1: 0.0,
        x2: 0.0,
        y2: 1.0,
    },
    EasingPreset {
        id: "material_decelerate",
        label: "Material Decelerate",
        x1: 0.0,
        y1: 0.0,
        x2: 0.2,
        y2: 1.0,
    },
    EasingPreset {
        id: "material_accelerate",
        label: "Material Accelerate",
        x1: 0.4,
        y1: 0.0,
        x2: 1.0,
        y2: 1.0,
    },
];

pub fn find_easing_preset(id: &str) -> Option<&'static EasingPreset> {
    EASING_PRESETS.iter().find(|p| p.id == id)
}

fn bezier_1d(t: f32, p1: f32, p2: f32) -> f32 {
    let inv = 1.0 - t;
    3.0 * inv * inv * t * p1 + 3.0 * inv * t * t * p2 + t * t * t
}

fn bezier_1d_deriv(t: f32, p1: f32, p2: f32) -> f32 {
    let inv = 1.0 - t;
    3.0 * inv * inv * p1 + 6.0 * inv * t * (p2 - p1) + 3.0 * t * t * (1.0 - p2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoints_and_overshoot_behave() {
        let lin = find_easing_preset("linear").unwrap();
        assert!((lin.sample_y(0.5) - 0.5).abs() < 1e-3);
        let back = find_easing_preset("ease_out_back").unwrap();
        assert!(back.sample_y(0.6) > 1.0);
    }
}
