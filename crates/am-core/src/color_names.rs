//! CSS/SVG standard named colors lookup returning 0xAARRGGBB values.

pub const NAMED_COLORS: &[(&str, u32)] = &[
    ("transparent", 0x0000_0000),
    ("black", 0xFF00_0000),
    ("white", 0xFFFF_FFFF),
    ("red", 0xFFFF_0000),
    ("green", 0xFF00_8000),
    ("blue", 0xFF00_00FF),
    ("yellow", 0xFFFF_FF00),
    ("cyan", 0xFF00_FFFF),
    ("aqua", 0xFF00_FFFF),
    ("magenta", 0xFFFF_00FF),
    ("fuchsia", 0xFFFF_00FF),
    ("silver", 0xFFC0_C0C0),
    ("gray", 0xFF80_8080),
    ("grey", 0xFF80_8080),
    ("maroon", 0xFF80_0000),
    ("olive", 0xFF80_8000),
    ("purple", 0xFF80_0080),
    ("teal", 0xFF00_8080),
    ("navy", 0xFF00_0080),
    ("lime", 0xFF00_FF00),
    ("orange", 0xFFFF_A500),
    ("orangered", 0xFFFF_4500),
    ("coral", 0xFFFF_7F50),
    ("tomato", 0xFFFF_6347),
    ("gold", 0xFFFF_D700),
    ("khaki", 0xFFF0_E68C),
    ("salmon", 0xFFFA_8072),
    ("crimson", 0xFFDC_143C),
    ("darkred", 0xFF8B_0000),
    ("firebrick", 0xFFB2_2222),
    ("indianred", 0xFFCD_5C5C),
    ("pink", 0xFFFF_C0CB),
    ("hotpink", 0xFFFF_69B4),
    ("deeppink", 0xFFFF_1493),
    ("violet", 0xFFEE_82EE),
    ("plum", 0xFFDD_A0DD),
    ("orchid", 0xFFDA_70D6),
    ("indigo", 0xFF4B_0082),
    ("slateblue", 0xFF6A_5ACD),
    ("royalblue", 0xFF41_69E1),
    ("dodgerblue", 0xFF1E_90FF),
    ("deepskyblue", 0xFF00_BFFF),
    ("skyblue", 0xFF87_CEEB),
    ("lightblue", 0xFFAD_D8E6),
    ("steelblue", 0xFF46_82B4),
    ("cornflowerblue", 0xFF64_95ED),
    ("turquoise", 0xFF40_E0D0),
    ("aquamarine", 0xFF7F_FFD4),
    ("springgreen", 0xFF00_FF7F),
    ("seagreen", 0xFF2E_8B57),
    ("forestgreen", 0xFF22_8B22),
    ("darkgreen", 0xFF00_6400),
    ("chartreuse", 0xFF7F_FF00),
    ("greenyellow", 0xFFAD_FF2F),
    ("yellowgreen", 0xFF9A_CD32),
    ("brown", 0xFFA5_2A2A),
    ("chocolate", 0xFFD2_691E),
    ("sienna", 0xFFA0_522D),
    ("peru", 0xFFCD_853F),
    ("tan", 0xFFD2_B48C),
    ("wheat", 0xFFF5_DEB3),
    ("beige", 0xFFF5_F5DC),
    ("ivory", 0xFFFF_FFF0),
    ("linen", 0xFFFA_F0E6),
    ("snow", 0xFFFF_FAFA),
    ("whitesmoke", 0xFFF5_F5F5),
    ("gainsboro", 0xFFDC_DCDC),
    ("lightgray", 0xFFD3_D3D3),
    ("darkgray", 0xFFA9_A9A9),
    ("dimgray", 0xFF69_6969),
    ("slategray", 0xFF70_8090),
    ("darkslategray", 0xFF2F_4F4F),
    ("midnightblue", 0xFF19_1970),
    ("lavender", 0xFFE6_E6FA),
    ("mintcream", 0xFFF5_FFFA),
    ("aliceblue", 0xFFF0_F8FF),
    ("ghostwhite", 0xFFF8_F8FF),
    ("seashell", 0xFFFF_F5EE),
    ("mistyrose", 0xFFFF_E4E1),
    ("peachpuff", 0xFFFF_DAB9),
    ("moccasin", 0xFFFF_E4B5),
    ("amber", 0xFFFF_BF00),
    ("emerald", 0xFF50_C878),
    ("charcoal", 0xFF36_454F),
];

/// Resolves a CSS named color (case-insensitive) to ARGB `u32`.
pub fn parse_named_color(name: &str) -> Option<u32> {
    let key = name.trim().to_ascii_lowercase();
    NAMED_COLORS
        .iter()
        .find(|(n, _)| *n == key)
        .map(|(_, c)| *c)
}

/// Parses `#RRGGBB`, `#AARRGGBB`, `#RGB`, or a CSS named color into ARGB `u32`.
pub fn parse_flexible_color(input: &str) -> Option<u32> {
    let trimmed = input.trim();
    if let Some(hex) = trimmed.strip_prefix('#') {
        match hex.len() {
            3 if hex.bytes().all(|b| b.is_ascii_hexdigit()) => {
                let b = hex.as_bytes();
                let r =
                    u8::from_str_radix(&format!("{}{}", b[0] as char, b[0] as char), 16).ok()?;
                let g =
                    u8::from_str_radix(&format!("{}{}", b[1] as char, b[1] as char), 16).ok()?;
                let bl =
                    u8::from_str_radix(&format!("{}{}", b[2] as char, b[2] as char), 16).ok()?;
                Some(0xFF00_0000 | ((r as u32) << 16) | ((g as u32) << 8) | bl as u32)
            }
            6 if hex.bytes().all(|b| b.is_ascii_hexdigit()) => {
                let rgb = u32::from_str_radix(hex, 16).ok()?;
                Some(0xFF00_0000 | rgb)
            }
            8 if hex.bytes().all(|b| b.is_ascii_hexdigit()) => u32::from_str_radix(hex, 16).ok(),
            _ => None,
        }
    } else {
        parse_named_color(trimmed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_named_and_short_hex_colors() {
        assert_eq!(parse_named_color("Crimson"), Some(0xFFDC_143C));
        assert_eq!(parse_flexible_color("#f80"), Some(0xFFFF_8800));
        assert_eq!(parse_flexible_color("#112233"), Some(0xFF11_2233));
        assert_eq!(parse_flexible_color("#80112233"), Some(0x8011_2233));
        assert_eq!(parse_flexible_color("notacolor"), None);
    }
}
