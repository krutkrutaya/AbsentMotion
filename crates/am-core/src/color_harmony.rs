//! Palette generation and color harmony helpers (analogous, triadic, complementary, WCAG contrast).

use crate::color::{argb_channels, from_argb_channels};
use crate::color_grade::{hsv_to_rgb, rgb_to_hsv};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HarmonyScheme {
    Complementary,
    Analogous,
    Triadic,
    SplitComplementary,
    Tetradic,
    Monochromatic,
}

/// Generates a harmonious palette of ARGB colors derived from `base_argb`.
pub fn generate_harmony(base_argb: u32, scheme: HarmonyScheme) -> Vec<u32> {
    let (a, r, g, b) = argb_channels(base_argb);
    let (h, s, v) = rgb_to_hsv(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);

    let offsets: &[(f32, f32, f32)] = match scheme {
        HarmonyScheme::Complementary => &[(0.0, 1.0, 1.0), (180.0, 1.0, 1.0)],
        HarmonyScheme::Analogous => &[(-30.0, 1.0, 1.0), (0.0, 1.0, 1.0), (30.0, 1.0, 1.0)],
        HarmonyScheme::Triadic => &[(0.0, 1.0, 1.0), (120.0, 1.0, 1.0), (240.0, 1.0, 1.0)],
        HarmonyScheme::SplitComplementary => {
            &[(0.0, 1.0, 1.0), (150.0, 1.0, 1.0), (210.0, 1.0, 1.0)]
        }
        HarmonyScheme::Tetradic => &[
            (0.0, 1.0, 1.0),
            (90.0, 1.0, 1.0),
            (180.0, 1.0, 1.0),
            (270.0, 1.0, 1.0),
        ],
        HarmonyScheme::Monochromatic => &[
            (0.0, 0.35, 1.0),
            (0.0, 0.65, 0.9),
            (0.0, 1.0, 1.0),
            (0.0, 1.0, 0.65),
            (0.0, 0.8, 0.35),
        ],
    };

    offsets
        .iter()
        .map(|&(dh, sm, vm)| {
            let nh = (h + dh).rem_euclid(360.0);
            let ns = (s * sm).clamp(0.0, 1.0);
            let nv = (v * vm).clamp(0.0, 1.0);
            let (nr, ng, nb) = hsv_to_rgb(nh, ns, nv);
            from_argb_channels(
                a,
                (nr * 255.0).round().clamp(0.0, 255.0) as u8,
                (ng * 255.0).round().clamp(0.0, 255.0) as u8,
                (nb * 255.0).round().clamp(0.0, 255.0) as u8,
            )
        })
        .collect()
}

/// Computes WCAG 2.1 relative luminance for an ARGB color.
pub fn relative_luminance(argb: u32) -> f32 {
    let (_, r, g, b) = argb_channels(argb);
    let to_lin = |c: u8| -> f32 {
        let s = c as f32 / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * to_lin(r) + 0.7152 * to_lin(g) + 0.0722 * to_lin(b)
}

/// Computes WCAG 2.1 contrast ratio (`1.0..=21.0`).
pub fn contrast_ratio(c1: u32, c2: u32) -> f32 {
    let l1 = relative_luminance(c1);
    let l2 = relative_luminance(c2);
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

/// Picks black or white text color for optimal contrast against `bg_argb`.
pub fn readable_foreground(bg_argb: u32) -> u32 {
    if contrast_ratio(bg_argb, 0xFFFF_FFFF) >= contrast_ratio(bg_argb, 0xFF00_0000) {
        0xFFFF_FFFF
    } else {
        0xFF00_0000
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn harmony_counts_and_wcag_contrast() {
        assert_eq!(
            generate_harmony(0xFFFF_0000, HarmonyScheme::Triadic).len(),
            3
        );
        assert_eq!(
            generate_harmony(0xFF00_88FF, HarmonyScheme::Tetradic).len(),
            4
        );
        assert!((contrast_ratio(0xFFFF_FFFF, 0xFF00_0000) - 21.0).abs() < 0.05);
        assert_eq!(readable_foreground(0xFF10_1010), 0xFFFF_FFFF);
        assert_eq!(readable_foreground(0xFFF5_F5F5), 0xFF00_0000);
    }
}
