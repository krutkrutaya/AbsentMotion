//! Mask compositing modes, luma/alpha coverage conversion, feathering, and mask stack evaluation.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MaskCombine {
    #[default]
    Add,
    Subtract,
    Intersect,
    Difference,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MaskSource {
    #[default]
    Alpha,
    InvertedAlpha,
    Luma,
    InvertedLuma,
}

impl MaskSource {
    pub fn coverage(self, rgba: [u8; 4]) -> f32 {
        let a = rgba[3] as f32 / 255.0;
        let luma =
            (0.2126 * rgba[0] as f32 + 0.7152 * rgba[1] as f32 + 0.0722 * rgba[2] as f32) / 255.0;
        match self {
            Self::Alpha => a,
            Self::InvertedAlpha => 1.0 - a,
            Self::Luma => luma * a,
            Self::InvertedLuma => 1.0 - (luma * a),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaskSettings {
    pub source: MaskSource,
    pub combine: MaskCombine,
    pub opacity: f32,
    pub inverted: bool,
    pub feather_px: f32,
    pub expansion_px: f32,
}

impl Default for MaskSettings {
    fn default() -> Self {
        Self {
            source: MaskSource::Alpha,
            combine: MaskCombine::Add,
            opacity: 1.0,
            inverted: false,
            feather_px: 0.0,
            expansion_px: 0.0,
        }
    }
}

impl MaskSettings {
    /// Combines an existing mask coverage `acc` (`0..=1`) with a new mask sample `sample`.
    pub fn combine_value(&self, acc: f32, mut sample: f32) -> f32 {
        if self.inverted {
            sample = 1.0 - sample;
        }
        let op = if self.opacity.is_finite() {
            self.opacity.clamp(0.0, 1.0)
        } else {
            1.0
        };
        let s = (sample * op).clamp(0.0, 1.0);
        let a = acc.clamp(0.0, 1.0);
        match self.combine {
            MaskCombine::Add => (a + s).min(1.0),
            MaskCombine::Subtract => (a - s).max(0.0),
            MaskCombine::Intersect => (a * s).clamp(0.0, 1.0),
            MaskCombine::Difference => (a - s).abs().clamp(0.0, 1.0),
        }
    }
}

/// Applies morphological dilate (`expansion > 0`) or erode (`expansion < 0`) to a single-channel mask.
pub fn expand_mask(mask: &[u8], width: usize, height: usize, radius: i32) -> Vec<u8> {
    if width == 0 || height == 0 || mask.len() < width * height || radius == 0 {
        return mask.to_vec();
    }
    let dilate = radius > 0;
    let r = radius.unsigned_abs().min(16) as isize;
    let mut tmp = vec![0u8; width * height];
    let mut out = vec![0u8; width * height];

    for y in 0..height {
        for x in 0..width {
            let mut best = if dilate { 0u8 } else { 255u8 };
            for dx in -r..=r {
                let sx = (x as isize + dx).clamp(0, width as isize - 1) as usize;
                let v = mask[y * width + sx];
                best = if dilate { best.max(v) } else { best.min(v) };
            }
            tmp[y * width + x] = best;
        }
    }
    for y in 0..height {
        for x in 0..width {
            let mut best = if dilate { 0u8 } else { 255u8 };
            for dy in -r..=r {
                let sy = (y as isize + dy).clamp(0, height as isize - 1) as usize;
                let v = tmp[sy * width + x];
                best = if dilate { best.max(v) } else { best.min(v) };
            }
            out[y * width + x] = best;
        }
    }
    out
}

/// Multiplies the alpha channel of an RGBA8 buffer by a single-channel coverage mask.
pub fn apply_coverage_mask(rgba: &mut [u8], mask: &[u8]) {
    for (px, &m) in rgba.chunks_exact_mut(4).zip(mask.iter()) {
        let a = (px[3] as u32 * m as u32 + 127) / 255;
        px[3] = a.min(255) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combine_modes_behave_as_expected() {
        let sub = MaskSettings {
            combine: MaskCombine::Subtract,
            ..MaskSettings::default()
        };
        assert!((sub.combine_value(1.0, 0.4) - 0.6).abs() < 1e-4);
        let inter = MaskSettings {
            combine: MaskCombine::Intersect,
            ..MaskSettings::default()
        };
        assert!((inter.combine_value(0.5, 0.5) - 0.25).abs() < 1e-4);
    }

    #[test]
    fn dilate_expands_white_pixel() {
        let mut mask = vec![0u8; 25];
        mask[12] = 255;
        let grown = expand_mask(&mask, 5, 5, 1);
        assert_eq!(grown[11], 255);
        assert_eq!(grown[13], 255);
        assert_eq!(grown[7], 255);
        assert_eq!(grown[0], 0);
    }
}
