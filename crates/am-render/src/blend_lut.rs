//! Fast byte-level blend mode helpers for software row compositing.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FastBlendMode {
    Normal,
    Multiply,
    Screen,
    Overlay,
    Darken,
    Lighten,
    Difference,
    Exclusion,
    Add,
    Subtract,
}

#[inline]
pub fn blend_u8(mode: FastBlendMode, dst: u8, src: u8) -> u8 {
    let d = dst as u32;
    let s = src as u32;
    let out = match mode {
        FastBlendMode::Normal => s,
        FastBlendMode::Multiply => (d * s + 127) / 255,
        FastBlendMode::Screen => d + s - (d * s + 127) / 255,
        FastBlendMode::Overlay => {
            if d < 128 {
                (2 * d * s + 127) / 255
            } else {
                255 - (2 * (255 - d) * (255 - s) + 127) / 255
            }
        }
        FastBlendMode::Darken => d.min(s),
        FastBlendMode::Lighten => d.max(s),
        FastBlendMode::Difference => d.abs_diff(s),
        FastBlendMode::Exclusion => d + s - (2 * d * s + 127) / 255,
        FastBlendMode::Add => (d + s).min(255),
        FastBlendMode::Subtract => d.saturating_sub(s),
    };
    out.min(255) as u8
}

/// Blends `src` RGBA8 row onto `dst` RGBA8 row using `opacity` (`0..=255`).
pub fn blend_row_rgba8(dst: &mut [u8], src: &[u8], mode: FastBlendMode, opacity: u8) {
    let op = opacity as u32;
    if op == 0 {
        return;
    }
    for (dpx, spx) in dst.chunks_exact_mut(4).zip(src.chunks_exact(4)) {
        let sa = (spx[3] as u32 * op + 127) / 255;
        if sa == 0 {
            continue;
        }
        let inv = 255 - sa;
        for c in 0..3 {
            let b = blend_u8(mode, dpx[c], spx[c]) as u32;
            dpx[c] = ((b * sa + dpx[c] as u32 * inv + 127) / 255).min(255) as u8;
        }
        dpx[3] = (sa + (dpx[3] as u32 * inv + 127) / 255).min(255) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fast_blend_identities() {
        assert_eq!(blend_u8(FastBlendMode::Multiply, 200, 255), 200);
        assert_eq!(blend_u8(FastBlendMode::Screen, 120, 0), 120);
        assert_eq!(blend_u8(FastBlendMode::Difference, 99, 99), 0);
        assert_eq!(blend_u8(FastBlendMode::Add, 200, 100), 255);
    }

    #[test]
    fn row_blend_respects_opacity() {
        let mut dst = vec![100, 100, 100, 255];
        let src = vec![255, 0, 0, 255];
        blend_row_rgba8(&mut dst, &src, FastBlendMode::Normal, 0);
        assert_eq!(dst, vec![100, 100, 100, 255]);
        blend_row_rgba8(&mut dst, &src, FastBlendMode::Normal, 255);
        assert_eq!(dst, vec![255, 0, 0, 255]);
    }
}
