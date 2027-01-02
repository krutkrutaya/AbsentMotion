//! Formatting helpers for timeline ruler labels, durations, and zoom-adaptive tick intervals.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RulerFormat {
    Seconds,
    Timecode,
    Frames,
    Milliseconds,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RulerTicks {
    pub major_step_ms: i32,
    pub minor_per_major: u32,
}

const NICE_STEPS_MS: [i32; 13] = [
    100, 200, 500, 1000, 2000, 5000, 10_000, 15_000, 30_000, 60_000, 120_000, 300_000, 600_000,
];

/// Pick a readable major/minor tick spacing so major labels stay ~`min_px` apart.
pub fn choose_ruler_ticks(pixels_per_second: f32, min_px: f32) -> RulerTicks {
    let pps = pixels_per_second.max(1.0);
    let target_ms = (min_px.max(24.0) / pps) * 1000.0;
    let major = NICE_STEPS_MS
        .iter()
        .copied()
        .find(|&s| s as f32 >= target_ms)
        .unwrap_or(*NICE_STEPS_MS.last().unwrap_or(&60_000));
    let minor_per_major = match major {
        100 | 200 => 2,
        500 | 1000 | 5000 | 10_000 | 60_000 | 300_000 => 5,
        2000 | 20_000 | 120_000 => 4,
        15_000 | 30_000 => 3,
        _ => 4,
    };
    RulerTicks {
        major_step_ms: major,
        minor_per_major,
    }
}

/// Format a timestamp in milliseconds according to the active ruler display format.
pub fn format_ruler_label(time_ms: i32, fps: f32, format: RulerFormat) -> String {
    let neg = time_ms < 0;
    let abs_ms = (time_ms as i64).unsigned_abs();
    let sign = if neg { "-" } else { "" };
    match format {
        RulerFormat::Milliseconds => format!("{sign}{abs_ms}ms"),
        RulerFormat::Frames => {
            let rate = if fps.is_finite() && fps > 0.0 {
                fps as f64
            } else {
                30.0
            };
            let frame = ((abs_ms as f64 / 1000.0) * rate).round() as u64;
            format!("{sign}{frame}f")
        }
        RulerFormat::Seconds => {
            let secs = abs_ms / 1000;
            let tenths = (abs_ms % 1000) / 100;
            if secs >= 60 {
                let m = secs / 60;
                let s = secs % 60;
                format!("{sign}{m}:{s:02}")
            } else if tenths > 0 {
                format!("{sign}{secs}.{tenths}s")
            } else {
                format!("{sign}{secs}s")
            }
        }
        RulerFormat::Timecode => {
            let rate = if fps.is_finite() && fps > 0.0 {
                fps.round().max(1.0) as u64
            } else {
                30
            };
            let total_secs = abs_ms / 1000;
            let ms_rem = abs_ms % 1000;
            let frames = (ms_rem * rate) / 1000;
            let h = total_secs / 3600;
            let m = (total_secs % 3600) / 60;
            let s = total_secs % 60;
            if h > 0 {
                format!("{sign}{h:02}:{m:02}:{s:02}:{frames:02}")
            } else {
                format!("{sign}{m:02}:{s:02}:{frames:02}")
            }
        }
    }
}

/// Format a human-readable compact duration string (e.g. `1m 23.4s`).
pub fn format_duration_compact(duration_ms: u64) -> String {
    if duration_ms < 1000 {
        return format!("{duration_ms}ms");
    }
    let total_secs = duration_ms / 1000;
    let tenths = (duration_ms % 1000) / 100;
    if total_secs < 60 {
        if tenths == 0 {
            format!("{total_secs}s")
        } else {
            format!("{total_secs}.{tenths}s")
        }
    } else if total_secs < 3600 {
        format!("{}m {}s", total_secs / 60, total_secs % 60)
    } else {
        format!("{}h {}m", total_secs / 3600, (total_secs % 3600) / 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_timecode_frames_and_ticks() {
        assert_eq!(
            format_ruler_label(1500, 30.0, RulerFormat::Timecode),
            "00:01:15"
        );
        assert_eq!(format_ruler_label(1000, 60.0, RulerFormat::Frames), "60f");
        assert_eq!(format_ruler_label(2500, 30.0, RulerFormat::Seconds), "2.5s");
        assert_eq!(format_duration_compact(83_400), "1m 23s");
        let ticks = choose_ruler_ticks(120.0, 80.0);
        assert!(ticks.major_step_ms >= 500);
        assert!(ticks.minor_per_major >= 2);
    }
}
