pub fn parse_color(text: &str) -> Option<u32> {
    let hex = text.strip_prefix('#').unwrap_or(text);
    if hex.len() != 8 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(hex, 16).ok()
}

pub fn format_color(argb: u32) -> String {
    format!("#{argb:08x}")
}

pub fn argb_channels(argb: u32) -> (u8, u8, u8, u8) {
    let a = ((argb >> 24) & 0xff) as u8;
    let r = ((argb >> 16) & 0xff) as u8;
    let g = ((argb >> 8) & 0xff) as u8;
    let b = (argb & 0xff) as u8;
    (a, r, g, b)
}

pub fn from_argb_channels(a: u8, r: u8, g: u8, b: u8) -> u32 {
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
}

pub fn lerp_color(a: u32, b: u32, t: f32) -> u32 {
    let (aa, ar, ag, ab) = argb_channels(a);
    let (ba, br, bg, bb) = argb_channels(b);
    let mix = |x: u8, y: u8| -> u8 {
        let value = x as f32 + (y as f32 - x as f32) * t;
        value.round().clamp(0.0, 255.0) as u8
    };
    from_argb_channels(mix(aa, ba), mix(ar, br), mix(ag, bg), mix(ab, bb))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_parse_and_mix() {
        assert_eq!(parse_color("#ff112233"), Some(0xff112233));
        assert_eq!(parse_color("112233"), None);
        assert_eq!(format_color(0xff112233), "#ff112233");
        assert_eq!(argb_channels(0xff112233), (0xff, 0x11, 0x22, 0x33));
        assert_eq!(lerp_color(0xff000000, 0xffffffff, 0.5), 0xff808080);
    }
}
