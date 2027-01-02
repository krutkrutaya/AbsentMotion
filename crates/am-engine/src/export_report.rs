//! Export progress estimator, ETA calculation, and final render report formatter.

#[derive(Debug, Clone, PartialEq)]
pub struct ExportProgress {
    pub frames_done: u64,
    pub total_frames: u64,
    pub elapsed_ms: u64,
    pub bytes_written: u64,
}

impl ExportProgress {
    pub fn fraction(&self) -> f32 {
        if self.total_frames == 0 {
            return 0.0;
        }
        (self.frames_done as f32 / self.total_frames as f32).clamp(0.0, 1.0)
    }

    pub fn fps(&self) -> f32 {
        if self.elapsed_ms == 0 {
            return 0.0;
        }
        (self.frames_done as f64 / (self.elapsed_ms as f64 / 1000.0)) as f32
    }

    pub fn eta_secs(&self) -> Option<u64> {
        if self.frames_done == 0 || self.frames_done >= self.total_frames {
            return None;
        }
        let fps = self.fps() as f64;
        if !fps.is_finite() || fps <= 1e-4 {
            return None;
        }
        let remain = self.total_frames.saturating_sub(self.frames_done) as f64;
        Some((remain / fps).ceil() as u64)
    }

    pub fn format_status_line(&self) -> String {
        let pct = (self.fraction() * 100.0).round() as u32;
        let eta = match self.eta_secs() {
            Some(s) if s >= 60 => format!("{}m {}s", s / 60, s % 60),
            Some(s) => format!("{s}s"),
            None => "—".to_string(),
        };
        let mb = self.bytes_written as f64 / (1024.0 * 1024.0);
        format!(
            "{pct}% ({}/{}) | {:.1} fps | ETA {eta} | {mb:.1} MiB",
            self.frames_done,
            self.total_frames,
            self.fps()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_fraction_fps_and_eta() {
        let p = ExportProgress {
            frames_done: 50,
            total_frames: 200,
            elapsed_ms: 2_000,
            bytes_written: 10 * 1024 * 1024,
        };
        assert!((p.fraction() - 0.25).abs() < 1e-4);
        assert!((p.fps() - 25.0).abs() < 0.1);
        assert_eq!(p.eta_secs(), Some(6));
        assert!(p.format_status_line().contains("25%"));
    }
}
