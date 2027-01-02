//! Color picker state: HSV/RGB/Alpha model, hex formatting/parsing, and recent swatch LRU.

use crate::theme::Argb;

pub const MAX_RECENT_SWATCHES: usize = 16;

#[derive(Debug, Clone, PartialEq)]
pub struct ColorPickerState {
    /// Hue in degrees `[0.0, 360.0)`.
    pub hue: f32,
    /// Saturation `[0.0, 1.0]`.
    pub sat: f32,
    /// Value/brightness `[0.0, 1.0]`.
    pub val: f32,
    /// Alpha `[0.0, 1.0]`.
    pub alpha: f32,
    pub recent: Vec<Argb>,
}

impl Default for ColorPickerState {
    fn default() -> Self {
        Self {
            hue: 16.0,
            sat: 0.6,
            val: 1.0,
            alpha: 1.0,
            recent: Vec::new(),
        }
    }
}

impl ColorPickerState {
    pub fn to_argb(&self) -> Argb {
        let (r, g, b) = hsv_to_rgb(self.hue, self.sat, self.val);
        let a = (self.alpha.clamp(0.0, 1.0) * 255.0).round() as u32;
        let ri = (r.clamp(0.0, 1.0) * 255.0).round() as u32;
        let gi = (g.clamp(0.0, 1.0) * 255.0).round() as u32;
        let bi = (b.clamp(0.0, 1.0) * 255.0).round() as u32;
        Argb((a << 24) | (ri << 16) | (gi << 8) | bi)
    }

    pub fn set_from_argb(&mut self, argb: Argb) {
        let a = ((argb.0 >> 24) & 0xFF) as f32 / 255.0;
        let r = ((argb.0 >> 16) & 0xFF) as f32 / 255.0;
        let g = ((argb.0 >> 8) & 0xFF) as f32 / 255.0;
        let b = (argb.0 & 0xFF) as f32 / 255.0;
        let (h, s, v) = rgb_to_hsv(r, g, b);
        self.hue = h;
        self.sat = s;
        self.val = v;
        self.alpha = a;
    }

    pub fn set_hex(&mut self, hex: &str) -> bool {
        let Some(c) = Argb::parse_hex(hex) else {
            return false;
        };
        self.set_from_argb(c);
        true
    }

    pub fn to_hex(&self) -> String {
        format!("#{:08x}", self.to_argb().0)
    }

    pub fn commit_recent(&mut self) {
        let c = self.to_argb();
        self.recent.retain(|&x| x != c);
        self.recent.insert(0, c);
        self.recent.truncate(MAX_RECENT_SWATCHES);
    }
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
    let h = h.rem_euclid(360.0);
    let s = s.clamp(0.0, 1.0);
    let v = v.clamp(0.0, 1.0);
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r1, g1, b1) = match (h / 60.0) as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    (r1 + m, g1 + m, b1 + m)
}

fn rgb_to_hsv(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let h = if d <= 1e-5 {
        0.0
    } else if (max - r).abs() < 1e-5 {
        60.0 * (((g - b) / d).rem_euclid(6.0))
    } else if (max - g).abs() < 1e-5 {
        60.0 * (((b - r) / d) + 2.0)
    } else {
        60.0 * (((r - g) / d) + 4.0)
    };
    let s = if max <= 1e-5 { 0.0 } else { d / max };
    (h, s, max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_roundtrip_and_recent_lru() {
        let mut picker = ColorPickerState::default();
        assert!(picker.set_hex("#ff336699"));
        picker.commit_recent();
        assert_eq!(picker.to_argb(), Argb(0xFF33_6699));
        assert_eq!(picker.recent.len(), 1);
    }
}
