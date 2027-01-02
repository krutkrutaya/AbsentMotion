//! Word-timestamp alignment and subtitle cue grouping for AI transcription pipelines.

use crate::captions::CaptionCue;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimedWord {
    pub text: String,
    pub start_ms: u64,
    pub end_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AlignConfig {
    pub max_chars_per_cue: usize,
    pub max_duration_ms: u64,
    pub gap_split_ms: u64,
}

impl Default for AlignConfig {
    fn default() -> Self {
        Self {
            max_chars_per_cue: 42,
            max_duration_ms: 4_500,
            gap_split_ms: 600,
        }
    }
}

/// Groups word-level timestamps into readable caption cues obeying duration, length, and pause rules.
pub fn group_words_into_cues(words: &[TimedWord], cfg: AlignConfig) -> Vec<CaptionCue> {
    if words.is_empty() {
        return Vec::new();
    }
    let max_chars = cfg.max_chars_per_cue.max(8);
    let max_dur = cfg.max_duration_ms.max(500);
    let mut cues = Vec::new();
    let mut cur_words: Vec<&str> = Vec::new();
    let mut cur_chars = 0usize;
    let mut cur_start = 0u64;
    let mut cur_end = 0u64;

    for w in words {
        let text = w.text.trim();
        if text.is_empty() {
            continue;
        }
        let add_len = if cur_words.is_empty() {
            text.chars().count()
        } else {
            text.chars().count() + 1
        };
        let gap = w.start_ms.saturating_sub(cur_end);
        let next_dur = w.end_ms.saturating_sub(cur_start);
        let should_flush = !cur_words.is_empty()
            && (cur_chars + add_len > max_chars || next_dur > max_dur || gap >= cfg.gap_split_ms);

        if should_flush {
            cues.push(CaptionCue {
                start_ms: cur_start,
                end_ms: cur_end.max(cur_start),
                text: cur_words.join(" "),
            });
            cur_words.clear();
            cur_chars = 0;
        }
        if cur_words.is_empty() {
            cur_start = w.start_ms;
        }
        cur_words.push(text);
        cur_chars += add_len;
        cur_end = w.end_ms.max(w.start_ms);
    }

    if !cur_words.is_empty() {
        cues.push(CaptionCue {
            start_ms: cur_start,
            end_ms: cur_end.max(cur_start),
            text: cur_words.join(" "),
        });
    }
    cues
}

/// Computes reading speed in characters per second (ideal <= 17-20 CPS).
pub fn reading_speed_cps(cue: &CaptionCue) -> f32 {
    let dur_ms = cue.end_ms.saturating_sub(cue.start_ms);
    if dur_ms == 0 {
        return 0.0;
    }
    let chars = cue.text.chars().count() as f32;
    chars / (dur_ms as f32 / 1000.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_words_and_splits_on_long_gap() {
        let words = vec![
            TimedWord {
                text: "Hello".into(),
                start_ms: 0,
                end_ms: 300,
            },
            TimedWord {
                text: "world".into(),
                start_ms: 320,
                end_ms: 700,
            },
            TimedWord {
                text: "Next".into(),
                start_ms: 2000,
                end_ms: 2300,
            },
        ];
        let cues = group_words_into_cues(&words, AlignConfig::default());
        assert_eq!(cues.len(), 2);
        assert_eq!(cues[0].text, "Hello world");
        assert_eq!(cues[1].text, "Next");
        assert!(reading_speed_cps(&cues[0]) > 10.0);
    }
}
