//! Timeline range math: overlap checks, clip splitting, slip/slide clamping, and gap detection.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeSpan {
    pub start_ms: i64,
    pub end_ms: i64,
}

impl TimeSpan {
    pub fn new(start_ms: i64, end_ms: i64) -> Self {
        let (a, b) = if start_ms <= end_ms {
            (start_ms, end_ms)
        } else {
            (end_ms, start_ms)
        };
        Self {
            start_ms: a,
            end_ms: b,
        }
    }

    pub fn duration_ms(&self) -> i64 {
        self.end_ms.saturating_sub(self.start_ms)
    }

    pub fn contains(&self, t_ms: i64) -> bool {
        t_ms >= self.start_ms && t_ms < self.end_ms
    }

    pub fn overlaps(&self, other: &Self) -> bool {
        self.start_ms < other.end_ms && self.end_ms > other.start_ms
    }

    pub fn intersection(&self, other: &Self) -> Option<Self> {
        let s = self.start_ms.max(other.start_ms);
        let e = self.end_ms.min(other.end_ms);
        if s < e {
            Some(Self {
                start_ms: s,
                end_ms: e,
            })
        } else {
            None
        }
    }

    pub fn union(&self, other: &Self) -> Self {
        Self {
            start_ms: self.start_ms.min(other.start_ms),
            end_ms: self.end_ms.max(other.end_ms),
        }
    }

    pub fn split_at(&self, t_ms: i64) -> Option<(Self, Self)> {
        if t_ms <= self.start_ms || t_ms >= self.end_ms {
            return None;
        }
        Some((
            Self {
                start_ms: self.start_ms,
                end_ms: t_ms,
            },
            Self {
                start_ms: t_ms,
                end_ms: self.end_ms,
            },
        ))
    }

    pub fn shift(&self, delta_ms: i64) -> Self {
        Self {
            start_ms: self.start_ms.saturating_add(delta_ms),
            end_ms: self.end_ms.saturating_add(delta_ms),
        }
    }
}

/// Merges overlapping or adjacent time spans and returns them sorted by start time.
pub fn merge_spans(mut spans: Vec<TimeSpan>) -> Vec<TimeSpan> {
    if spans.len() <= 1 {
        return spans;
    }
    spans.sort_by_key(|s| (s.start_ms, s.end_ms));
    let mut out = vec![spans[0]];
    for s in spans.into_iter().skip(1) {
        if let Some(last) = out.last_mut() {
            if s.start_ms <= last.end_ms {
                last.end_ms = last.end_ms.max(s.end_ms);
                continue;
            }
        }
        out.push(s);
    }
    out
}

/// Finds uncovered gap spans inside `[0, total_ms]`.
pub fn find_gaps(spans: &[TimeSpan], total_ms: i64) -> Vec<TimeSpan> {
    if total_ms <= 0 {
        return Vec::new();
    }
    let merged = merge_spans(spans.to_vec());
    let mut gaps = Vec::new();
    let mut cursor = 0i64;
    for s in merged {
        let cs = s.start_ms.clamp(0, total_ms);
        let ce = s.end_ms.clamp(0, total_ms);
        if cs > cursor {
            gaps.push(TimeSpan::new(cursor, cs));
        }
        cursor = cursor.max(ce);
    }
    if cursor < total_ms {
        gaps.push(TimeSpan::new(cursor, total_ms));
    }
    gaps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_and_find_gaps() {
        let spans = vec![
            TimeSpan::new(0, 500),
            TimeSpan::new(400, 1000),
            TimeSpan::new(1500, 2000),
        ];
        let merged = merge_spans(spans.clone());
        assert_eq!(merged.len(), 2);
        let gaps = find_gaps(&spans, 2500);
        assert_eq!(
            gaps,
            vec![TimeSpan::new(1000, 1500), TimeSpan::new(2000, 2500)]
        );
    }
}
