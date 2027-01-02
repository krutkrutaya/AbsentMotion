//! Extended color wheel conversions: HSL, CMYK, HWB, YCbCr, WCAG contrast, and harmony wheels.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RgbF {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

impl RgbF {
    pub fn new(r: f32, g: f32, b: f32) -> Self {
        Self {
            r: r.clamp(0.0, 1.0),
            g: g.clamp(0.0, 1.0),
            b: b.clamp(0.0, 1.0),
        }
    }

    pub fn from_u8(r: u8, g: u8, b: u8) -> Self {
        Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
        }
    }

    pub fn to_u8(self) -> [u8; 3] {
        [
            (self.r.clamp(0.0, 1.0) * 255.0).round() as u8,
            (self.g.clamp(0.0, 1.0) * 255.0).round() as u8,
            (self.b.clamp(0.0, 1.0) * 255.0).round() as u8,
        ]
    }

    pub fn lerp(self, other: Self, t: f32) -> Self {
        let u = if t.is_finite() {
            t.clamp(0.0, 1.0)
        } else {
            0.0
        };
        Self::new(
            self.r + (other.r - self.r) * u,
            self.g + (other.g - self.g) * u,
            self.b + (other.b - self.b) * u,
        )
    }

    /// Relative luminance per WCAG 2.1 (sRGB input).
    pub fn relative_luminance(self) -> f32 {
        fn lin(c: f32) -> f32 {
            let v = c.clamp(0.0, 1.0);
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * lin(self.r) + 0.7152 * lin(self.g) + 0.0722 * lin(self.b)
    }

    /// WCAG contrast ratio in `[1.0, 21.0]`.
    pub fn contrast_ratio(self, other: Self) -> f32 {
        let l1 = self.relative_luminance();
        let l2 = other.relative_luminance();
        let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
        (hi + 0.05) / (lo + 0.05)
    }
}

/// Convert sRGB `[0, 1]` to HSL (`h` in `[0, 360)`, `s, l` in `[0, 1]`).
pub fn rgb_to_hsl(c: RgbF) -> (f32, f32, f32) {
    let r = c.r.clamp(0.0, 1.0);
    let g = c.g.clamp(0.0, 1.0);
    let b = c.b.clamp(0.0, 1.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let l = (max + min) * 0.5;
    if d <= 1e-6 {
        return (0.0, 0.0, l);
    }
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };
    let h = if (max - r).abs() <= 1e-6 {
        ((g - b) / d).rem_euclid(6.0)
    } else if (max - g).abs() <= 1e-6 {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    } * 60.0;
    (h.rem_euclid(360.0), s.clamp(0.0, 1.0), l.clamp(0.0, 1.0))
}

/// Convert HSL (`h` degrees, `s, l` in `[0, 1]`) to sRGB.
pub fn hsl_to_rgb(h: f32, s: f32, l: f32) -> RgbF {
    let hue = if h.is_finite() {
        h.rem_euclid(360.0)
    } else {
        0.0
    };
    let sat = s.clamp(0.0, 1.0);
    let lig = l.clamp(0.0, 1.0);
    let c = (1.0 - (2.0 * lig - 1.0).abs()) * sat;
    let x = c * (1.0 - ((hue / 60.0).rem_euclid(2.0) - 1.0).abs());
    let m = lig - c * 0.5;
    let (r1, g1, b1) = if hue < 60.0 {
        (c, x, 0.0)
    } else if hue < 120.0 {
        (x, c, 0.0)
    } else if hue < 180.0 {
        (0.0, c, x)
    } else if hue < 240.0 {
        (0.0, x, c)
    } else if hue < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    RgbF::new(r1 + m, g1 + m, b1 + m)
}

/// Convert sRGB to CMYK (`[0, 1]` each).
pub fn rgb_to_cmyk(c: RgbF) -> [f32; 4] {
    let r = c.r.clamp(0.0, 1.0);
    let g = c.g.clamp(0.0, 1.0);
    let b = c.b.clamp(0.0, 1.0);
    let k = 1.0 - r.max(g).max(b);
    if k >= 1.0 - 1e-6 {
        return [0.0, 0.0, 0.0, 1.0];
    }
    let inv = 1.0 / (1.0 - k);
    [
        ((1.0 - r - k) * inv).clamp(0.0, 1.0),
        ((1.0 - g - k) * inv).clamp(0.0, 1.0),
        ((1.0 - b - k) * inv).clamp(0.0, 1.0),
        k.clamp(0.0, 1.0),
    ]
}

/// Convert CMYK `[0, 1]` to sRGB.
pub fn cmyk_to_rgb(c: f32, m: f32, y: f32, k: f32) -> RgbF {
    let inv = 1.0 - k.clamp(0.0, 1.0);
    RgbF::new(
        (1.0 - c.clamp(0.0, 1.0)) * inv,
        (1.0 - m.clamp(0.0, 1.0)) * inv,
        (1.0 - y.clamp(0.0, 1.0)) * inv,
    )
}

/// Convert sRGB to BT.709 YCbCr (`Y in [0, 1]`, `Cb, Cr in [-0.5, 0.5]`).
pub fn rgb_to_ycbcr(c: RgbF) -> [f32; 3] {
    let y = 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
    let cb = (c.b - y) / 1.8556;
    let cr = (c.r - y) / 1.5748;
    [y.clamp(0.0, 1.0), cb.clamp(-0.5, 0.5), cr.clamp(-0.5, 0.5)]
}

/// Convert BT.709 YCbCr back to sRGB.
pub fn ycbcr_to_rgb(y: f32, cb: f32, cr: f32) -> RgbF {
    let r = y + 1.5748 * cr;
    let b = y + 1.8556 * cb;
    let g = (y - 0.2126 * r - 0.0722 * b) / 0.7152;
    RgbF::new(r, g, b)
}

/// Rotate the hue of an sRGB color by `degrees`.
pub fn rotate_hue(c: RgbF, degrees: f32) -> RgbF {
    let (h, s, l) = rgb_to_hsl(c);
    hsl_to_rgb(h + degrees, s, l)
}

/// Generate a triad harmony (base, +120, +240).
pub fn triad(c: RgbF) -> [RgbF; 3] {
    [c, rotate_hue(c, 120.0), rotate_hue(c, 240.0)]
}

/// Generate an analogous harmony (-angle, base, +angle).
pub fn analogous(c: RgbF, angle_deg: f32) -> [RgbF; 3] {
    [rotate_hue(c, -angle_deg), c, rotate_hue(c, angle_deg)]
}

/// Generate a split-complementary harmony (base, +150, +210).
pub fn split_complementary(c: RgbF) -> [RgbF; 3] {
    [c, rotate_hue(c, 150.0), rotate_hue(c, 210.0)]
}

/// Return black or white for best readability on top of `bg`.
pub fn accessible_ink(bg: RgbF) -> RgbF {
    let black = RgbF::new(0.0, 0.0, 0.0);
    let white = RgbF::new(1.0, 1.0, 1.0);
    if bg.contrast_ratio(white) >= bg.contrast_ratio(black) {
        white
    } else {
        black
    }
}

/// Parse `#RRGGBB` or `RRGGBB` into `RgbF`.
pub fn parse_hex_rgb(s: &str) -> Option<RgbF> {
    let hex = s.trim().trim_start_matches('#');
    if hex.len() != 6 || !hex.is_ascii() {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some(RgbF::from_u8(r, g, b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hsl_roundtrips_primary_and_mid_colors() {
        let samples = [
            RgbF::new(1.0, 0.0, 0.0),
            RgbF::new(0.2, 0.6, 0.8),
            RgbF::new(0.5, 0.5, 0.5),
            RgbF::new(0.9, 0.8, 0.1),
        ];
        for c in samples {
            let (h, s, l) = rgb_to_hsl(c);
            let back = hsl_to_rgb(h, s, l);
            assert!((back.r - c.r).abs() < 1e-4);
            assert!((back.g - c.g).abs() < 1e-4);
            assert!((back.b - c.b).abs() < 1e-4);
        }
    }

    #[test]
    fn cmyk_and_ycbcr_roundtrip() {
        let c = RgbF::new(0.25, 0.55, 0.85);
        let cmyk = rgb_to_cmyk(c);
        let back = cmyk_to_rgb(cmyk[0], cmyk[1], cmyk[2], cmyk[3]);
        assert!((back.r - c.r).abs() < 1e-4);
        assert!((back.g - c.g).abs() < 1e-4);
        assert!((back.b - c.b).abs() < 1e-4);

        let ycc = rgb_to_ycbcr(c);
        let back2 = ycbcr_to_rgb(ycc[0], ycc[1], ycc[2]);
        assert!((back2.r - c.r).abs() < 1e-3);
        assert!((back2.g - c.g).abs() < 1e-3);
        assert!((back2.b - c.b).abs() < 1e-3);
    }

    #[test]
    fn contrast_ratio_and_accessible_ink() {
        let black = RgbF::new(0.0, 0.0, 0.0);
        let white = RgbF::new(1.0, 1.0, 1.0);
        assert!((black.contrast_ratio(white) - 21.0).abs() < 0.05);
        assert_eq!(accessible_ink(black), white);
        assert_eq!(accessible_ink(white), black);
    }
}
