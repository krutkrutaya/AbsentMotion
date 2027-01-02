//! Common dimension, angle, and time unit conversion helpers for CSS/XML/editor fields.

pub fn deg_to_rad(deg: f32) -> f32 {
    deg * (std::f32::consts::PI / 180.0)
}

pub fn rad_to_deg(rad: f32) -> f32 {
    rad * (180.0 / std::f32::consts::PI)
}

pub fn turns_to_deg(turns: f32) -> f32 {
    turns * 360.0
}

pub fn ms_to_frames(ms: f64, fps: f64) -> f64 {
    if !ms.is_finite() || !fps.is_finite() || fps <= 0.0 {
        0.0
    } else {
        (ms * fps) / 1000.0
    }
}

pub fn frames_to_ms(frames: f64, fps: f64) -> f64 {
    if !frames.is_finite() || !fps.is_finite() || fps <= 0.0 {
        0.0
    } else {
        (frames * 1000.0) / fps
    }
}

pub fn inches_to_px(inches: f32, dpi: f32) -> f32 {
    inches * dpi.max(1.0)
}

pub fn mm_to_px(mm: f32, dpi: f32) -> f32 {
    (mm / 25.4) * dpi.max(1.0)
}

/// Formats byte counts as human-readable `B`, `KiB`, `MiB`, or `GiB`.
pub fn format_bytes(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = KIB * 1024.0;
    const GIB: f64 = MIB * 1024.0;
    let b = bytes as f64;
    if b >= GIB {
        format!("{:.2} GiB", b / GIB)
    } else if b >= MIB {
        format!("{:.1} MiB", b / MIB)
    } else if b >= KIB {
        format!("{:.1} KiB", b / KIB)
    } else {
        format!("{bytes} B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_conversions_roundtrip() {
        assert!((rad_to_deg(deg_to_rad(180.0)) - 180.0).abs() < 1e-3);
        assert!((frames_to_ms(ms_to_frames(500.0, 60.0), 60.0) - 500.0).abs() < 1e-3);
        assert_eq!(format_bytes(1024 * 1024 * 5), "5.0 MiB");
    }
}
