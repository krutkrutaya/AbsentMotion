//! Timeline utilities — keyframe tracks, interpolation, and snapping for the editor.

use std::collections::BTreeMap;

/// Interpolation curve between two adjacent keyframes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Easing {
    #[default]
    Linear,
    Hold,
    EaseIn,
    EaseOut,
    EaseInOut,
}

impl Easing {
    /// Evaluate normalized easing factor for `t` in `[0.0, 1.0]`.
    pub fn apply(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Self::Linear => t,
            Self::Hold => 0.0,
            Self::EaseIn => t * t,
            Self::EaseOut => 1.0 - (1.0 - t) * (1.0 - t),
            Self::EaseInOut => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(2) * 0.5
                }
            }
        }
    }
}

/// Single scalar keyframe on a timeline track.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Keyframe {
    pub time_ms: i32,
    pub value: f32,
    pub easing: Easing,
}

/// Sorted list of keyframes for one animated property.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KeyframeTrack {
    keys: Vec<Keyframe>,
}

impl KeyframeTrack {
    /// Create an empty keyframe track.
    pub fn new() -> Self {
        Self::default()
    }

    /// Insert or replace a keyframe at `key.time_ms`, keeping keys sorted by time.
    pub fn set(&mut self, key: Keyframe) {
        match self.keys.binary_search_by_key(&key.time_ms, |k| k.time_ms) {
            Ok(idx) => self.keys[idx] = key,
            Err(idx) => self.keys.insert(idx, key),
        }
    }

    /// Remove the keyframe at exactly `time_ms`, returning it if present.
    pub fn remove(&mut self, time_ms: i32) -> Option<Keyframe> {
        self.keys
            .binary_search_by_key(&time_ms, |k| k.time_ms)
            .ok()
            .map(|idx| self.keys.remove(idx))
    }

    /// Return all keyframes in ascending time order.
    pub fn keys(&self) -> &[Keyframe] {
        &self.keys
    }

    /// Return the number of keyframes.
    pub fn len(&self) -> usize {
        self.keys.len()
    }

    /// Whether the track has no keyframes.
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    /// Sample the track value at `time_ms`.
    ///
    /// Clamps to the first/last keyframe outside the track bounds.
    /// Returns `None` if the track is empty.
    pub fn sample(&self, time_ms: i32) -> Option<f32> {
        let first = self.keys.first()?;
        if time_ms <= first.time_ms {
            return Some(first.value);
        }
        let last = self.keys.last()?;
        if time_ms >= last.time_ms {
            return Some(last.value);
        }

        let right_idx = self
            .keys
            .binary_search_by_key(&time_ms, |k| k.time_ms)
            .unwrap_or_else(|idx| idx);
        let right = self.keys[right_idx];
        if right.time_ms == time_ms {
            return Some(right.value);
        }
        let left = self.keys[right_idx - 1];
        let span = (right.time_ms - left.time_ms) as f32;
        if span <= 0.0 {
            return Some(left.value);
        }
        let t = (time_ms - left.time_ms) as f32 / span;
        let eased = left.easing.apply(t);
        Some(left.value + (right.value - left.value) * eased)
    }

    /// Return keyframes within `[start_ms, end_ms]`.
    pub fn in_range(&self, start_ms: i32, end_ms: i32) -> Vec<Keyframe> {
        self.keys
            .iter()
            .copied()
            .filter(|k| k.time_ms >= start_ms && k.time_ms <= end_ms)
            .collect()
    }
}

/// Editor timeline state managing named property tracks and frame snapping.
#[derive(Debug, Clone, Default)]
pub struct Timeline {
    fps: u32,
    duration_ms: i32,
    tracks: BTreeMap<String, KeyframeTrack>,
}

impl Timeline {
    /// Create a timeline with the given frame rate and duration in milliseconds.
    pub fn new(fps: u32, duration_ms: i32) -> Self {
        Self {
            fps: fps.max(1),
            duration_ms: duration_ms.max(0),
            tracks: BTreeMap::new(),
        }
    }

    /// Frame rate in frames per second.
    pub fn fps(&self) -> u32 {
        self.fps
    }

    /// Total duration in milliseconds.
    pub fn duration_ms(&self) -> i32 {
        self.duration_ms
    }

    /// Snap a timestamp in milliseconds to the nearest frame boundary.
    pub fn snap_to_frame(&self, time_ms: i32) -> i32 {
        let clamped = time_ms.clamp(0, self.duration_ms);
        let frame_ms = 1000.0 / self.fps as f64;
        let frame = (clamped as f64 / frame_ms).round();
        (frame * frame_ms)
            .round()
            .clamp(0.0, self.duration_ms as f64) as i32
    }

    /// Convert milliseconds to zero-based frame index.
    pub fn ms_to_frame(&self, time_ms: i32) -> u32 {
        let clamped = time_ms.clamp(0, self.duration_ms) as f64;
        ((clamped * self.fps as f64) / 1000.0).floor() as u32
    }

    /// Convert zero-based frame index to milliseconds.
    pub fn frame_to_ms(&self, frame: u32) -> i32 {
        ((frame as f64 * 1000.0) / self.fps as f64)
            .round()
            .clamp(0.0, self.duration_ms as f64) as i32
    }

    /// Get or create a mutable reference to a named track.
    pub fn track_mut(&mut self, name: impl Into<String>) -> &mut KeyframeTrack {
        self.tracks.entry(name.into()).or_default()
    }

    /// Borrow a named track if it exists.
    pub fn track(&self, name: &str) -> Option<&KeyframeTrack> {
        self.tracks.get(name)
    }

    /// Remove a named track.
    pub fn remove_track(&mut self, name: &str) -> Option<KeyframeTrack> {
        self.tracks.remove(name)
    }

    /// Return all track names in sorted order.
    pub fn track_names(&self) -> Vec<&str> {
        self.tracks.keys().map(String::as_str).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn track_linear_and_hold_sampling() {
        let mut track = KeyframeTrack::new();
        track.set(Keyframe {
            time_ms: 0,
            value: 0.0,
            easing: Easing::Linear,
        });
        track.set(Keyframe {
            time_ms: 100,
            value: 50.0,
            easing: Easing::Hold,
        });
        track.set(Keyframe {
            time_ms: 200,
            value: 100.0,
            easing: Easing::Linear,
        });

        assert_eq!(track.sample(-10), Some(0.0));
        assert_eq!(track.sample(50), Some(25.0));
        assert_eq!(track.sample(150), Some(50.0));
        assert_eq!(track.sample(200), Some(100.0));
        assert_eq!(track.sample(500), Some(100.0));
    }

    #[test]
    fn track_remove_and_range() {
        let mut track = KeyframeTrack::new();
        track.set(Keyframe {
            time_ms: 100,
            value: 1.0,
            easing: Easing::Linear,
        });
        track.set(Keyframe {
            time_ms: 200,
            value: 2.0,
            easing: Easing::Linear,
        });
        track.set(Keyframe {
            time_ms: 300,
            value: 3.0,
            easing: Easing::Linear,
        });

        assert_eq!(track.in_range(150, 300).len(), 2);
        assert!(track.remove(200).is_some());
        assert_eq!(track.len(), 2);
    }

    #[test]
    fn timeline_frame_snapping() {
        let tl = Timeline::new(30, 1000);
        assert_eq!(tl.frame_to_ms(0), 0);
        assert_eq!(tl.frame_to_ms(30), 1000);
        assert_eq!(tl.snap_to_frame(35), 33);
        assert_eq!(tl.ms_to_frame(500), 15);
    }
}
