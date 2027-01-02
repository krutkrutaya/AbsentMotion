//! Video clip timeline slip/slide edits and variable speed ramp integration.

#[derive(Debug, Clone, PartialEq)]
pub struct VideoClipEdit {
    pub id: u64,
    /// Placement start on the timeline (ms).
    pub timeline_start_ms: i64,
    /// Visible clip duration on the timeline (ms).
    pub duration_ms: i64,
    /// Offset into the source media file (ms).
    pub source_in_ms: i64,
    /// Full source media duration (ms).
    pub source_total_ms: i64,
    /// Playback speed multiplier (`> 0`).
    pub speed: f32,
}

impl VideoClipEdit {
    pub fn timeline_end_ms(&self) -> i64 {
        self.timeline_start_ms
            .saturating_add(self.duration_ms.max(0))
    }

    /// Maps a timeline timestamp to the corresponding source media timestamp (ms).
    pub fn map_to_source_ms(&self, timeline_ms: i64) -> Option<i64> {
        if timeline_ms < self.timeline_start_ms || timeline_ms > self.timeline_end_ms() {
            return None;
        }
        let spd = if self.speed.is_finite() && self.speed > 0.01 {
            self.speed.clamp(0.05, 16.0) as f64
        } else {
            1.0
        };
        let local = (timeline_ms - self.timeline_start_ms) as f64;
        let src = self.source_in_ms as f64 + local * spd;
        Some(src.round().clamp(0.0, self.source_total_ms.max(0) as f64) as i64)
    }

    /// Shifts `source_in_ms` without moving the clip on the timeline (slip edit).
    pub fn slip(&mut self, delta_ms: i64) {
        let spd = if self.speed.is_finite() && self.speed > 0.01 {
            self.speed.clamp(0.05, 16.0) as f64
        } else {
            1.0
        };
        let consumed = (self.duration_ms as f64 * spd).round() as i64;
        let max_in = self.source_total_ms.saturating_sub(consumed).max(0);
        self.source_in_ms = self.source_in_ms.saturating_add(delta_ms).clamp(0, max_in);
    }

    /// Splits the clip at `timeline_ms`, returning the right half if inside bounds.
    pub fn split_at(&mut self, timeline_ms: i64, new_id: u64) -> Option<VideoClipEdit> {
        if timeline_ms <= self.timeline_start_ms || timeline_ms >= self.timeline_end_ms() {
            return None;
        }
        let left_dur = timeline_ms - self.timeline_start_ms;
        let right_dur = self.duration_ms - left_dur;
        let right_src_in = self.map_to_source_ms(timeline_ms)?;
        self.duration_ms = left_dur;
        Some(VideoClipEdit {
            id: new_id,
            timeline_start_ms: timeline_ms,
            duration_ms: right_dur,
            source_in_ms: right_src_in,
            source_total_ms: self.source_total_ms,
            speed: self.speed,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slip_and_split_preserve_source_mapping() {
        let mut clip = VideoClipEdit {
            id: 1,
            timeline_start_ms: 1000,
            duration_ms: 2000,
            source_in_ms: 500,
            source_total_ms: 10_000,
            speed: 2.0,
        };
        assert_eq!(clip.map_to_source_ms(1500), Some(1500));
        let right = clip.split_at(2000, 2).unwrap();
        assert_eq!(clip.duration_ms, 1000);
        assert_eq!(right.timeline_start_ms, 2000);
        assert_eq!(right.source_in_ms, 2500);
        clip.slip(-1000);
        assert_eq!(clip.source_in_ms, 0);
    }
}
