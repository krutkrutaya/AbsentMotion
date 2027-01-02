//! Adaptive timeline ruler tick calculation, visible culling, and playhead snapping.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RulerUnit {
    Frames,
    Seconds,
    Minutes,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RulerTick {
    pub time_ms: u64,
    pub x_px: f32,
    pub is_major: bool,
    pub label: Option<String>,
}

/// Computes major and minor ruler ticks for the visible viewport range.
pub fn compute_ruler_ticks(
    scroll_ms: f64,
    px_per_sec: f64,
    viewport_w_px: f32,
    duration_ms: u64,
    fps: u32,
) -> Vec<RulerTick> {
    if !scroll_ms.is_finite()
        || !px_per_sec.is_finite()
        || px_per_sec <= 1.0
        || viewport_w_px <= 0.0
    {
        return Vec::new();
    }
    let pps = px_per_sec.clamp(2.0, 2000.0);
    let visible_ms = (viewport_w_px as f64 / pps) * 1000.0;
    let end_ms = (scroll_ms + visible_ms)
        .min(duration_ms as f64 + 1000.0)
        .max(0.0);

    // Choose major step (ms) so labels stay ~80-160px apart.
    let min_major_ms = (80.0 / pps) * 1000.0;
    let candidates_ms: &[f64] = &[
        100.0, 250.0, 500.0, 1000.0, 2000.0, 5000.0, 10_000.0, 15_000.0, 30_000.0, 60_000.0,
        120_000.0, 300_000.0,
    ];
    let major_ms = candidates_ms
        .iter()
        .copied()
        .find(|&c| c >= min_major_ms)
        .unwrap_or(600_000.0);
    let minor_divs = if major_ms <= 500.0 { 5 } else { 4 };
    let minor_ms = major_ms / minor_divs as f64;

    let first_idx = ((scroll_ms / minor_ms).floor() as i64).max(0);
    let last_idx = ((end_ms / minor_ms).ceil() as i64).max(first_idx);
    let max_ticks = 512i64;
    let mut ticks = Vec::new();

    for idx in first_idx..=last_idx.min(first_idx + max_ticks) {
        let t_ms = (idx as f64 * minor_ms).round() as u64;
        if t_ms > duration_ms.saturating_add(1000) {
            break;
        }
        let x_px = (((t_ms as f64 - scroll_ms) / 1000.0) * pps) as f32;
        if x_px < -10.0 || x_px > viewport_w_px + 10.0 {
            continue;
        }
        let is_major = idx % minor_divs == 0;
        let label = if is_major {
            Some(format_ruler_label(t_ms, fps, major_ms < 1000.0))
        } else {
            None
        };
        ticks.push(RulerTick {
            time_ms: t_ms,
            x_px,
            is_major,
            label,
        });
    }
    ticks
}

pub fn format_ruler_label(ms: u64, fps: u32, show_frames: bool) -> String {
    let total_sec = ms / 1000;
    let min = total_sec / 60;
    let sec = total_sec % 60;
    if show_frames {
        let safe_fps = fps.max(1) as u64;
        let frame = ((ms % 1000) * safe_fps + 500) / 1000;
        format!("{min:02}:{sec:02}:{frame:02}")
    } else {
        format!("{min:02}:{sec:02}")
    }
}

/// Snaps a candidate playhead timestamp to the nearest target within `snap_px` screen pixels.
pub fn snap_playhead_ms(
    candidate_ms: u64,
    targets_ms: &[u64],
    px_per_sec: f64,
    snap_px: f32,
) -> u64 {
    if targets_ms.is_empty() || !px_per_sec.is_finite() || px_per_sec <= 1.0 {
        return candidate_ms;
    }
    let thresh_ms = ((snap_px.max(1.0) as f64 / px_per_sec) * 1000.0).round() as u64;
    let mut best = candidate_ms;
    let mut best_dist = thresh_ms.saturating_add(1);
    for &t in targets_ms {
        let d = candidate_ms.abs_diff(t);
        if d <= thresh_ms && d < best_dist {
            best = t;
            best_dist = d;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ruler_generates_major_and_minor_ticks() {
        let ticks = compute_ruler_ticks(0.0, 100.0, 800.0, 10_000, 30);
        assert!(ticks.iter().any(|t| t.is_major && t.label.is_some()));
        assert!(ticks.iter().any(|t| !t.is_major));
    }

    #[test]
    fn snap_playhead_hits_nearby_marker() {
        let snapped = snap_playhead_ms(1020, &[500, 1000, 2000], 100.0, 8.0);
        assert_eq!(snapped, 1000);
        let miss = snap_playhead_ms(1300, &[500, 1000, 2000], 100.0, 8.0);
        assert_eq!(miss, 1300);
    }
}
