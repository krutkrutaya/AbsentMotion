//! Adobe `.cube` 3D LUT parser and serializer with strict bounds validation.

pub const MAX_CUBE_LUT_SIZE: usize = 65;

#[derive(Debug, Clone, PartialEq)]
pub struct CubeLut {
    pub title: Option<String>,
    pub size: usize,
    pub domain_min: [f32; 3],
    pub domain_max: [f32; 3],
    /// Entries stored in red-fastest order (`size^3` elements).
    pub data: Vec<[f32; 3]>,
}

impl CubeLut {
    pub fn identity(size: usize) -> Self {
        let n = size.clamp(2, MAX_CUBE_LUT_SIZE);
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
            title: Some("Identity".into()),
            size: n,
            domain_min: [0.0; 3],
            domain_max: [1.0; 3],
            data,
        }
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let mut title = None;
        let mut size: Option<usize> = None;
        let mut domain_min = [0.0f32; 3];
        let mut domain_max = [1.0f32; 3];
        let mut data = Vec::new();

        for raw_line in text.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(rest) = line.strip_prefix("TITLE") {
                let t = rest.trim().trim_matches('"').to_string();
                if !t.is_empty() {
                    title = Some(t);
                }
                continue;
            }
            if let Some(rest) = line.strip_prefix("LUT_3D_SIZE") {
                let n = rest
                    .trim()
                    .parse::<usize>()
                    .map_err(|_| "invalid LUT_3D_SIZE")?;
                if n < 2 || n > MAX_CUBE_LUT_SIZE {
                    return Err(format!(
                        "LUT_3D_SIZE {n} out of range 2..={MAX_CUBE_LUT_SIZE}"
                    ));
                }
                size = Some(n);
                continue;
            }
            if let Some(rest) = line.strip_prefix("DOMAIN_MIN") {
                if let Some(v) = parse_triple(rest) {
                    domain_min = v;
                }
                continue;
            }
            if let Some(rest) = line.strip_prefix("DOMAIN_MAX") {
                if let Some(v) = parse_triple(rest) {
                    domain_max = v;
                }
                continue;
            }
            if let Some(rgb) = parse_triple(line) {
                data.push(rgb);
            }
        }

        let n = size.ok_or("missing LUT_3D_SIZE")?;
        let expected = n
            .checked_mul(n)
            .and_then(|v| v.checked_mul(n))
            .ok_or("LUT size overflow")?;
        if data.len() != expected {
            return Err(format!(
                "LUT entry count mismatch: expected {expected}, got {}",
                data.len()
            ));
        }

        Ok(Self {
            title,
            size: n,
            domain_min,
            domain_max,
            data,
        })
    }

    pub fn to_cube_string(&self) -> String {
        let mut out = String::new();
        if let Some(t) = &self.title {
            out.push_str(&format!("TITLE \"{t}\"\n"));
        }
        out.push_str(&format!("LUT_3D_SIZE {}\n", self.size));
        for rgb in &self.data {
            out.push_str(&format!("{:.6} {:.6} {:.6}\n", rgb[0], rgb[1], rgb[2]));
        }
        out
    }

    /// Trilinear lookup into the 3D LUT.
    pub fn sample(&self, rgb: [f32; 3]) -> [f32; 3] {
        let n = self.size;
        if n < 2 || self.data.len() < n * n * n {
            return rgb;
        }
        let max_i = (n - 1) as f32;
        let norm = |v: f32, c: usize| -> f32 {
            let span = (self.domain_max[c] - self.domain_min[c]).max(1e-5);
            ((v - self.domain_min[c]) / span).clamp(0.0, 1.0) * max_i
        };
        let rf = norm(rgb[0], 0);
        let gf = norm(rgb[1], 1);
        let bf = norm(rgb[2], 2);

        let r0 = rf.floor() as usize;
        let g0 = gf.floor() as usize;
        let b0 = bf.floor() as usize;
        let r1 = (r0 + 1).min(n - 1);
        let g1 = (g0 + 1).min(n - 1);
        let b1 = (b0 + 1).min(n - 1);
        let tr = rf - r0 as f32;
        let tg = gf - g0 as f32;
        let tb = bf - b0 as f32;

        let at = |r: usize, g: usize, b: usize| self.data[(b * n + g) * n + r];
        let mix3 = |a: [f32; 3], b: [f32; 3], t: f32| {
            [
                a[0] + (b[0] - a[0]) * t,
                a[1] + (b[1] - a[1]) * t,
                a[2] + (b[2] - a[2]) * t,
            ]
        };

        let c00 = mix3(at(r0, g0, b0), at(r1, g0, b0), tr);
        let c10 = mix3(at(r0, g1, b0), at(r1, g1, b0), tr);
        let c01 = mix3(at(r0, g0, b1), at(r1, g0, b1), tr);
        let c11 = mix3(at(r0, g1, b1), at(r1, g1, b1), tr);
        let c0 = mix3(c00, c10, tg);
        let c1 = mix3(c01, c11, tg);
        mix3(c0, c1, tb)
    }
}

fn parse_triple(s: &str) -> Option<[f32; 3]> {
    let mut it = s.split_whitespace();
    let r = it.next()?.parse::<f32>().ok()?;
    let g = it.next()?.parse::<f32>().ok()?;
    let b = it.next()?.parse::<f32>().ok()?;
    if r.is_finite() && g.is_finite() && b.is_finite() {
        Some([r, g, b])
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cube_roundtrip_and_trilinear_sample() {
        let lut = CubeLut::identity(2);
        let text = lut.to_cube_string();
        let parsed = CubeLut::parse(&text).unwrap();
        let out = parsed.sample([0.25, 0.5, 0.75]);
        assert!((out[0] - 0.25).abs() < 1e-4);
        assert!((out[1] - 0.5).abs() < 1e-4);
        assert!((out[2] - 0.75).abs() < 1e-4);
    }
}
