//! Magnetic timeline snapping against playhead, markers, clip edges, and beat grid.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapSource {
    Playhead,
    ClipStart,
    ClipEnd,
    Marker,
    BeatGrid,
    FrameGrid,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SnapTarget {
    pub time_ms: i32,
    pub source: SnapSource,
    pub priority: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SnapResult {
    pub time_ms: i32,
    pub snapped: bool,
    pub guide_ms: Option<i32>,
    pub source: Option<SnapSource>,
}

#[derive(Clone, Debug)]
pub struct SnapEngine {
    pub enabled: bool,
    pub threshold_px: f32,
    pub pixels_per_second: f32,
    pub targets: Vec<SnapTarget>,
    pub grid_step_ms: Option<i32>,
}

impl Default for SnapEngine {
    fn default() -> Self {
        Self {
            enabled: true,
            threshold_px: 8.0,
            pixels_per_second: 120.0,
            targets: Vec::new(),
            grid_step_ms: None,
        }
    }
}

impl SnapEngine {
    pub fn threshold_ms(&self) -> i32 {
        let pps = self.pixels_per_second.max(1.0);
        ((self.threshold_px.max(0.0) / pps) * 1000.0).round() as i32
    }

    pub fn add_target(&mut self, time_ms: i32, source: SnapSource) {
        let priority = match source {
            SnapSource::Playhead => 4,
            SnapSource::Marker => 3,
            SnapSource::ClipStart | SnapSource::ClipEnd => 2,
            SnapSource::BeatGrid => 1,
            SnapSource::FrameGrid => 0,
        };
        self.targets.push(SnapTarget {
            time_ms,
            source,
            priority,
        });
    }

    pub fn snap(&self, raw_time_ms: i32) -> SnapResult {
        if !self.enabled {
            return SnapResult {
                time_ms: raw_time_ms,
                snapped: false,
                guide_ms: None,
                source: None,
            };
        }
        let max_dist = self.threshold_ms().max(1);
        let mut best: Option<(i32, u8, i32, SnapSource)> = None;

        for t in &self.targets {
            let d = (t.time_ms as i64 - raw_time_ms as i64).abs() as i32;
            if d <= max_dist {
                let replace = match best {
                    None => true,
                    Some((bd, bp, _, _)) => d < bd || (d == bd && t.priority > bp),
                };
                if replace {
                    best = Some((d, t.priority, t.time_ms, t.source));
                }
            }
        }

        if let Some(step) = self.grid_step_ms.filter(|&s| s > 0) {
            let grid_t = ((raw_time_ms as f64 / step as f64).round() as i64 * step as i64)
                .clamp(i32::MIN as i64, i32::MAX as i64) as i32;
            let d = (grid_t as i64 - raw_time_ms as i64).abs() as i32;
            if d <= max_dist {
                let replace = match best {
                    None => true,
                    Some((bd, _, _, _)) => d < bd,
                };
                if replace {
                    best = Some((d, 0, grid_t, SnapSource::FrameGrid));
                }
            }
        }

        if let Some((_, _, time_ms, source)) = best {
            SnapResult {
                time_ms,
                snapped: true,
                guide_ms: Some(time_ms),
                source: Some(source),
            }
        } else {
            SnapResult {
                time_ms: raw_time_ms,
                snapped: false,
                guide_ms: None,
                source: None,
            }
        }
    }

    pub fn clear(&mut self) {
        self.targets.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_closer_and_higher_priority_target() {
        let mut engine = SnapEngine {
            enabled: true,
            threshold_px: 10.0,
            pixels_per_second: 100.0, // 100ms threshold
            targets: Vec::new(),
            grid_step_ms: Some(500),
        };
        engine.add_target(1000, SnapSource::ClipEnd);
        engine.add_target(1000, SnapSource::Playhead);
        let r = engine.snap(1040);
        assert!(r.snapped);
        assert_eq!(r.time_ms, 1000);
        assert_eq!(r.source, Some(SnapSource::Playhead));

        let far = engine.snap(1250);
        assert!(!far.snapped);
        assert_eq!(far.time_ms, 1250);
    }
}
