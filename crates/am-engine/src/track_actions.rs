//! Non-destructive timeline clip arrangement helpers (`TrackActions.kt`).

/// Contiguous clip span on a single timeline track.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackClip {
    pub id: i64,
    pub start_ms: i32,
    pub end_ms: i32,
}

impl TrackClip {
    /// Clip duration in milliseconds (minimum 0).
    pub fn duration_ms(&self) -> i32 {
        self.end_ms.saturating_sub(self.start_ms).max(0)
    }
}

/// Remove the clip with `clip_id` and shift all later clips left by its duration.
pub fn ripple_delete(clips: &mut Vec<TrackClip>, clip_id: i64) -> bool {
    let Some(idx) = clips.iter().position(|c| c.id == clip_id) else {
        return false;
    };
    let removed = clips.remove(idx);
    let dur = removed.duration_ms();
    for clip in clips.iter_mut() {
        if clip.start_ms >= removed.end_ms {
            clip.start_ms = clip.start_ms.saturating_sub(dur).max(0);
            clip.end_ms = clip.end_ms.saturating_sub(dur).max(clip.start_ms);
        }
    }
    true
}

/// Close all empty gaps between clips, packing them back-to-back starting at `start_at_ms`.
pub fn close_gaps(clips: &mut [TrackClip], start_at_ms: i32) {
    clips.sort_by_key(|c| (c.start_ms, c.id));
    let mut cursor = start_at_ms.max(0);
    for clip in clips.iter_mut() {
        let dur = clip.duration_ms();
        clip.start_ms = cursor;
        clip.end_ms = cursor.saturating_add(dur);
        cursor = clip.end_ms;
    }
}

/// Snap every clip's start time to the nearest grid interval while preserving duration.
pub fn snap_clips_to_grid(clips: &mut [TrackClip], grid_ms: i32) {
    let step = grid_ms.max(1);
    for clip in clips.iter_mut() {
        let dur = clip.duration_ms();
        let snapped = (((clip.start_ms as f64) / step as f64).round() as i32)
            .saturating_mul(step)
            .max(0);
        clip.start_ms = snapped;
        clip.end_ms = snapped.saturating_add(dur);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ripple_close_gaps_and_snap() {
        let mut clips = vec![
            TrackClip {
                id: 1,
                start_ms: 0,
                end_ms: 500,
            },
            TrackClip {
                id: 2,
                start_ms: 700,
                end_ms: 1000,
            },
            TrackClip {
                id: 3,
                start_ms: 1500,
                end_ms: 2000,
            },
        ];
        close_gaps(&mut clips, 0);
        assert_eq!(clips[1].start_ms, 500);
        assert_eq!(clips[2].start_ms, 800);

        assert!(ripple_delete(&mut clips, 2));
        assert_eq!(clips.len(), 2);
        assert_eq!(clips[1].start_ms, 500);

        clips[1].start_ms = 518;
        clips[1].end_ms = 1018;
        snap_clips_to_grid(&mut clips, 50);
        assert_eq!(clips[1].start_ms, 500);
    }
}
