//! Text layout metrics, line breaking, and horizontal alignment math.
//!
//! Ported conceptually from `shared/kotlin/app/absentmotion/fonts/DeskTextLayout.kt`.

/// Horizontal text alignment inside a layout box.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

/// Metrics for one laid-out line of text.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutLine {
    pub text: String,
    pub width: f32,
    pub x_offset: f32,
    pub baseline_y: f32,
}

/// Layout result for a paragraph of text.
#[derive(Debug, Clone, PartialEq)]
pub struct TextLayout {
    pub lines: Vec<LayoutLine>,
    pub total_width: f32,
    pub total_height: f32,
}

/// Compute a deterministic monospace-proportioned layout with word wrap and alignment.
pub fn layout_text(
    text: &str,
    font_size: f32,
    max_width: f32,
    line_height_factor: f32,
    tracking: f32,
    align: TextAlign,
) -> TextLayout {
    let size = font_size.clamp(4.0, 512.0);
    let char_adv = (size * 0.56 + tracking).max(1.0);
    let line_h = (size * line_height_factor.clamp(0.8, 3.0)).max(1.0);
    let box_w = if max_width.is_finite() && max_width > 0.0 {
        max_width
    } else {
        f32::INFINITY
    };

    let mut raw_lines: Vec<String> = Vec::new();
    for para in text.split('\n') {
        let mut cur = String::new();
        for word in para.split_whitespace() {
            let candidate_len = if cur.is_empty() {
                word.chars().count()
            } else {
                cur.chars().count() + 1 + word.chars().count()
            };
            if !cur.is_empty() && candidate_len as f32 * char_adv > box_w {
                raw_lines.push(std::mem::take(&mut cur));
            }
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(word);
        }
        raw_lines.push(cur);
    }

    let max_line_w = raw_lines
        .iter()
        .map(|l| l.chars().count() as f32 * char_adv)
        .fold(0.0f32, f32::max);
    let target_w = if box_w.is_finite() { box_w } else { max_line_w };

    let lines = raw_lines
        .into_iter()
        .enumerate()
        .map(|(idx, line)| {
            let w = line.chars().count() as f32 * char_adv;
            let x_offset = match align {
                TextAlign::Left => 0.0,
                TextAlign::Center => (target_w - w) * 0.5,
                TextAlign::Right => target_w - w,
            };
            LayoutLine {
                text: line,
                width: w,
                x_offset,
                baseline_y: (idx as f32 + 1.0) * line_h,
            }
        })
        .collect::<Vec<_>>();

    let total_height = lines.len() as f32 * line_h;
    TextLayout {
        lines,
        total_width: target_w,
        total_height,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_wraps_and_centers() {
        let lay = layout_text(
            "one two three four",
            20.0,
            100.0,
            1.2,
            0.0,
            TextAlign::Center,
        );
        assert!(lay.lines.len() >= 2);
        assert!(lay.total_height > 40.0);
        assert!(lay.lines[0].x_offset >= 0.0);
    }
}
