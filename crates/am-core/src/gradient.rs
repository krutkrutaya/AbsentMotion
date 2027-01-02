//! Multi-stop gradient model: linear, radial, and sweep gradients with LUT sampling.

use crate::color::{argb_channels, format_color, from_argb_channels, lerp_color, parse_color};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GradientKind {
    #[default]
    Linear,
    Radial,
    Sweep,
}

impl GradientKind {
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "radial" => Self::Radial,
            "sweep" | "conic" | "angular" => Self::Sweep,
            _ => Self::Linear,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Linear => "linear",
            Self::Radial => "radial",
            Self::Sweep => "sweep",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GradientStop {
    /// Position normalized in `[0.0, 1.0]`.
    pub pos: f32,
    pub argb: u32,
}

impl GradientStop {
    pub fn new(pos: f32, argb: u32) -> Self {
        let p = if pos.is_finite() {
            pos.clamp(0.0, 1.0)
        } else {
            0.0
        };
        Self { pos: p, argb }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Gradient {
    pub kind: GradientKind,
    pub start: [f32; 2],
    pub end: [f32; 2],
    pub stops: Vec<GradientStop>,
}

impl Default for Gradient {
    fn default() -> Self {
        Self {
            kind: GradientKind::Linear,
            start: [0.0, 0.5],
            end: [1.0, 0.5],
            stops: vec![
                GradientStop::new(0.0, 0xFF00_0000),
                GradientStop::new(1.0, 0xFFFF_FFFF),
            ],
        }
    }
}

impl Gradient {
    pub fn two_color(kind: GradientKind, start_argb: u32, end_argb: u32) -> Self {
        Self {
            kind,
            stops: vec![
                GradientStop::new(0.0, start_argb),
                GradientStop::new(1.0, end_argb),
            ],
            ..Self::default()
        }
    }

    pub fn sort_stops(&mut self) {
        self.stops.sort_by(|a, b| {
            a.pos
                .partial_cmp(&b.pos)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
    }

    pub fn add_stop(&mut self, pos: f32, argb: u32) {
        if self.stops.len() >= 64 {
            return;
        }
        self.stops.push(GradientStop::new(pos, argb));
        self.sort_stops();
    }

    pub fn reverse(&mut self) {
        for s in &mut self.stops {
            s.pos = (1.0 - s.pos).clamp(0.0, 1.0);
        }
        self.sort_stops();
    }

    /// Samples the gradient color at normalized position `t` in `[0.0, 1.0]`.
    pub fn sample(&self, t: f32) -> u32 {
        if self.stops.is_empty() {
            return 0xFF00_0000;
        }
        let u = if t.is_finite() {
            t.clamp(0.0, 1.0)
        } else {
            0.0
        };
        if self.stops.len() == 1 || u <= self.stops[0].pos {
            return self.stops[0].argb;
        }
        let last = self.stops[self.stops.len() - 1];
        if u >= last.pos {
            return last.argb;
        }
        for pair in self.stops.windows(2) {
            let a = pair[0];
            let b = pair[1];
            if u >= a.pos && u <= b.pos {
                let span = (b.pos - a.pos).max(1e-6);
                let local_t = ((u - a.pos) / span).clamp(0.0, 1.0);
                return lerp_color(a.argb, b.argb, local_t);
            }
        }
        last.argb
    }

    /// Evaluates the gradient at a normalized UV coordinate `[u, v]` in `[0, 1]`.
    pub fn sample_uv(&self, u: f32, v: f32) -> u32 {
        let dx = self.end[0] - self.start[0];
        let dy = self.end[1] - self.start[1];
        let t = match self.kind {
            GradientKind::Linear => {
                let len_sq = dx * dx + dy * dy;
                if len_sq <= 1e-6 {
                    0.0
                } else {
                    ((u - self.start[0]) * dx + (v - self.start[1]) * dy) / len_sq
                }
            }
            GradientKind::Radial => {
                let r = (dx * dx + dy * dy).sqrt().max(1e-4);
                let pu = u - self.start[0];
                let pv = v - self.start[1];
                (pu * pu + pv * pv).sqrt() / r
            }
            GradientKind::Sweep => {
                let ang = (v - self.start[1]).atan2(u - self.start[0]);
                let base = dy.atan2(dx);
                ((ang - base).rem_euclid(std::f32::consts::TAU)) / std::f32::consts::TAU
            }
        };
        self.sample(t)
    }

    /// Builds a 256-entry RGBA lookup table for fast CPU gradient fills.
    pub fn build_lut_256(&self) -> [[u8; 4]; 256] {
        let mut lut = [[0u8; 4]; 256];
        for (i, slot) in lut.iter_mut().enumerate() {
            let argb = self.sample(i as f32 / 255.0);
            let (a, r, g, b) = argb_channels(argb);
            *slot = [r, g, b, a];
        }
        lut
    }

    /// Serializes stops as `"0.000:#ff000000,1.000:#ffffffff"`.
    pub fn serialize_stops(&self) -> String {
        self.stops
            .iter()
            .map(|s| format!("{:.3}:{}", s.pos, format_color(s.argb)))
            .collect::<Vec<_>>()
            .join(",")
    }

    pub fn parse_stops(raw: &str) -> Vec<GradientStop> {
        let mut out = Vec::new();
        for token in raw.split(',') {
            let Some((pos_s, col_s)) = token.trim().split_once(':') else {
                continue;
            };
            let (Ok(pos), Some(argb)) = (pos_s.trim().parse::<f32>(), parse_color(col_s.trim()))
            else {
                continue;
            };
            out.push(GradientStop::new(pos, argb));
        }
        out.sort_by(|a, b| {
            a.pos
                .partial_cmp(&b.pos)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        out
    }

    pub fn avg_color(&self) -> u32 {
        if self.stops.is_empty() {
            return 0xFF00_0000;
        }
        let mut sa = 0u32;
        let mut sr = 0u32;
        let mut sg = 0u32;
        let mut sb = 0u32;
        for s in &self.stops {
            let (a, r, g, b) = argb_channels(s.argb);
            sa += a as u32;
            sr += r as u32;
            sg += g as u32;
            sb += b as u32;
        }
        let n = self.stops.len() as u32;
        from_argb_channels(
            (sa / n) as u8,
            (sr / n) as u8,
            (sg / n) as u8,
            (sb / n) as u8,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gradient_sampling_and_serialization_roundtrip() {
        let mut g = Gradient::two_color(GradientKind::Linear, 0xFFFF_0000, 0xFF00_00FF);
        g.add_stop(0.5, 0xFF00_FF00);
        assert_eq!(g.sample(0.5), 0xFF00_FF00);
        let ser = g.serialize_stops();
        let parsed = Gradient::parse_stops(&ser);
        assert_eq!(parsed.len(), 3);
        assert_eq!(parsed[1].argb, 0xFF00_FF00);
    }

    #[test]
    fn lut_and_uv_sampling() {
        let g = Gradient::two_color(GradientKind::Linear, 0xFF00_0000, 0xFFFF_FFFF);
        let lut = g.build_lut_256();
        assert_eq!(lut[0], [0, 0, 0, 255]);
        assert_eq!(lut[255], [255, 255, 255, 255]);
        assert_eq!(g.sample_uv(0.0, 0.5), 0xFF00_0000);
        assert_eq!(g.sample_uv(1.0, 0.5), 0xFFFF_FFFF);
    }
}
