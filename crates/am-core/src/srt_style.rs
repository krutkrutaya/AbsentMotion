//! ASS/SSA styled subtitle header and dialogue event formatter (for burned-in captions).

use crate::color::argb_channels;

#[derive(Debug, Clone, PartialEq)]
pub struct AssStyle {
    pub name: String,
    pub font_name: String,
    pub font_size: f32,
    pub primary_argb: u32,
    pub outline_argb: u32,
    pub back_argb: u32,
    pub bold: bool,
    pub italic: bool,
    pub outline_px: f32,
    pub shadow_px: f32,
    /// ASS alignment numpad code (`2` = bottom-center, `5` = middle-center, `8` = top-center).
    pub alignment: u8,
    pub margin_v: u32,
}

impl Default for AssStyle {
    fn default() -> Self {
        Self {
            name: "Default".into(),
            font_name: "Inter".into(),
            font_size: 56.0,
            primary_argb: 0xFFFF_FFFF,
            outline_argb: 0xFF00_0000,
            back_argb: 0x8000_0000,
            bold: true,
            italic: false,
            outline_px: 3.0,
            shadow_px: 1.5,
            alignment: 2,
            margin_v: 64,
        }
    }
}

/// Formats ARGB `0xAARRGGBB` into ASS `&HAABBGGRR` (inverted alpha byte!).
pub fn argb_to_ass_color(argb: u32) -> String {
    let (a, r, g, b) = argb_channels(argb);
    let ass_a = 255 - a;
    format!("&H{ass_a:02X}{b:02X}{g:02X}{r:02X}")
}

/// Formats millisecond timestamp as ASS `H:MM:SS.CC` (centiseconds).
pub fn format_ass_time(ms: u64) -> String {
    let h = ms / 3_600_000;
    let m = (ms % 3_600_000) / 60_000;
    let s = (ms % 60_000) / 1_000;
    let cs = (ms % 1_000) / 10;
    format!("{h}:{m:02}:{s:02}.{cs:02}")
}

pub fn build_ass_script(
    play_res_x: u32,
    play_res_y: u32,
    style: &AssStyle,
    cues: &[(u64, u64, &str)],
) -> String {
    let mut out = format!(
        "[Script Info]\nScriptType: v4.00+\nPlayResX: {play_res_x}\nPlayResY: {play_res_y}\nScaledBorderAndShadow: yes\n\n\
         [V4+ Styles]\nFormat: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding\n\
         Style: {},{},{:.0},{},{},{},{},{},{},0,0,100,100,0,0,1,{:.1},{:.1},{},32,32,{},1\n\n\
         [Events]\nFormat: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\n",
        style.name,
        style.font_name,
        style.font_size.max(8.0),
        argb_to_ass_color(style.primary_argb),
        argb_to_ass_color(style.primary_argb),
        argb_to_ass_color(style.outline_argb),
        argb_to_ass_color(style.back_argb),
        if style.bold { -1 } else { 0 },
        if style.italic { -1 } else { 0 },
        style.outline_px.max(0.0),
        style.shadow_px.max(0.0),
        style.alignment.clamp(1, 9),
        style.margin_v,
    );
    for &(start_ms, end_ms, text) in cues {
        let escaped = text.replace('\n', "\\N");
        out.push_str(&format!(
            "Dialogue: 0,{},{},{},,0,0,0,,{escaped}\n",
            format_ass_time(start_ms),
            format_ass_time(end_ms.max(start_ms)),
            style.name
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_valid_ass_script() {
        let ass = build_ass_script(
            1080,
            1920,
            &AssStyle::default(),
            &[(0, 1500, "Line 1\nLine 2")],
        );
        assert!(ass.contains("[Script Info]"));
        assert!(ass.contains("0:00:00.00,0:00:01.50"));
        assert!(ass.contains("Line 1\\NLine 2"));
        assert_eq!(argb_to_ass_color(0xFFFF_0000), "&H000000FF");
    }
}
