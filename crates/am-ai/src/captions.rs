//! SRT/WebVTT caption model, parser, formatter, and line-wrapping helpers.
//!
//! Ported conceptually from `shared/kotlin/app/absentmotion/ai/Captions.kt`.

use serde::{Deserialize, Serialize};

/// Single timed caption cue.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptionCue {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

impl CaptionCue {
    /// Duration in milliseconds.
    pub fn duration_ms(&self) -> u64 {
        self.end_ms.saturating_sub(self.start_ms)
    }

    /// Wrap cue text into lines of at most `max_chars` characters on whitespace.
    pub fn wrapped(&self, max_chars: usize) -> String {
        let limit = max_chars.max(8);
        let mut lines = Vec::new();
        let mut cur = String::new();
        for word in self.text.split_whitespace() {
            if !cur.is_empty() && cur.chars().count() + 1 + word.chars().count() > limit {
                lines.push(std::mem::take(&mut cur));
            }
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(word);
        }
        if !cur.is_empty() {
            lines.push(cur);
        }
        lines.join("\n")
    }
}

/// Format milliseconds as `HH:MM:SS,mmm` (SRT) or `HH:MM:SS.mmm` (VTT).
pub fn format_timestamp(ms: u64, sep: char) -> String {
    let hours = ms / 3_600_000;
    let mins = (ms % 3_600_000) / 60_000;
    let secs = (ms % 60_000) / 1000;
    let millis = ms % 1000;
    format!("{hours:02}:{mins:02}:{secs:02}{sep}{millis:03}")
}

/// Serialize cues into SubRip (`.srt`) format.
pub fn to_srt(cues: &[CaptionCue]) -> String {
    let mut out = String::new();
    for (idx, cue) in cues.iter().enumerate() {
        out.push_str(&format!(
            "{}\n{} --> {}\n{}\n\n",
            idx + 1,
            format_timestamp(cue.start_ms, ','),
            format_timestamp(cue.end_ms.max(cue.start_ms), ','),
            cue.text.trim()
        ));
    }
    out
}

/// Serialize cues into WebVTT (`.vtt`) format.
pub fn to_vtt(cues: &[CaptionCue]) -> String {
    let mut out = String::from("WEBVTT\n\n");
    for cue in cues {
        out.push_str(&format!(
            "{} --> {}\n{}\n\n",
            format_timestamp(cue.start_ms, '.'),
            format_timestamp(cue.end_ms.max(cue.start_ms), '.'),
            cue.text.trim()
        ));
    }
    out
}

/// Parse an SRT timestamp (`HH:MM:SS,mmm` or `HH:MM:SS.mmm`) into milliseconds.
pub fn parse_timestamp(input: &str) -> Option<u64> {
    let norm = input.trim().replace(',', ".");
    let (hms, ms_str) = norm.split_once('.')?;
    let mut parts = hms.split(':');
    let h: u64 = parts.next()?.parse().ok()?;
    let m: u64 = parts.next()?.parse().ok()?;
    let s: u64 = parts.next()?.parse().ok()?;
    if parts.next().is_some() || m >= 60 || s >= 60 {
        return None;
    }
    let ms: u64 = ms_str.parse().ok()?;
    Some(h * 3_600_000 + m * 60_000 + s * 1000 + ms.min(999))
}

/// Parse a simple SRT document into [`CaptionCue`] entries.
pub fn parse_srt(srt: &str) -> Vec<CaptionCue> {
    let mut cues = Vec::new();
    for block in srt.replace("\r\n", "\n").split("\n\n") {
        let lines: Vec<&str> = block
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect();
        let Some(arrow_idx) = lines.iter().position(|l| l.contains("-->")) else {
            continue;
        };
        let Some((a, b)) = lines[arrow_idx].split_once("-->") else {
            continue;
        };
        let (Some(start_ms), Some(end_ms)) = (parse_timestamp(a), parse_timestamp(b)) else {
            continue;
        };
        let text = lines[arrow_idx + 1..].join("\n");
        if !text.is_empty() {
            cues.push(CaptionCue {
                start_ms,
                end_ms: end_ms.max(start_ms),
                text,
            });
        }
    }
    cues
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn srt_and_vtt_roundtrip() {
        let cues = vec![CaptionCue {
            start_ms: 1500,
            end_ms: 3250,
            text: "Hello AbsentMotion world".into(),
        }];
        let srt = to_srt(&cues);
        assert!(srt.contains("00:00:01,500 --> 00:00:03,250"));
        assert_eq!(parse_srt(&srt), cues);
        assert!(to_vtt(&cues).starts_with("WEBVTT\n\n"));
        assert_eq!(cues[0].wrapped(12), "Hello\nAbsentMotion\nworld");
    }
}
