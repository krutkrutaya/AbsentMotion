//! Content-addressed scene frame key generation and invalidation tracking.

use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FrameCacheKey {
    pub scene_hash: u64,
    pub time_ms: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Default)]
pub struct DirtyTimeRanges {
    ranges: Vec<(i32, i32)>,
}

impl DirtyTimeRanges {
    pub fn mark_range(&mut self, start_ms: i32, end_ms: i32) {
        let (a, b) = if start_ms <= end_ms {
            (start_ms, end_ms)
        } else {
            (end_ms, start_ms)
        };
        self.ranges.push((a, b));
        self.coalesce();
    }

    pub fn is_dirty(&self, time_ms: i32) -> bool {
        self.ranges
            .iter()
            .any(|&(a, b)| time_ms >= a && time_ms <= b)
    }

    pub fn take_ranges(&mut self) -> Vec<(i32, i32)> {
        std::mem::take(&mut self.ranges)
    }

    pub fn invalidation_set(&self, timestamps: &[i32]) -> HashSet<i32> {
        timestamps
            .iter()
            .copied()
            .filter(|&t| self.is_dirty(t))
            .collect()
    }

    fn coalesce(&mut self) {
        if self.ranges.len() <= 1 {
            return;
        }
        self.ranges.sort_by_key(|&(a, b)| (a, b));
        let mut merged = vec![self.ranges[0]];
        for (a, b) in self.ranges.drain(1..) {
            if let Some(last) = merged.last_mut() {
                if a <= last.1 {
                    last.1 = last.1.max(b);
                    continue;
                }
            }
            merged.push((a, b));
        }
        self.ranges = merged;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coalesces_overlapping_dirty_ranges() {
        let mut d = DirtyTimeRanges::default();
        d.mark_range(0, 500);
        d.mark_range(400, 900);
        assert!(d.is_dirty(700));
        assert!(!d.is_dirty(1200));
        assert_eq!(d.take_ranges(), vec![(0, 900)]);
    }
}
