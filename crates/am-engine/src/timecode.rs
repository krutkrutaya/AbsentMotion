//! SMPTE timecode formatting/parsing (NDF and DF), frame snapping, and musical bar:beat display.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timecode {
    pub hours: u32,
    pub minutes: u32,
    pub seconds: u32,
    pub frames: u32,
    pub drop_frame: bool,
}

impl Timecode {
    pub fn from_frame(frame: u64, fps: u32, drop_frame: bool) -> Self {
        let safe_fps = fps.max(1) as u64;
        if drop_frame && (safe_fps == 30 || safe_fps == 60) {
            let drop = if safe_fps == 30 { 2u64 } else { 4u64 };
            let frames_per_10min = safe_fps * 600 - drop * 9;
            let frames_per_min = safe_fps * 60 - drop;
            let d = frame / frames_per_10min;
            let m = frame % frames_per_10min;
            let adj = if m >= drop {
                frame + drop * 9 * d + drop * ((m - drop) / frames_per_min)
            } else {
                frame + drop * 9 * d
            };
            let frames = (adj % safe_fps) as u32;
            let total_sec = adj / safe_fps;
            let seconds = (total_sec % 60) as u32;
            let minutes = ((total_sec / 60) % 60) as u32;
            let hours = (total_sec / 3600) as u32;
            Self {
                hours,
                minutes,
                seconds,
                frames,
                drop_frame: true,
            }
        } else {
            let frames = (frame % safe_fps) as u32;
            let total_sec = frame / safe_fps;
            let seconds = (total_sec % 60) as u32;
            let minutes = ((total_sec / 60) % 60) as u32;
            let hours = (total_sec / 3600) as u32;
            Self {
                hours,
                minutes,
                seconds,
                frames,
                drop_frame: false,
            }
        }
    }

    pub fn from_ms(ms: u64, fps: u32, drop_frame: bool) -> Self {
        let safe_fps = fps.max(1) as u64;
        let frame = (ms.saturating_mul(safe_fps) + 500) / 1000;
        Self::from_frame(frame, fps, drop_frame)
    }

    pub fn format(&self) -> String {
        let sep = if self.drop_frame { ';' } else { ':' };
        format!(
            "{:02}:{:02}:{:02}{}{:02}",
            self.hours, self.minutes, self.seconds, sep, self.frames
        )
    }

    pub fn parse(input: &str) -> Option<Self> {
        let s = input.trim();
        let drop_frame = s.contains(';');
        let parts: Vec<&str> = s.split(|c| c == ':' || c == ';').collect();
        if parts.len() != 4 {
            return None;
        }
        let hours = parts[0].parse::<u32>().ok()?;
        let minutes = parts[1].parse::<u32>().ok()?;
        let seconds = parts[2].parse::<u32>().ok()?;
        let frames = parts[3].parse::<u32>().ok()?;
        if minutes >= 60 || seconds >= 60 {
            return None;
        }
        Some(Self {
            hours,
            minutes,
            seconds,
            frames,
            drop_frame,
        })
    }

    pub fn to_frame(&self, fps: u32) -> u64 {
        let safe_fps = fps.max(1) as u64;
        let total_min = self.hours as u64 * 60 + self.minutes as u64;
        let base = (total_min * 60 + self.seconds as u64) * safe_fps + self.frames as u64;
        if self.drop_frame && (safe_fps == 30 || safe_fps == 60) {
            let drop = if safe_fps == 30 { 2u64 } else { 4u64 };
            let dropped = drop * (total_min - total_min / 10);
            base.saturating_sub(dropped)
        } else {
            base
        }
    }
}

/// Formats millisecond time as musical `BAR:BEAT:SIXTEENTH` (1-indexed).
pub fn format_musical_time(ms: u64, bpm: f32, beats_per_bar: u32) -> String {
    let safe_bpm = if bpm.is_finite() && bpm >= 20.0 {
        bpm.clamp(20.0, 400.0) as f64
    } else {
        120.0
    };
    let bpb = beats_per_bar.clamp(1, 16) as u64;
    let total_beats = (ms as f64 * safe_bpm) / 60_000.0;
    let beat_idx = total_beats.floor() as u64;
    let bar = beat_idx / bpb + 1;
    let beat = beat_idx % bpb + 1;
    let sixteenth = ((total_beats - beat_idx as f64) * 4.0).floor() as u64 + 1;
    format!("{bar:03}:{beat}:{sixteenth}")
}

/// Snaps a millisecond timestamp to the nearest frame boundary for `fps`.
pub fn snap_ms_to_frame(ms: u64, fps: u32) -> u64 {
    let safe_fps = fps.max(1) as f64;
    let frame_ms = 1000.0 / safe_fps;
    ((ms as f64 / frame_ms).round() * frame_ms).round() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timecode_ndf_roundtrip() {
        let tc = Timecode::from_frame(3665, 30, false);
        assert_eq!(tc.format(), "00:02:02:05");
        assert_eq!(Timecode::parse("00:02:02:05").unwrap().to_frame(30), 3665);
    }

    #[test]
    fn musical_time_120_bpm() {
        assert_eq!(format_musical_time(0, 120.0, 4), "001:1:1");
        assert_eq!(format_musical_time(2000, 120.0, 4), "002:1:1");
    }
}
