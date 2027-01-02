//! Musical time utilities: MIDI/frequency conversion, tap-tempo BPM estimation, and swing math.

/// Converts a MIDI note number (`0..=127`, A4 = 69) to frequency in Hz.
pub fn midi_to_hz(note: f32) -> f32 {
    if !note.is_finite() {
        return 440.0;
    }
    440.0 * 2.0f32.powf((note.clamp(0.0, 127.0) - 69.0) / 12.0)
}

/// Converts frequency in Hz to the nearest fractional MIDI note number.
pub fn hz_to_midi(hz: f32) -> f32 {
    if !hz.is_finite() || hz <= 1.0 {
        return 0.0;
    }
    69.0 + 12.0 * (hz / 440.0).log2()
}

/// Estimates BPM from a sequence of monotonic tap timestamps in milliseconds.
pub fn estimate_bpm_from_taps(taps_ms: &[u64]) -> Option<f32> {
    if taps_ms.len() < 2 {
        return None;
    }
    let mut intervals = Vec::with_capacity(taps_ms.len() - 1);
    for pair in taps_ms.windows(2) {
        if pair[1] > pair[0] {
            let dt = (pair[1] - pair[0]) as f64;
            if (150.0..=3000.0).contains(&dt) {
                intervals.push(dt);
            }
        }
    }
    if intervals.is_empty() {
        return None;
    }
    let avg_ms: f64 = intervals.iter().sum::<f64>() / intervals.len() as f64;
    let bpm = (60_000.0 / avg_ms) as f32;
    Some(bpm.clamp(20.0, 400.0))
}

/// Applies swing groove offset (`swing` in `0.0..=1.0`, `0.5` is straight timing) to odd subdivisions.
pub fn apply_swing_ms(time_ms: f64, beat_ms: f64, swing: f32) -> f64 {
    if !time_ms.is_finite() || !beat_ms.is_finite() || beat_ms <= 1.0 {
        return time_ms;
    }
    let sub_ms = beat_ms * 0.5;
    let idx = (time_ms / sub_ms).round() as i64;
    if idx % 2 != 0 {
        let shift = (swing.clamp(0.0, 1.0) as f64 - 0.5) * sub_ms;
        time_ms + shift
    } else {
        time_ms
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn midi_a4_is_440hz() {
        assert!((midi_to_hz(69.0) - 440.0).abs() < 1e-3);
        assert!((hz_to_midi(440.0) - 69.0).abs() < 1e-3);
    }

    #[test]
    fn tap_tempo_estimates_120_bpm() {
        let taps = [0, 500, 1000, 1500, 2000];
        let bpm = estimate_bpm_from_taps(&taps).unwrap();
        assert!((bpm - 120.0).abs() < 0.1);
    }
}
