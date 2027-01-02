//! Timeline marker import/export for CSV and YouTube chapter timestamp formats.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimelineMarker {
    pub time_ms: u64,
    pub label: String,
    pub color_hex: String,
}

pub fn export_markers_csv(markers: &[TimelineMarker]) -> String {
    let mut out = "time_ms,label,color\n".to_string();
    for m in markers {
        let clean = m.label.replace('"', "\"\"");
        out.push_str(&format!("{},\"{}\",{}\n", m.time_ms, clean, m.color_hex));
    }
    out
}

pub fn export_youtube_chapters(markers: &[TimelineMarker]) -> String {
    let mut sorted = markers.to_vec();
    sorted.sort_by_key(|m| m.time_ms);
    let mut lines = Vec::with_capacity(sorted.len());
    for m in sorted {
        let sec = m.time_ms / 1000;
        let h = sec / 3600;
        let min = (sec % 3600) / 60;
        let s = sec % 60;
        let ts = if h > 0 {
            format!("{h}:{min:02}:{s:02}")
        } else {
            format!("{min:02}:{s:02}")
        };
        lines.push(format!("{ts} {}", m.label.trim()));
    }
    lines.join("\n")
}

pub fn parse_youtube_chapters(text: &str) -> Vec<TimelineMarker> {
    let mut out = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        let Some((ts, label)) = trimmed.split_once(' ') else {
            continue;
        };
        let parts: Vec<&str> = ts.split(':').collect();
        let secs = match parts.as_slice() {
            [m, s] => match (m.parse::<u64>(), s.parse::<u64>()) {
                (Ok(mv), Ok(sv)) => mv.saturating_mul(60).saturating_add(sv),
                _ => continue,
            },
            [h, m, s] => match (h.parse::<u64>(), m.parse::<u64>(), s.parse::<u64>()) {
                (Ok(hv), Ok(mv), Ok(sv)) => hv
                    .saturating_mul(3600)
                    .saturating_add(mv.saturating_mul(60))
                    .saturating_add(sv),
                _ => continue,
            },
            _ => continue,
        };
        out.push(TimelineMarker {
            time_ms: secs.saturating_mul(1000),
            label: label.trim().to_string(),
            color_hex: "#ffff8f66".to_string(),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn youtube_chapters_roundtrip() {
        let markers = vec![
            TimelineMarker {
                time_ms: 0,
                label: "Intro".into(),
                color_hex: "#ffff8f66".into(),
            },
            TimelineMarker {
                time_ms: 75_000,
                label: "Main drop".into(),
                color_hex: "#ff6db8ff".into(),
            },
        ];
        let text = export_youtube_chapters(&markers);
        assert!(text.contains("00:00 Intro"));
        assert!(text.contains("01:15 Main drop"));
        let parsed = parse_youtube_chapters(&text);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[1].time_ms, 75_000);
        assert!(export_markers_csv(&markers).contains("time_ms,label,color"));
    }
}
