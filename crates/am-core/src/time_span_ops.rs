//! Interval algebra for timeline clips, work areas, and marker ranges.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimeSpan {
    pub start_ms: i64,
    pub end_ms: i64,
}

impl TimeSpan {
    pub fn new(start_ms: i64, end_ms: i64) -> Self {
        if end_ms < start_ms {
            Self {
                start_ms: end_ms,
                end_ms: start_ms,
            }
        } else {
            Self { start_ms, end_ms }
        }
    }

    pub fn duration_ms(self) -> i64 {
        self.end_ms.saturating_sub(self.start_ms)
    }

    pub fn is_empty(self) -> bool {
        self.end_ms <= self.start_ms
    }

    pub fn contains(self, t_ms: i64) -> bool {
        t_ms >= self.start_ms && t_ms < self.end_ms
    }

    pub fn overlaps(self, other: Self) -> bool {
        self.start_ms < other.end_ms && other.start_ms < self.end_ms
    }

    pub fn intersection(self, other: Self) -> Option<Self> {
        let s = self.start_ms.max(other.start_ms);
        let e = self.end_ms.min(other.end_ms);
        if e > s {
            Some(Self {
                start_ms: s,
                end_ms: e,
            })
        } else {
            None
        }
    }

    pub fn union_bounds(self, other: Self) -> Self {
        Self {
            start_ms: self.start_ms.min(other.start_ms),
            end_ms: self.end_ms.max(other.end_ms),
        }
    }

    pub fn shift(self, delta_ms: i64) -> Self {
        Self {
            start_ms: self.start_ms.saturating_add(delta_ms),
            end_ms: self.end_ms.saturating_add(delta_ms),
        }
    }

    pub fn clamp_within(self, bounds: Self) -> Option<Self> {
        self.intersection(bounds)
    }

    pub fn split_at(self, t_ms: i64) -> (Option<Self>, Option<Self>) {
        if t_ms <= self.start_ms {
            (None, Some(self))
        } else if t_ms >= self.end_ms {
            (Some(self), None)
        } else {
            (
                Some(Self {
                    start_ms: self.start_ms,
                    end_ms: t_ms,
                }),
                Some(Self {
                    start_ms: t_ms,
                    end_ms: self.end_ms,
                }),
            )
        }
    }
}

/// Merge overlapping or adjacent time spans into sorted disjoint spans.
pub fn merge_spans(spans: &[TimeSpan]) -> Vec<TimeSpan> {
    if spans.is_empty() {
        return Vec::new();
    }
    let mut sorted: Vec<TimeSpan> = spans.iter().copied().filter(|s| !s.is_empty()).collect();
    sorted.sort_by_key(|s| (s.start_ms, s.end_ms));
    let mut out: Vec<TimeSpan> = Vec::with_capacity(sorted.len());
    for s in sorted {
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

/// Subtract `cut` from `source`, returning 0, 1, or 2 remaining spans.
pub fn subtract_span(source: TimeSpan, cut: TimeSpan) -> Vec<TimeSpan> {
    let Some(hit) = source.intersection(cut) else {
        return vec![source];
    };
    let mut out = Vec::with_capacity(2);
    if hit.start_ms > source.start_ms {
        out.push(TimeSpan::new(source.start_ms, hit.start_ms));
    }
    if hit.end_ms < source.end_ms {
        out.push(TimeSpan::new(hit.end_ms, source.end_ms));
    }
    out
}

/// Compute uncovered gaps inside `bounds` not covered by `spans`.
pub fn find_gaps(bounds: TimeSpan, spans: &[TimeSpan]) -> Vec<TimeSpan> {
    let merged = merge_spans(spans);
    let mut cursor = bounds.start_ms;
    let mut gaps = Vec::new();
    for s in merged {
        let Some(clipped) = s.intersection(bounds) else {
            continue;
        };
        if clipped.start_ms > cursor {
            gaps.push(TimeSpan::new(cursor, clipped.start_ms));
        }
        cursor = cursor.max(clipped.end_ms);
    }
    if cursor < bounds.end_ms {
        gaps.push(TimeSpan::new(cursor, bounds.end_ms));
    }
    gaps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_subtracts_and_finds_gaps() {
        let spans = [
            TimeSpan::new(100, 300),
            TimeSpan::new(250, 500),
            TimeSpan::new(700, 900),
        ];
        let merged = merge_spans(&spans);
        assert_eq!(
            merged,
            vec![TimeSpan::new(100, 500), TimeSpan::new(700, 900)]
        );
        let gaps = find_gaps(TimeSpan::new(0, 1000), &spans);
        assert_eq!(
            gaps,
            vec![
                TimeSpan::new(0, 100),
                TimeSpan::new(500, 700),
                TimeSpan::new(900, 1000),
            ]
        );
        assert_eq!(
            subtract_span(TimeSpan::new(0, 1000), TimeSpan::new(200, 800)),
            vec![TimeSpan::new(0, 200), TimeSpan::new(800, 1000)]
        );
    }
}
