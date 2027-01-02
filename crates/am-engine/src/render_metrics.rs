//! Rolling frame-time histogram, cache hit-rate tracker, and performance summary metrics.

use std::collections::VecDeque;

#[derive(Debug, Clone)]
pub struct RenderMetrics {
    window: usize,
    frame_times_ms: VecDeque<f32>,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub dropped_frames: u64,
    pub rendered_frames: u64,
}

impl Default for RenderMetrics {
    fn default() -> Self {
        Self::new(120)
    }
}

impl RenderMetrics {
    pub fn new(window: usize) -> Self {
        Self {
            window: window.clamp(8, 1024),
            frame_times_ms: VecDeque::new(),
            cache_hits: 0,
            cache_misses: 0,
            dropped_frames: 0,
            rendered_frames: 0,
        }
    }

    pub fn record_frame(&mut self, duration_ms: f32, budget_ms: f32) {
        if !duration_ms.is_finite() || duration_ms < 0.0 {
            return;
        }
        if self.frame_times_ms.len() >= self.window {
            self.frame_times_ms.pop_front();
        }
        self.frame_times_ms.push_back(duration_ms);
        self.rendered_frames = self.rendered_frames.saturating_add(1);
        if budget_ms > 0.0 && duration_ms > budget_ms {
            self.dropped_frames = self.dropped_frames.saturating_add(1);
        }
    }

    pub fn record_cache(&mut self, hit: bool) {
        if hit {
            self.cache_hits = self.cache_hits.saturating_add(1);
        } else {
            self.cache_misses = self.cache_misses.saturating_add(1);
        }
    }

    pub fn cache_hit_rate(&self) -> f32 {
        let total = self.cache_hits.saturating_add(self.cache_misses);
        if total == 0 {
            0.0
        } else {
            (self.cache_hits as f32 / total as f32).clamp(0.0, 1.0)
        }
    }

    pub fn avg_frame_ms(&self) -> f32 {
        if self.frame_times_ms.is_empty() {
            return 0.0;
        }
        let sum: f32 = self.frame_times_ms.iter().sum();
        sum / self.frame_times_ms.len() as f32
    }

    pub fn estimated_fps(&self) -> f32 {
        let avg = self.avg_frame_ms();
        if avg <= 1e-4 {
            0.0
        } else {
            (1000.0 / avg).clamp(0.0, 1000.0)
        }
    }

    pub fn percentile_ms(&self, p: f32) -> f32 {
        if self.frame_times_ms.is_empty() {
            return 0.0;
        }
        let mut sorted: Vec<f32> = self.frame_times_ms.iter().copied().collect();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let idx = ((p.clamp(0.0, 1.0) * (sorted.len() - 1) as f32).round() as usize)
            .min(sorted.len() - 1);
        sorted[idx]
    }

    pub fn format_overlay(&self) -> String {
        format!(
            "{:.1} fps | avg {:.2}ms | p95 {:.2}ms | cache {:.0}% | drop {}",
            self.estimated_fps(),
            self.avg_frame_ms(),
            self.percentile_ms(0.95),
            self.cache_hit_rate() * 100.0,
            self.dropped_frames
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentiles_and_hit_rate() {
        let mut m = RenderMetrics::new(32);
        for v in [10.0, 12.0, 16.0, 20.0, 30.0] {
            m.record_frame(v, 16.6);
        }
        m.record_cache(true);
        m.record_cache(true);
        m.record_cache(false);
        assert_eq!(m.dropped_frames, 2);
        assert!(m.percentile_ms(0.95) >= 20.0);
        assert!((m.cache_hit_rate() - (2.0 / 3.0)).abs() < 1e-3);
    }
}
