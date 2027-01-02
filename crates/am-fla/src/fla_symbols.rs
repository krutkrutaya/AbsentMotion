//! Flash DOM symbol/library item metadata and classic tween easing helpers.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymbolKind {
    Graphic,
    MovieClip,
    Button,
}

impl SymbolKind {
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "movieclip" | "movie clip" => Self::MovieClip,
            "button" => Self::Button,
            _ => Self::Graphic,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlaSymbolDef {
    pub name: String,
    pub kind: SymbolKind,
    pub layer_count: usize,
    pub frame_count: usize,
}

/// Converts Flash classic tween acceleration (`-100..=100`) to a normalized cubic-bezier curve.
/// Negative values ease in; positive values ease out.
pub fn flash_accel_to_bezier(acceleration: i32) -> [f32; 4] {
    let a = (acceleration.clamp(-100, 100) as f32) / 100.0;
    if a.abs() < 0.01 {
        return [0.0, 0.0, 1.0, 1.0];
    }
    if a > 0.0 {
        // Ease-out
        [0.0, a * 0.5, 1.0 - a * 0.4, 1.0]
    } else {
        // Ease-in
        let p = -a;
        [p * 0.4, 0.0, 1.0, 1.0 - p * 0.5]
    }
}

/// Converts a Flash frame index (0-based) to milliseconds at `fps`.
pub fn fla_frame_to_ms(frame_idx: usize, fps: f32) -> i32 {
    if !fps.is_finite() || fps <= 0.0 {
        return 0;
    }
    ((frame_idx as f64 * 1000.0) / fps as f64)
        .round()
        .clamp(0.0, i32::MAX as f64) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_flash_accel_and_frames() {
        assert_eq!(flash_accel_to_bezier(0), [0.0, 0.0, 1.0, 1.0]);
        let ease_out = flash_accel_to_bezier(100);
        assert!(ease_out[1] > 0.0);
        assert_eq!(fla_frame_to_ms(24, 24.0), 1000);
        assert_eq!(SymbolKind::parse("movie clip"), SymbolKind::MovieClip);
    }
}
