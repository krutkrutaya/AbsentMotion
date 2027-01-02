//! After Effects keyframe easing conversion and blend mode mapping helpers.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AeEaseHandle {
    pub speed: f32,
    /// Influence in percent (`0.1..=100.0`).
    pub influence: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CubicBezier {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
}

/// Converts AE outgoing and incoming temporal ease handles into a normalized CSS/AM cubic-bezier.
pub fn ae_ease_to_cubic_bezier(
    out_ease: AeEaseHandle,
    in_ease: AeEaseHandle,
    avg_speed: f32,
) -> CubicBezier {
    let x1 = if out_ease.influence.is_finite() {
        (out_ease.influence / 100.0).clamp(0.01, 1.0)
    } else {
        0.33
    };
    let x2 = if in_ease.influence.is_finite() {
        1.0 - (in_ease.influence / 100.0).clamp(0.01, 1.0)
    } else {
        0.67
    };
    let denom = if avg_speed.is_finite() && avg_speed.abs() > 1e-5 {
        avg_speed
    } else {
        return CubicBezier {
            x1,
            y1: x1,
            x2,
            y2: x2,
        };
    };
    let y1 = ((out_ease.speed / denom) * x1).clamp(-1.0, 2.0);
    let y2 = (1.0 - (in_ease.speed / denom) * (1.0 - x2)).clamp(-1.0, 2.0);
    CubicBezier { x1, y1, x2, y2 }
}

/// Maps After Effects blend mode names to AbsentMotion XML blend attribute strings.
pub fn map_ae_blend_mode(ae_name: &str) -> &'static str {
    match ae_name.trim().to_ascii_lowercase().as_str() {
        "normal" => "normal",
        "multiply" => "multiply",
        "screen" => "screen",
        "overlay" => "overlay",
        "darken" => "darken",
        "lighten" => "lighten",
        "color dodge" | "color_dodge" | "add" => "colorDodge",
        "color burn" | "color_burn" => "colorBurn",
        "hard light" | "hard_light" => "hardLight",
        "soft light" | "soft_light" => "softLight",
        "difference" => "difference",
        "exclusion" => "exclusion",
        "hue" => "hue",
        "saturation" => "saturation",
        "color" => "color",
        "luminosity" => "luminosity",
        "linear dodge" | "linear_dodge" => "linearDodge",
        _ => "normal",
    }
}

/// Converts After Effects frame-based time to integer milliseconds.
pub fn ae_frames_to_ms(frames: f64, fps: f64) -> i32 {
    if !frames.is_finite() || !fps.is_finite() || fps <= 0.0 {
        return 0;
    }
    let ms = (frames * 1000.0 / fps).round();
    ms.clamp(i32::MIN as f64, i32::MAX as f64) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ease_conversion_clamps_valid_bezier() {
        let b = ae_ease_to_cubic_bezier(
            AeEaseHandle {
                speed: 0.0,
                influence: 33.3,
            },
            AeEaseHandle {
                speed: 0.0,
                influence: 33.3,
            },
            10.0,
        );
        assert!((b.x1 - 0.333).abs() < 1e-2);
        assert_eq!(b.y1, 0.0);
        assert!((b.x2 - 0.667).abs() < 1e-2);
        assert_eq!(b.y2, 1.0);
    }

    #[test]
    fn maps_blend_modes_and_frames() {
        assert_eq!(map_ae_blend_mode("Hard Light"), "hardLight");
        assert_eq!(map_ae_blend_mode("unknown"), "normal");
        assert_eq!(ae_frames_to_ms(30.0, 60.0), 500);
    }
}
