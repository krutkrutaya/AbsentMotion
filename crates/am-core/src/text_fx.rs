//! Kinetic text effects: typewriter slicing, scramble/decode animation, and counter formatting.

/// Slices `text` to `visible_chars` Unicode characters for typewriter reveal animations.
pub fn typewriter_slice(text: &str, progress: f32, show_cursor: bool, cursor_char: char) -> String {
    let p = if progress.is_finite() {
        progress.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let chars: Vec<char> = text.chars().collect();
    let count = ((chars.len() as f32) * p).round() as usize;
    let mut out: String = chars.into_iter().take(count).collect();
    if show_cursor && p < 1.0 {
        out.push(cursor_char);
    }
    out
}

/// Deterministic character scramble/decode effect progressing left-to-right.
pub fn scramble_text(text: &str, progress: f32, seed: u32) -> String {
    const GLYPHS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789#$%&*";
    let p = if progress.is_finite() {
        progress.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let chars: Vec<char> = text.chars().collect();
    let locked = ((chars.len() as f32) * p).floor() as usize;
    let mut out = String::with_capacity(text.len());
    for (i, ch) in chars.into_iter().enumerate() {
        if i < locked || ch.is_whitespace() || p >= 1.0 {
            out.push(ch);
        } else {
            let mut h = (i as u32).wrapping_mul(0x9E37_79B1).wrapping_add(seed);
            h ^= h >> 15;
            out.push(GLYPHS[(h as usize) % GLYPHS.len()] as char);
        }
    }
    out
}

/// Formats an animated numeric counter with thousands separators and fixed decimals.
pub fn format_counter(value: f64, decimals: usize, prefix: &str, suffix: &str) -> String {
    let v = if value.is_finite() { value } else { 0.0 };
    let sign = if v < 0.0 { "-" } else { "" };
    let abs_v = v.abs();
    let dec = decimals.min(6);
    let formatted = format!("{abs_v:.dec$}");
    let (int_part, frac_part) = match formatted.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (formatted.as_str(), None),
    };
    let mut grouped = String::with_capacity(int_part.len() + int_part.len() / 3);
    for (idx, ch) in int_part.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    let int_out: String = grouped.chars().rev().collect();
    match frac_part {
        Some(f) => format!("{prefix}{sign}{int_out}.{f}{suffix}"),
        None => format!("{prefix}{sign}{int_out}{suffix}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typewriter_scramble_and_counter() {
        assert_eq!(typewriter_slice("Hello", 0.4, false, '|'), "He");
        assert_eq!(typewriter_slice("Hello", 0.4, true, '|'), "He|");
        assert_eq!(scramble_text("Motion", 1.0, 7), "Motion");
        assert_eq!(format_counter(1234567.5, 1, "$", ""), "$1,234,567.5");
    }
}
