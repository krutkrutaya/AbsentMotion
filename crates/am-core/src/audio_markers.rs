//! Audio marker track management: beat/cue snapping, region loop bounds, and filtering.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioMarkerKind {
    Beat,
    Downbeat,
    Cue,
    LoopStart,
    LoopEnd,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioMarker {
    pub time_ms: u64,
    pub kind: AudioMarkerKind,
    pub label: String,
}

#[derive(Debug, Clone, Default)]
pub struct AudioMarkerTrack {
    markers: Vec<AudioMarker>,
}

impl AudioMarkerTrack {
    pub fn add(&mut self, time_ms: u64, kind: AudioMarkerKind, label: impl Into<String>) {
        self.markers.push(AudioMarker {
            time_ms,
            kind,
            label: label.into(),
        });
        self.markers.sort_by_key(|m| m.time_ms);
    }

    pub fn markers(&self) -> &[AudioMarker] {
        &self.markers
    }

    pub fn in_range(&self, start_ms: u64, end_ms: u64) -> Vec<&AudioMarker> {
        self.markers
            .iter()
            .filter(|m| m.time_ms >= start_ms && m.time_ms <= end_ms)
            .collect()
    }

    pub fn nearest_beat(&self, time_ms: u64, tolerance_ms: u64) -> Option<u64> {
        self.markers
            .iter()
            .filter(|m| matches!(m.kind, AudioMarkerKind::Beat | AudioMarkerKind::Downbeat))
            .map(|m| (m.time_ms, m.time_ms.abs_diff(time_ms)))
            .filter(|&(_, d)| d <= tolerance_ms)
            .min_by_key(|&(_, d)| d)
            .map(|(t, _)| t)
    }

    pub fn clear_kind(&mut self, kind: AudioMarkerKind) {
        self.markers.retain(|m| m.kind != kind);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearest_beat_and_range_query() {
        let mut tr = AudioMarkerTrack::default();
        tr.add(500, AudioMarkerKind::Beat, "b1");
        tr.add(1000, AudioMarkerKind::Downbeat, "b2");
        tr.add(1500, AudioMarkerKind::Cue, "drop");
        assert_eq!(tr.nearest_beat(980, 50), Some(1000));
        assert_eq!(tr.nearest_beat(1510, 50), None);
        assert_eq!(tr.in_range(400, 1100).len(), 2);
    }
}
