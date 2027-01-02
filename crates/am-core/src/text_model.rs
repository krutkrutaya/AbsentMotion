//! Rich text document model, styled spans, animation range selectors, word wrapping,
//! and SRT/WebVTT subtitle formatting/parsing helpers.

use crate::color::{format_color, parse_color};

pub const MAX_TEXT_CHARS: usize = 65_536;
pub const MAX_SPANS: usize = 4_096;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextAlign {
    Left,
    #[default]
    Center,
    Right,
    Justify,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SelectorBasis {
    #[default]
    Character,
    Word,
    Line,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SelectorShape {
    #[default]
    Square,
    RampUp,
    RampDown,
    Triangle,
    Smooth,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TextSpanStyle {
    pub font_family: String,
    pub font_size: f32,
    pub font_weight: u16,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    pub fill_argb: u32,
    pub stroke_argb: Option<u32>,
    pub stroke_width: f32,
    pub letter_spacing: f32,
    pub baseline_shift: f32,
}

impl Default for TextSpanStyle {
    fn default() -> Self {
        Self {
            font_family: "Inter".to_string(),
            font_size: 48.0,
            font_weight: 400,
            italic: false,
            underline: false,
            strikethrough: false,
            fill_argb: 0xFFFF_FFFF,
            stroke_argb: None,
            stroke_width: 0.0,
            letter_spacing: 0.0,
            baseline_shift: 0.0,
        }
    }
}

impl TextSpanStyle {
    pub fn fill_hex(&self) -> String {
        format_color(self.fill_argb)
    }

    pub fn with_fill_hex(mut self, hex: &str) -> Self {
        if let Some(c) = parse_color(hex) {
            self.fill_argb = c;
        }
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TextSpan {
    /// Character offsets (Unicode scalar values), half-open `[start, end)`.
    pub start: usize,
    pub end: usize,
    pub style: TextSpanStyle,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TextDocument {
    pub content: String,
    pub default_style: TextSpanStyle,
    pub spans: Vec<TextSpan>,
    pub align: TextAlign,
    pub line_height_mult: f32,
    pub wrap_width: Option<f32>,
}

impl Default for TextDocument {
    fn default() -> Self {
        Self {
            content: String::new(),
            default_style: TextSpanStyle::default(),
            spans: Vec::new(),
            align: TextAlign::Center,
            line_height_mult: 1.2,
            wrap_width: None,
        }
    }
}

impl TextDocument {
    pub fn new(content: impl Into<String>) -> Self {
        let mut s = content.into();
        if s.chars().count() > MAX_TEXT_CHARS {
            s = s.chars().take(MAX_TEXT_CHARS).collect();
        }
        Self {
            content: s,
            ..Self::default()
        }
    }

    pub fn char_len(&self) -> usize {
        self.content.chars().count()
    }

    pub fn apply_span(&mut self, start: usize, end: usize, style: TextSpanStyle) {
        let max_len = self.char_len();
        let s = start.min(max_len);
        let e = end.min(max_len);
        if s >= e || self.spans.len() >= MAX_SPANS {
            return;
        }
        // Remove completely covered spans and clamp overlapping edges.
        let mut next = Vec::with_capacity(self.spans.len() + 1);
        for span in self.spans.drain(..) {
            if span.end <= s || span.start >= e {
                next.push(span);
            } else {
                if span.start < s {
                    next.push(TextSpan {
                        start: span.start,
                        end: s,
                        style: span.style.clone(),
                    });
                }
                if span.end > e {
                    next.push(TextSpan {
                        start: e,
                        end: span.end,
                        style: span.style,
                    });
                }
            }
        }
        next.push(TextSpan {
            start: s,
            end: e,
            style,
        });
        next.sort_by_key(|sp| (sp.start, sp.end));
        if next.len() > MAX_SPANS {
            next.truncate(MAX_SPANS);
        }
        self.spans = next;
    }

    pub fn style_at(&self, char_idx: usize) -> &TextSpanStyle {
        for span in self.spans.iter().rev() {
            if char_idx >= span.start && char_idx < span.end {
                return &span.style;
            }
        }
        &self.default_style
    }

    /// Splits text into wrapped lines using an approximate per-character advance estimator.
    /// `avg_char_width_ratio` is typically `0.55` for proportional sans-serif fonts.
    pub fn wrap_lines(&self, avg_char_width_ratio: f32) -> Vec<WrappedLine> {
        let ratio = if avg_char_width_ratio.is_finite() && avg_char_width_ratio > 0.05 {
            avg_char_width_ratio.clamp(0.1, 2.0)
        } else {
            0.55
        };
        let max_w = self.wrap_width.filter(|w| w.is_finite() && *w > 1.0);
        let mut lines = Vec::new();
        let mut char_offset = 0usize;

        for raw_line in self.content.split('\n') {
            let raw_chars: Vec<char> = raw_line.chars().collect();
            if raw_chars.is_empty() {
                lines.push(WrappedLine {
                    text: String::new(),
                    start_char: char_offset,
                    end_char: char_offset,
                    estimated_width: 0.0,
                });
                char_offset += 1;
                continue;
            }

            let Some(limit_w) = max_w else {
                let width = estimate_slice_width(self, char_offset, raw_chars.len(), ratio);
                lines.push(WrappedLine {
                    text: raw_line.to_string(),
                    start_char: char_offset,
                    end_char: char_offset + raw_chars.len(),
                    estimated_width: width,
                });
                char_offset += raw_chars.len() + 1;
                continue;
            };

            let mut line_start = 0usize;
            while line_start < raw_chars.len() {
                let mut cur_w = 0.0f32;
                let mut last_space = None;
                let mut idx = line_start;
                while idx < raw_chars.len() {
                    let style = self.style_at(char_offset + idx);
                    let cw = style.font_size * ratio + style.letter_spacing;
                    let adv = if cw.is_finite() && cw > 0.0 { cw } else { 0.0 };
                    if idx > line_start && cur_w + adv > limit_w {
                        break;
                    }
                    if raw_chars[idx].is_whitespace() {
                        last_space = Some(idx);
                    }
                    cur_w += adv;
                    idx += 1;
                }
                let break_at = if idx < raw_chars.len() {
                    last_space.filter(|&sp| sp > line_start).unwrap_or(idx)
                } else {
                    idx
                };
                let slice: String = raw_chars[line_start..break_at].iter().collect();
                let trimmed = slice.trim_end().to_string();
                let width = estimate_slice_width(
                    self,
                    char_offset + line_start,
                    trimmed.chars().count(),
                    ratio,
                );
                lines.push(WrappedLine {
                    text: trimmed,
                    start_char: char_offset + line_start,
                    end_char: char_offset + break_at,
                    estimated_width: width,
                });
                line_start = break_at;
                while line_start < raw_chars.len() && raw_chars[line_start].is_whitespace() {
                    line_start += 1;
                }
            }
            char_offset += raw_chars.len() + 1;
        }
        lines
    }

    pub fn line_count(&self) -> usize {
        self.wrap_lines(0.55).len()
    }

    pub fn word_count(&self) -> usize {
        self.content.split_whitespace().count()
    }
}

fn estimate_slice_width(doc: &TextDocument, start_char: usize, len: usize, ratio: f32) -> f32 {
    let mut w = 0.0f32;
    for i in 0..len {
        let s = doc.style_at(start_char + i);
        let cw = s.font_size * ratio + s.letter_spacing;
        if cw.is_finite() && cw > 0.0 {
            w += cw;
        }
    }
    w
}

#[derive(Debug, Clone, PartialEq)]
pub struct WrappedLine {
    pub text: String,
    pub start_char: usize,
    pub end_char: usize,
    pub estimated_width: f32,
}

/// After-Effects-style text range selector evaluating a weight `[0.0, 1.0]` per unit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextRangeSelector {
    pub start: f32,
    pub end: f32,
    pub offset: f32,
    pub basis: SelectorBasis,
    pub shape: SelectorShape,
    pub randomize: bool,
    pub seed: u32,
}

impl Default for TextRangeSelector {
    fn default() -> Self {
        Self {
            start: 0.0,
            end: 1.0,
            offset: 0.0,
            basis: SelectorBasis::Character,
            shape: SelectorShape::Square,
            randomize: false,
            seed: 42,
        }
    }
}

impl TextRangeSelector {
    /// Returns per-unit animation weight in `[0.0, 1.0]` for `unit_count` units.
    pub fn evaluate_weights(&self, unit_count: usize) -> Vec<f32> {
        if unit_count == 0 {
            return Vec::new();
        }
        let s = (self.start + self.offset).clamp(-1.0, 2.0);
        let e = (self.end + self.offset).clamp(-1.0, 2.0);
        let (lo, hi) = if s <= e { (s, e) } else { (e, s) };
        let span = (hi - lo).max(1e-5);
        let denom = unit_count.max(1) as f32;

        let mut weights = Vec::with_capacity(unit_count);
        for i in 0..unit_count {
            let idx = if self.randomize {
                hash_index(i as u32, unit_count as u32, self.seed) as f32
            } else {
                i as f32
            };
            let pos = (idx + 0.5) / denom;
            if pos < lo || pos > hi {
                weights.push(0.0);
                continue;
            }
            let u = ((pos - lo) / span).clamp(0.0, 1.0);
            let w = match self.shape {
                SelectorShape::Square => 1.0,
                SelectorShape::RampUp => u,
                SelectorShape::RampDown => 1.0 - u,
                SelectorShape::Triangle => 1.0 - (u * 2.0 - 1.0).abs(),
                SelectorShape::Smooth => 0.5 - 0.5 * (u * std::f32::consts::PI).cos(),
            };
            weights.push(w.clamp(0.0, 1.0));
        }
        weights
    }
}

fn hash_index(i: u32, count: u32, seed: u32) -> u32 {
    if count <= 1 {
        return 0;
    }
    let mut x = i.wrapping_mul(0x9E37_79B1).wrapping_add(seed);
    x ^= x >> 16;
    x = x.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 13;
    x % count
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubtitleCue {
    pub index: usize,
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

impl SubtitleCue {
    pub fn format_srt_time(ms: u64) -> String {
        let h = ms / 3_600_000;
        let m = (ms % 3_600_000) / 60_000;
        let s = (ms % 60_000) / 1_000;
        let milli = ms % 1_000;
        format!("{h:02}:{m:02}:{s:02},{milli:03}")
    }

    pub fn format_vtt_time(ms: u64) -> String {
        let h = ms / 3_600_000;
        let m = (ms % 3_600_000) / 60_000;
        let s = (ms % 60_000) / 1_000;
        let milli = ms % 1_000;
        format!("{h:02}:{m:02}:{s:02}.{milli:03}")
    }

    pub fn parse_timestamp_ms(s: &str) -> Option<u64> {
        let trimmed = s.trim().replace(',', ".");
        let parts: Vec<&str> = trimmed.split(':').collect();
        let (h, m, sec_part) = match parts.as_slice() {
            [h, m, sec] => (h.parse::<u64>().ok()?, m.parse::<u64>().ok()?, *sec),
            [m, sec] => (0u64, m.parse::<u64>().ok()?, *sec),
            _ => return None,
        };
        let (sec, ms) = match sec_part.split_once('.') {
            Some((s, frac)) => {
                let s_val = s.parse::<u64>().ok()?;
                let mut padded = frac.chars().take(3).collect::<String>();
                while padded.len() < 3 {
                    padded.push('0');
                }
                let ms_val = padded.parse::<u64>().ok()?;
                (s_val, ms_val)
            }
            None => (sec_part.parse::<u64>().ok()?, 0),
        };
        h.checked_mul(3_600_000)?
            .checked_add(m.checked_mul(60_000)?)?
            .checked_add(sec.checked_mul(1_000)?)?
            .checked_add(ms)
    }
}

pub fn export_srt(cues: &[SubtitleCue]) -> String {
    let mut out = String::new();
    for (idx, cue) in cues.iter().enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        out.push_str(&format!(
            "{}\n{} --> {}\n{}\n",
            idx + 1,
            SubtitleCue::format_srt_time(cue.start_ms),
            SubtitleCue::format_srt_time(cue.end_ms),
            cue.text.trim()
        ));
    }
    out
}

pub fn parse_srt(input: &str) -> Vec<SubtitleCue> {
    let normalized = input.replace("\r\n", "\n");
    let mut cues = Vec::new();
    for block in normalized.split("\n\n") {
        let lines: Vec<&str> = block
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect();
        if lines.len() < 2 {
            continue;
        }
        let timing_idx = if lines[0].contains("-->") { 0 } else { 1 };
        if timing_idx >= lines.len() {
            continue;
        }
        let Some((a, b)) = lines[timing_idx].split_once("-->") else {
            continue;
        };
        let (Some(start_ms), Some(end_ms)) = (
            SubtitleCue::parse_timestamp_ms(a),
            SubtitleCue::parse_timestamp_ms(b),
        ) else {
            continue;
        };
        if end_ms < start_ms {
            continue;
        }
        let text = if timing_idx + 1 < lines.len() {
            lines[timing_idx + 1..].join("\n")
        } else {
            String::new()
        };
        cues.push(SubtitleCue {
            index: cues.len() + 1,
            start_ms,
            end_ms,
            text,
        });
    }
    cues
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn span_override_splits_existing_span() {
        let mut doc = TextDocument::new("Hello World");
        let red = TextSpanStyle::default().with_fill_hex("#ffff0000");
        let blue = TextSpanStyle::default().with_fill_hex("#ff0000ff");
        doc.apply_span(0, 11, red);
        doc.apply_span(3, 7, blue);
        assert_eq!(doc.style_at(1).fill_argb, 0xFFFF_0000);
        assert_eq!(doc.style_at(5).fill_argb, 0xFF00_00FF);
        assert_eq!(doc.style_at(9).fill_argb, 0xFFFF_0000);
    }

    #[test]
    fn wrap_lines_respects_width() {
        let mut doc = TextDocument::new("alpha beta gamma delta");
        doc.default_style.font_size = 20.0;
        doc.wrap_width = Some(100.0);
        let lines = doc.wrap_lines(0.5);
        assert!(lines.len() >= 2);
    }

    #[test]
    fn range_selector_shapes() {
        let tri = TextRangeSelector {
            start: 0.0,
            end: 1.0,
            shape: SelectorShape::Triangle,
            ..TextRangeSelector::default()
        };
        let w = tri.evaluate_weights(5);
        assert_eq!(w.len(), 5);
        assert!(w[2] > w[0]);
        assert!(w[2] > w[4]);
    }

    #[test]
    fn srt_roundtrip() {
        let cues = vec![
            SubtitleCue {
                index: 1,
                start_ms: 0,
                end_ms: 1500,
                text: "Hello".into(),
            },
            SubtitleCue {
                index: 2,
                start_ms: 2000,
                end_ms: 4250,
                text: "World\nLine 2".into(),
            },
        ];
        let srt = export_srt(&cues);
        let parsed = parse_srt(&srt);
        assert_eq!(parsed, cues);
    }
}
