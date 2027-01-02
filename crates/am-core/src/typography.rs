//! Typography utilities: font weight normalization, OpenType feature tags,
//! kerning adjustments, and shadow/stroke glyph bounds expansion.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum FontWeight {
    Thin = 100,
    ExtraLight = 200,
    Light = 300,
    #[default]
    Regular = 400,
    Medium = 500,
    SemiBold = 600,
    Bold = 700,
    ExtraBold = 800,
    Black = 900,
}

impl FontWeight {
    pub fn from_numeric(weight: u16) -> Self {
        match weight {
            0..=149 => Self::Thin,
            150..=249 => Self::ExtraLight,
            250..=349 => Self::Light,
            350..=449 => Self::Regular,
            450..=549 => Self::Medium,
            550..=649 => Self::SemiBold,
            650..=749 => Self::Bold,
            750..=849 => Self::ExtraBold,
            _ => Self::Black,
        }
    }

    pub fn from_style_name(name: &str) -> Self {
        let lower = name.trim().to_ascii_lowercase();
        if lower.contains("black") || lower.contains("heavy") {
            Self::Black
        } else if lower.contains("extrabold") || lower.contains("ultrabold") {
            Self::ExtraBold
        } else if lower.contains("semibold") || lower.contains("demibold") {
            Self::SemiBold
        } else if lower.contains("bold") {
            Self::Bold
        } else if lower.contains("medium") {
            Self::Medium
        } else if lower.contains("extralight") || lower.contains("ultralight") {
            Self::ExtraLight
        } else if lower.contains("light") {
            Self::Light
        } else if lower.contains("thin") || lower.contains("hairline") {
            Self::Thin
        } else {
            Self::Regular
        }
    }

    pub fn numeric(self) -> u16 {
        self as u16
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KerningPair {
    pub left: char,
    pub right: char,
    pub offset_em: f32,
}

/// Default subtle kerning table used by lightweight layout estimators.
pub const COMMON_KERN_PAIRS: &[KerningPair] = &[
    KerningPair {
        left: 'A',
        right: 'V',
        offset_em: -0.08,
    },
    KerningPair {
        left: 'A',
        right: 'W',
        offset_em: -0.06,
    },
    KerningPair {
        left: 'A',
        right: 'T',
        offset_em: -0.07,
    },
    KerningPair {
        left: 'T',
        right: 'o',
        offset_em: -0.06,
    },
    KerningPair {
        left: 'T',
        right: 'a',
        offset_em: -0.06,
    },
    KerningPair {
        left: 'V',
        right: 'a',
        offset_em: -0.06,
    },
    KerningPair {
        left: 'W',
        right: 'a',
        offset_em: -0.05,
    },
    KerningPair {
        left: 'L',
        right: 'T',
        offset_em: -0.07,
    },
    KerningPair {
        left: 'P',
        right: 'A',
        offset_em: -0.05,
    },
    KerningPair {
        left: 'F',
        right: 'A',
        offset_em: -0.05,
    },
];

pub fn lookup_kerning_em(left: char, right: char) -> f32 {
    for pair in COMMON_KERN_PAIRS {
        if pair.left == left && pair.right == right {
            return pair.offset_em;
        }
    }
    0.0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenTypeFeature {
    pub tag: [u8; 4],
    pub enabled: bool,
}

impl OpenTypeFeature {
    pub fn new(tag: &str, enabled: bool) -> Option<Self> {
        let bytes = tag.as_bytes();
        if bytes.len() != 4 || !bytes.iter().all(u8::is_ascii_alphanumeric) {
            return None;
        }
        Some(Self {
            tag: [bytes[0], bytes[1], bytes[2], bytes[3]],
            enabled,
        })
    }

    pub fn tag_str(&self) -> &str {
        std::str::from_utf8(&self.tag).unwrap_or("")
    }
}

/// Computes padded bounding box margins required for stroke + drop shadow around text.
pub fn glyph_effect_padding(
    stroke_width: f32,
    shadow_blur: f32,
    shadow_dx: f32,
    shadow_dy: f32,
) -> [f32; 4] {
    let sw = if stroke_width.is_finite() {
        stroke_width.max(0.0) * 0.5
    } else {
        0.0
    };
    let blur = if shadow_blur.is_finite() {
        shadow_blur.max(0.0) * 2.0
    } else {
        0.0
    };
    let dx = if shadow_dx.is_finite() {
        shadow_dx
    } else {
        0.0
    };
    let dy = if shadow_dy.is_finite() {
        shadow_dy
    } else {
        0.0
    };

    let left = sw.max(blur - dx).max(0.0);
    let top = sw.max(blur - dy).max(0.0);
    let right = sw.max(blur + dx).max(0.0);
    let bottom = sw.max(blur + dy).max(0.0);
    [left, top, right, bottom]
}

/// Converts CSS/point sizes to physical pixels at `dpi`.
pub fn pt_to_px(pt: f32, dpi: f32) -> f32 {
    if !pt.is_finite() || !dpi.is_finite() || dpi <= 0.0 {
        return 0.0;
    }
    pt * (dpi / 72.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weight_parsing_and_kerning() {
        assert_eq!(
            FontWeight::from_style_name("SemiBold Italic"),
            FontWeight::SemiBold
        );
        assert_eq!(FontWeight::from_numeric(700), FontWeight::Bold);
        assert!(lookup_kerning_em('A', 'V') < 0.0);
        assert_eq!(lookup_kerning_em('A', 'B'), 0.0);
    }

    #[test]
    fn glyph_padding_accounts_for_shadow_offset() {
        let pad = glyph_effect_padding(4.0, 5.0, 8.0, 6.0);
        assert!(pad[2] > pad[0]);
        assert!(pad[3] > pad[1]);
    }
}
