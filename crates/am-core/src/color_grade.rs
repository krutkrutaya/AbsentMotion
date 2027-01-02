//! Color science utilities: sRGB/linear, RGB/HSL/HSV/OKLab, lift/gamma/gain,
//! `.cube` 3D LUT parsing and trilinear lookup, and luma/RGB histograms.

/// Normalized linear or display RGBA color (`0.0..=1.0`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RgbaF {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl RgbaF {
    #[inline]
    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    pub fn from_argb_u32(argb: u32) -> Self {
        Self {
            a: ((argb >> 24) & 0xff) as f32 / 255.0,
            r: ((argb >> 16) & 0xff) as f32 / 255.0,
            g: ((argb >> 8) & 0xff) as f32 / 255.0,
            b: (argb & 0xff) as f32 / 255.0,
        }
    }

    pub fn to_argb_u32(self) -> u32 {
        let a = (self.a.clamp(0.0, 1.0) * 255.0).round() as u32;
        let r = (self.r.clamp(0.0, 1.0) * 255.0).round() as u32;
        let g = (self.g.clamp(0.0, 1.0) * 255.0).round() as u32;
        let b = (self.b.clamp(0.0, 1.0) * 255.0).round() as u32;
        (a << 24) | (r << 16) | (g << 8) | b
    }

    #[inline]
    pub fn clamped(self) -> Self {
        Self {
            r: clamp_unit(self.r),
            g: clamp_unit(self.g),
            b: clamp_unit(self.b),
            a: clamp_unit(self.a),
        }
    }

    pub fn to_linear(self) -> Self {
        Self {
            r: srgb_to_linear(self.r),
            g: srgb_to_linear(self.g),
            b: srgb_to_linear(self.b),
            a: self.a,
        }
    }

    pub fn to_srgb(self) -> Self {
        Self {
            r: linear_to_srgb(self.r),
            g: linear_to_srgb(self.g),
            b: linear_to_srgb(self.b),
            a: self.a,
        }
    }

    pub fn luma_709(self) -> f32 {
        0.2126 * self.r + 0.7152 * self.g + 0.0722 * self.b
    }
}

#[inline]
fn clamp_unit(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

#[inline]
pub fn srgb_to_linear(c: f32) -> f32 {
    let c = clamp_unit(c);
    if c <= 0.040_45 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

#[inline]
pub fn linear_to_srgb(c: f32) -> f32 {
    let c = clamp_unit(c);
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

/// Convert RGB (`0..=1`) to HSV `(h_deg 0..360, s 0..1, v 0..1)`.
pub fn rgb_to_hsv(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let h = if d <= 1e-6 {
        0.0
    } else if (max - r).abs() <= 1e-6 {
        60.0 * (((g - b) / d).rem_euclid(6.0))
    } else if (max - g).abs() <= 1e-6 {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    let s = if max <= 1e-6 { 0.0 } else { d / max };
    (h, s, max)
}

/// Convert HSV `(h_deg, s, v)` to RGB (`0..=1`).
pub fn hsv_to_rgb(h_deg: f32, s: f32, v: f32) -> (f32, f32, f32) {
    let h = h_deg.rem_euclid(360.0);
    let s = clamp_unit(s);
    let v = clamp_unit(v);
    let c = v * s;
    let x = c * (1.0 - (((h / 60.0) % 2.0) - 1.0).abs());
    let m = v - c;
    let (r, g, b) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    (r + m, g + m, b + m)
}

/// Convert linear sRGB to OKLab `(L, a, b)`.
pub fn linear_rgb_to_oklab(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let l = 0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b;
    let m = 0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b;
    let s = 0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b;
    let l_ = l.max(0.0).cbrt();
    let m_ = m.max(0.0).cbrt();
    let s_ = s.max(0.0).cbrt();
    (
        0.210_454_26 * l_ + 0.793_617_8 * m_ - 0.004_072_047 * s_,
        1.977_998_5 * l_ - 2.428_592_2 * m_ + 0.450_593_7 * s_,
        0.025_904_037 * l_ + 0.782_771_77 * m_ - 0.808_675_77 * s_,
    )
}

/// Three-way lift / gamma / gain color grading parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GradeParams {
    pub lift: [f32; 3],
    pub gamma: [f32; 3],
    pub gain: [f32; 3],
    pub exposure_ev: f32,
    pub saturation: f32,
    pub temperature: f32,
    pub tint: f32,
}

impl Default for GradeParams {
    fn default() -> Self {
        Self {
            lift: [0.0, 0.0, 0.0],
            gamma: [1.0, 1.0, 1.0],
            gain: [1.0, 1.0, 1.0],
            exposure_ev: 0.0,
            saturation: 1.0,
            temperature: 0.0,
            tint: 0.0,
        }
    }
}

impl GradeParams {
    /// Apply this grade to a single [`RgbaF`] color in linear space.
    pub fn apply(&self, color: RgbaF) -> RgbaF {
        let exp = 2.0f32.powf(self.exposure_ev.clamp(-8.0, 8.0));
        let temp = self.temperature.clamp(-1.0, 1.0) * 0.15;
        let tint = self.tint.clamp(-1.0, 1.0) * 0.15;
        let mut ch = [color.r * exp, color.g * exp, color.b * exp];
        ch[0] += temp;
        ch[1] -= tint;
        ch[2] -= temp;

        for (i, c) in ch.iter_mut().enumerate() {
            let lifted = (*c + self.lift[i]) * self.gain[i].max(0.0);
            let g = self.gamma[i].clamp(0.1, 4.0);
            *c = lifted.max(0.0).powf(1.0 / g);
        }

        let luma = 0.2126 * ch[0] + 0.7152 * ch[1] + 0.0722 * ch[2];
        let sat = self.saturation.clamp(0.0, 4.0);
        RgbaF::new(
            (luma + (ch[0] - luma) * sat).clamp(0.0, 1.0),
            (luma + (ch[1] - luma) * sat).clamp(0.0, 1.0),
            (luma + (ch[2] - luma) * sat).clamp(0.0, 1.0),
            color.a,
        )
    }
}

/// 3D lookup table parsed from Adobe `.cube` format.
#[derive(Debug, Clone, PartialEq)]
pub struct Lut3D {
    pub title: String,
    pub size: usize,
    pub data: Vec<[f32; 3]>,
}

impl Lut3D {
    /// Build an identity cube LUT of edge length `size` (clamped to `2..=65`).
    pub fn identity(size: usize) -> Self {
        let n = size.clamp(2, 65);
        let mut data = Vec::with_capacity(n * n * n);
        let denom = (n - 1) as f32;
        for b in 0..n {
            for g in 0..n {
                for r in 0..n {
                    data.push([r as f32 / denom, g as f32 / denom, b as f32 / denom]);
                }
            }
        }
        Self {
            title: "Identity".into(),
            size: n,
            data,
        }
    }

    /// Parse a `.cube` 3D LUT text file.
    pub fn parse_cube(text: &str) -> Result<Self, String> {
        let mut title = String::new();
        let mut size = 0usize;
        let mut data = Vec::new();
        for line in text.lines() {
            let s = line.trim();
            if s.is_empty() || s.starts_with('#') {
                continue;
            }
            if let Some(rest) = s.strip_prefix("TITLE") {
                title = rest.trim().trim_matches('"').to_string();
                continue;
            }
            if let Some(rest) = s.strip_prefix("LUT_3D_SIZE") {
                size = rest
                    .trim()
                    .parse::<usize>()
                    .map_err(|_| "invalid LUT_3D_SIZE".to_string())?;
                if !(2..=65).contains(&size) {
                    return Err("LUT_3D_SIZE must be within 2..=65".to_string());
                }
                continue;
            }
            if s.starts_with("DOMAIN_") || s.starts_with("LUT_1D_SIZE") {
                continue;
            }
            let parts: Vec<&str> = s.split_whitespace().collect();
            if parts.len() == 3 {
                let r = parts[0].parse::<f32>().map_err(|_| "bad LUT r value")?;
                let g = parts[1].parse::<f32>().map_err(|_| "bad LUT g value")?;
                let b = parts[2].parse::<f32>().map_err(|_| "bad LUT b value")?;
                if !r.is_finite() || !g.is_finite() || !b.is_finite() {
                    return Err("non-finite value in LUT".to_string());
                }
                data.push([r, g, b]);
            }
        }
        let expected = size
            .checked_mul(size)
            .and_then(|v| v.checked_mul(size))
            .ok_or_else(|| "LUT size overflow".to_string())?;
        if size == 0 || data.len() != expected {
            return Err(format!(
                "expected {expected} LUT entries, got {}",
                data.len()
            ));
        }
        Ok(Self { title, size, data })
    }

    /// Trilinear lookup into the 3D LUT for normalized `(r, g, b)`.
    pub fn sample(&self, r: f32, g: f32, b: f32) -> [f32; 3] {
        let n = self.size;
        let max_idx = (n - 1) as f32;
        let fx = clamp_unit(r) * max_idx;
        let fy = clamp_unit(g) * max_idx;
        let fz = clamp_unit(b) * max_idx;
        let x0 = fx.floor() as usize;
        let y0 = fy.floor() as usize;
        let z0 = fz.floor() as usize;
        let x1 = (x0 + 1).min(n - 1);
        let y1 = (y0 + 1).min(n - 1);
        let z1 = (z0 + 1).min(n - 1);
        let tx = fx - x0 as f32;
        let ty = fy - y0 as f32;
        let tz = fz - z0 as f32;

        let at = |x: usize, y: usize, z: usize| self.data[(z * n + y) * n + x];
        let lerp3 = |a: [f32; 3], b: [f32; 3], t: f32| {
            [
                a[0] + (b[0] - a[0]) * t,
                a[1] + (b[1] - a[1]) * t,
                a[2] + (b[2] - a[2]) * t,
            ]
        };

        let c00 = lerp3(at(x0, y0, z0), at(x1, y0, z0), tx);
        let c10 = lerp3(at(x0, y1, z0), at(x1, y1, z0), tx);
        let c01 = lerp3(at(x0, y0, z1), at(x1, y0, z1), tx);
        let c11 = lerp3(at(x0, y1, z1), at(x1, y1, z1), tx);
        let c0 = lerp3(c00, c10, ty);
        let c1 = lerp3(c01, c11, ty);
        lerp3(c0, c1, tz)
    }

    /// Format this LUT back into `.cube` text.
    pub fn to_cube(&self) -> String {
        let mut out = String::new();
        if !self.title.is_empty() {
            out.push_str(&format!("TITLE \"{}\"\n", self.title));
        }
        out.push_str(&format!("LUT_3D_SIZE {}\n", self.size));
        for &[r, g, b] in &self.data {
            out.push_str(&format!("{r:.6} {g:.6} {b:.6}\n"));
        }
        out
    }
}

/// 256-bin RGBA/luma histogram computed from tightly packed RGBA8 pixels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Histogram {
    pub r: [u32; 256],
    pub g: [u32; 256],
    pub b: [u32; 256],
    pub luma: [u32; 256],
}

impl Histogram {
    pub fn from_rgba8(rgba: &[u8]) -> Self {
        let mut h = Self {
            r: [0; 256],
            g: [0; 256],
            b: [0; 256],
            luma: [0; 256],
        };
        for px in rgba.chunks_exact(4) {
            let r = px[0] as usize;
            let g = px[1] as usize;
            let b = px[2] as usize;
            let y = ((2126 * r + 7152 * g + 722 * b) / 10_000).min(255);
            h.r[r] += 1;
            h.g[g] += 1;
            h.b[b] += 1;
            h.luma[y] += 1;
        }
        h
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_conversions_and_lut_roundtrip() {
        let (h, s, v) = rgb_to_hsv(1.0, 0.5, 0.0);
        let (r, g, b) = hsv_to_rgb(h, s, v);
        assert!((r - 1.0).abs() < 1e-4 && (g - 0.5).abs() < 1e-4 && b.abs() < 1e-4);

        let (l, _, _) = linear_rgb_to_oklab(1.0, 1.0, 1.0);
        assert!((l - 1.0).abs() < 1e-3);

        let lut = Lut3D::identity(4);
        let cube = lut.to_cube();
        let parsed = Lut3D::parse_cube(&cube).unwrap();
        let sampled = parsed.sample(0.25, 0.5, 0.75);
        assert!((sampled[0] - 0.25).abs() < 1e-3);
        assert!((sampled[1] - 0.5).abs() < 1e-3);
        assert!((sampled[2] - 0.75).abs() < 1e-3);
    }

    #[test]
    fn grade_and_histogram_work() {
        let graded = GradeParams {
            saturation: 0.0,
            ..GradeParams::default()
        }
        .apply(RgbaF::new(0.8, 0.2, 0.2, 1.0));
        assert!((graded.r - graded.g).abs() < 1e-4);

        let hist = Histogram::from_rgba8(&[255, 0, 0, 255, 0, 255, 0, 255]);
        assert_eq!(hist.r[255], 1);
        assert_eq!(hist.g[255], 1);
    }
}
