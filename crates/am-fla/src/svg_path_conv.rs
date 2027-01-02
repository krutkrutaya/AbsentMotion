//! Flash XFL compact edge coordinate conversion (`1 px = 20 twips`) and path segment helpers.

pub const TWIPS_PER_PIXEL: f32 = 20.0;

#[inline]
pub fn twips_to_px(twips: f32) -> f32 {
    if twips.is_finite() {
        twips / TWIPS_PER_PIXEL
    } else {
        0.0
    }
}

#[inline]
pub fn px_to_twips(px: f32) -> f32 {
    if px.is_finite() {
        px * TWIPS_PER_PIXEL
    } else {
        0.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EdgeCmd {
    MoveTo(f32, f32),
    LineTo(f32, f32),
    QuadTo { cx: f32, cy: f32, x: f32, y: f32 },
}

/// Converts a sequence of parsed Flash edge commands (in pixels) to an SVG `d` path string.
pub fn edge_cmds_to_svg_d(cmds: &[EdgeCmd]) -> String {
    let mut parts = Vec::with_capacity(cmds.len());
    for cmd in cmds {
        match *cmd {
            EdgeCmd::MoveTo(x, y) => parts.push(format!("M {x:.2} {y:.2}")),
            EdgeCmd::LineTo(x, y) => parts.push(format!("L {x:.2} {y:.2}")),
            EdgeCmd::QuadTo { cx, cy, x, y } => {
                parts.push(format!("Q {cx:.2} {cy:.2} {x:.2} {y:.2}"))
            }
        }
    }
    parts.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twips_and_svg_d_conversion() {
        assert!((twips_to_px(200.0) - 10.0).abs() < 1e-4);
        let d = edge_cmds_to_svg_d(&[
            EdgeCmd::MoveTo(0.0, 0.0),
            EdgeCmd::LineTo(10.0, 0.0),
            EdgeCmd::QuadTo {
                cx: 15.0,
                cy: 10.0,
                x: 20.0,
                y: 0.0,
            },
        ]);
        assert!(d.starts_with("M 0.00 0.00"));
        assert!(d.contains("Q 15.00 10.00 20.00 0.00"));
    }
}
