//! Export frame scheduling, chunk partitioning, and ETA estimation.

/// Time range and frame rate defining an export job's frame sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExportPlan {
    pub start_ms: i32,
    pub end_ms: i32,
    pub fps: u32,
}

impl ExportPlan {
    /// Construct a validated export plan (`end_ms >= start_ms`, `fps` in `1..=240`).
    pub fn new(start_ms: i32, end_ms: i32, fps: u32) -> Self {
        let s = start_ms.max(0);
        let e = end_ms.max(s);
        Self {
            start_ms: s,
            end_ms: e,
            fps: fps.clamp(1, 240),
        }
    }

    /// Total duration in milliseconds.
    pub fn duration_ms(&self) -> u32 {
        (self.end_ms - self.start_ms).max(0) as u32
    }

    /// Total number of frames to render (at least 1).
    pub fn total_frames(&self) -> u32 {
        let frames = ((self.duration_ms() as u64 * self.fps as u64) / 1000) as u32;
        frames.max(1)
    }

    /// Compute the timestamp in milliseconds for zero-based `frame_index`.
    pub fn frame_time_ms(&self, frame_index: u32) -> i32 {
        let idx = frame_index.min(self.total_frames().saturating_sub(1));
        let offset_ms = ((idx as u64 * 1000) / self.fps as u64) as i32;
        self.start_ms.saturating_add(offset_ms).min(self.end_ms)
    }

    /// Partition frame indices into contiguous chunks for worker threads.
    pub fn chunks(&self, chunk_size: usize) -> Vec<(u32, u32)> {
        let total = self.total_frames();
        let step = chunk_size.max(1) as u32;
        let mut out = Vec::new();
        let mut start = 0u32;
        while start < total {
            let end = start.saturating_add(step).min(total);
            out.push((start, end));
            start = end;
        }
        out
    }

    /// Compute clamped progress (`0.0..=1.0`) and optional ETA in seconds.
    pub fn progress_and_eta(&self, completed: u32, elapsed_secs: f64) -> (f32, Option<f64>) {
        let total = self.total_frames();
        let done = completed.min(total);
        let ratio = (done as f32 / total as f32).clamp(0.0, 1.0);
        if done == 0 || !elapsed_secs.is_finite() || elapsed_secs <= 0.0 {
            return (ratio, None);
        }
        let rate = done as f64 / elapsed_secs;
        let remaining = (total - done) as f64 / rate;
        (ratio, Some(remaining.max(0.0)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_plan_chunks_and_eta() {
        let plan = ExportPlan::new(0, 2000, 30);
        assert_eq!(plan.total_frames(), 60);
        assert_eq!(plan.frame_time_ms(0), 0);
        assert_eq!(plan.frame_time_ms(30), 1000);
        assert_eq!(plan.chunks(25), vec![(0, 25), (25, 50), (50, 60)]);
        let (p, eta) = plan.progress_and_eta(30, 10.0);
        assert!((p - 0.5).abs() < 1e-4);
        assert!((eta.unwrap() - 10.0).abs() < 1e-4);
    }
}
