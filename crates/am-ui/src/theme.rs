//! Theme palette, color parsing, and WCAG contrast helpers.
//!
//! Ported from `shared/kotlin/app/absentmotion/ui/theme/{Am,Themes}.kt`.

/// Packed ARGB color (`0xAARRGGBB`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Argb(pub u32);

impl Argb {
    /// Parse `#RRGGBB` or `#AARRGGBB` hex strings.
    pub fn parse_hex(input: &str) -> Option<Self> {
        let hex = input.trim().strip_prefix('#')?;
        if (hex.len() != 6 && hex.len() != 8) || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let val = u32::from_str_radix(hex, 16).ok()?;
        Some(Self(if hex.len() == 6 {
            0xFF00_0000 | val
        } else {
            val
        }))
    }

    /// Relative luminance (`0.0..=1.0`) per WCAG 2.1.
    pub fn luminance(self) -> f32 {
        let r = channel_linear(((self.0 >> 16) & 0xff) as f32 / 255.0);
        let g = channel_linear(((self.0 >> 8) & 0xff) as f32 / 255.0);
        let b = channel_linear((self.0 & 0xff) as f32 / 255.0);
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    /// WCAG contrast ratio between two colors (`1.0..=21.0`).
    pub fn contrast_ratio(self, other: Self) -> f32 {
        let a = self.luminance();
        let b = other.luminance();
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// Pick readable foreground (`#17181B` or `#FFFFFF`) over `self`.
    pub fn readable_on(self) -> Self {
        let dark = Self(0xFF17_181B);
        let white = Self(0xFFFF_FFFF);
        if self.contrast_ratio(dark) >= self.contrast_ratio(white) {
            dark
        } else {
            white
        }
    }
}

fn channel_linear(c: f32) -> f32 {
    if c <= 0.03928 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Accent preset colors matching `Accents.Presets` in `Themes.kt`.
pub const ACCENT_PRESETS: [Argb; 4] = [
    Argb(0xFF3B_82F6),
    Argb(0xFF22_A861),
    Argb(0xFF9B_6BFF),
    Argb(0xFFE8_508F),
];

/// Named color tokens mirroring `Palette` in `Am.kt`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemePalette {
    pub name: &'static str,
    pub top_bar: Argb,
    pub preview_bg: Argb,
    pub timeline_bg: Argb,
    pub panel: Argb,
    pub panel_inset: Argb,
    pub chosen: Argb,
    pub well: Argb,
    pub deepest: Argb,
    pub line: Argb,
    pub on_dark: Argb,
    pub on_dark_dim: Argb,
    pub accent: Argb,
    pub on_accent: Argb,
    pub cool: Argb,
    pub gold: Argb,
    pub warning: Argb,
    pub layer_bar: Argb,
    pub text_bar: Argb,
    pub audio_bar: Argb,
    pub home_bg: Argb,
    pub home_card: Argb,
    pub home_ink: Argb,
}

impl ThemePalette {
    /// Default AbsentMotion palette.
    pub const ABSENT_MOTION: Self = Self {
        name: "AbsentMotion",
        top_bar: Argb(0xFF22_242A),
        preview_bg: Argb(0xFF14_161A),
        timeline_bg: Argb(0xFF1C_1E24),
        panel: Argb(0xFF25_272D),
        panel_inset: Argb(0xFF2A_2D34),
        chosen: Argb(0xFF4A_505C),
        well: Argb(0xFF1A_1C21),
        deepest: Argb(0xFF0E_0F12),
        line: Argb(0xFF2A_2D34),
        on_dark: Argb(0xFFF2_F3F5),
        on_dark_dim: Argb(0xFFA6_ACB8),
        accent: Argb(0xFFFF_8F66),
        on_accent: Argb(0xFF17_181B),
        cool: Argb(0xFF6D_B8FF),
        gold: Argb(0xFFFF_D65C),
        warning: Argb(0xFFFF_8A94),
        layer_bar: Argb(0xFF5B_B4A0),
        text_bar: Argb(0xFFE8_B64C),
        audio_bar: Argb(0xFF6A_58C8),
        home_bg: Argb(0xFFF3_F1EE),
        home_card: Argb(0xFFFF_FFFF),
        home_ink: Argb(0xFF16_1412),
    };

    /// Dark home variant mirroring `Palette.Dark` in `Am.kt`.
    pub const DARK: Self = Self {
        name: "Dark",
        home_bg: Argb(0xFF11_1318),
        home_card: Argb(0xFF1C_1F27),
        home_ink: Argb(0xFFF2_F3F5),
        ..Self::ABSENT_MOTION
    };

    /// Return a copy of this palette with a custom accent color.
    pub fn with_accent(mut self, accent: Argb) -> Self {
        self.accent = accent;
        self.on_accent = accent.readable_on();
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_parse_and_contrast() {
        assert_eq!(Argb::parse_hex("#ff8f66"), Some(Argb(0xFFFF_8F66)));
        assert_eq!(Argb::parse_hex("#80112233"), Some(Argb(0x8011_2233)));
        assert_eq!(Argb::parse_hex("bad"), None);

        let ratio = Argb(0xFFFF_FFFF).contrast_ratio(Argb(0xFF00_0000));
        assert!(ratio > 20.0);
        assert_eq!(
            ThemePalette::DARK.with_accent(ACCENT_PRESETS[0]).accent,
            ACCENT_PRESETS[0]
        );
    }
}
