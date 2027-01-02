//! RGBA8 histogram computation, auto-levels percentile clipping, and contrast equalization.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbHistogram {
    pub r: [u32; 256],
    pub g: [u32; 256],
    pub b: [u32; 256],
    pub luma: [u32; 256],
    pub total_pixels: u32,
}

impl Default for RgbHistogram {
    fn default() -> Self {
        Self {
            r: [0; 256],
            g: [0; 256],
            b: [0; 256],
            luma: [0; 256],
            total_pixels: 0,
        }
    }
}

impl RgbHistogram {
    pub fn from_rgba8(rgba: &[u8]) -> Self {
        let mut hist = Self::default();
        for px in rgba.chunks_exact(4) {
            hist.r[px[0] as usize] += 1;
            hist.g[px[1] as usize] += 1;
            hist.b[px[2] as usize] += 1;
            let l = ((0.2126 * px[0] as f32 + 0.7152 * px[1] as f32 + 0.0722 * px[2] as f32)
                .round()
                .clamp(0.0, 255.0)) as usize;
            hist.luma[l] += 1;
            hist.total_pixels = hist.total_pixels.saturating_add(1);
        }
        hist
    }

    /// Finds `(low_bin, high_bin)` covering the central fraction after clipping `clip_frac` per tail.
    pub fn luma_percentile_bounds(&self, clip_frac: f32) -> (u8, u8) {
        if self.total_pixels == 0 {
            return (0, 255);
        }
        let clip = if clip_frac.is_finite() {
            clip_frac.clamp(0.0, 0.25)
        } else {
            0.01
        };
        let target = (self.total_pixels as f32 * clip).round() as u32;
        let mut acc = 0u32;
        let mut lo = 0u8;
        for (i, &c) in self.luma.iter().enumerate() {
            acc = acc.saturating_add(c);
            if c > 0 && acc >= target {
                lo = i as u8;
                break;
            }
        }
        acc = 0;
        let mut hi = 255u8;
        for (i, &c) in self.luma.iter().enumerate().rev() {
            acc = acc.saturating_add(c);
            if c > 0 && acc >= target {
                hi = i as u8;
                break;
            }
        }
        if hi <= lo {
            (0, 255)
        } else {
            (lo, hi)
        }
    }

    /// Builds a 256-entry cumulative distribution equalization LUT for luma.
    pub fn build_equalize_lut(&self) -> [u8; 256] {
        let mut lut = [0u8; 256];
        if self.total_pixels == 0 {
            for (i, slot) in lut.iter_mut().enumerate() {
                *slot = i as u8;
            }
            return lut;
        }
        let total = self.total_pixels as f32;
        let mut cdf = 0u32;
        for (i, &c) in self.luma.iter().enumerate() {
            cdf = cdf.saturating_add(c);
            lut[i] = ((cdf as f32 / total) * 255.0).round().clamp(0.0, 255.0) as u8;
        }
        lut
    }
}

/// Applies auto-levels stretch to an RGBA8 buffer in-place using percentile tail clipping.
pub fn apply_auto_levels(rgba: &mut [u8], clip_frac: f32) {
    let hist = RgbHistogram::from_rgba8(rgba);
    let (lo, hi) = hist.luma_percentile_bounds(clip_frac);
    let span = (hi as f32 - lo as f32).max(1.0);
    for px in rgba.chunks_exact_mut(4) {
        for c in 0..3 {
            let v = ((px[c] as f32 - lo as f32) / span * 255.0)
                .round()
                .clamp(0.0, 255.0);
            px[c] = v as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_levels_expands_narrow_range() {
        let mut img = vec![
            100, 100, 100, 255, 120, 120, 120, 255, 140, 140, 140, 255, 160, 160, 160, 255,
        ];
        apply_auto_levels(&mut img, 0.0);
        assert_eq!(img[0], 0);
        assert_eq!(img[12], 255);
    }
}
