//! Procedural brush preset definitions and dab-spacing interpolation.
//!
//! Ported conceptually from `shared/kotlin/app/absentmotion/brushes/`.

/// Brush tip shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BrushTip {
    #[default]
    Round,
    Square,
    Calligraphy,
}

/// Brush preset descriptor.
#[derive(Debug, Clone, PartialEq)]
pub struct BrushPreset {
    pub id: String,
    pub name: String,
    pub tip: BrushTip,
    pub size: f32,
    pub spacing: f32,
    pub hardness: f32,
    pub pressure_size: bool,
}

impl BrushPreset {
    /// Built-in default round brush presets.
    pub fn built_ins() -> Vec<Self> {
        vec![
            Self {
                id: "pen".into(),
                name: "Hard Pen".into(),
                tip: BrushTip::Round,
                size: 8.0,
                spacing: 0.15,
                hardness: 0.95,
                pressure_size: true,
            },
            Self {
                id: "soft".into(),
                name: "Soft Airbrush".into(),
                tip: BrushTip::Round,
                size: 48.0,
                spacing: 0.12,
                hardness: 0.15,
                pressure_size: false,
            },
            Self {
                id: "marker".into(),
                name: "Calligraphy Marker".into(),
                tip: BrushTip::Calligraphy,
                size: 18.0,
                spacing: 0.1,
                hardness: 0.85,
                pressure_size: true,
            },
        ]
    }
}

/// Placed brush dab along a stroke segment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BrushDab {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
}

/// Distribute brush dabs evenly along `(x0, y0) -> (x1, y1)` using `step_px`.
pub fn interpolate_dabs(
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    radius: f32,
    step_px: f32,
) -> Vec<BrushDab> {
    let r = radius.clamp(0.5, 256.0);
    let step = step_px.max(0.5);
    let dx = x1 - x0;
    let dy = y1 - y0;
    let dist = (dx * dx + dy * dy).sqrt();
    if !dist.is_finite() || dist == 0.0 {
        return vec![BrushDab {
            x: x0,
            y: y0,
            radius: r,
        }];
    }
    let count = ((dist / step).ceil() as usize).clamp(1, 4096);
    let mut dabs = Vec::with_capacity(count + 1);
    for i in 0..=count {
        let t = i as f32 / count as f32;
        dabs.push(BrushDab {
            x: x0 + dx * t,
            y: y0 + dy * t,
            radius: r,
        });
    }
    dabs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brush_dabs_and_builtins() {
        assert_eq!(BrushPreset::built_ins().len(), 3);
        let dabs = interpolate_dabs(0.0, 0.0, 100.0, 0.0, 6.0, 10.0);
        assert_eq!(dabs.len(), 11);
        assert_eq!((dabs[0].x, dabs[10].x), (0.0, 100.0));
    }
}
