//! Timeline keyframe batch operations: reverse, time-scale, quantize, and stagger.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimedKey {
    pub time_ms: i32,
    pub value: f32,
}

/// Reverses keyframe values in place while keeping timestamps identical.
pub fn reverse_keyframe_values(keys: &mut [TimedKey]) {
    let n = keys.len();
    for i in 0..n / 2 {
        let j = n - 1 - i;
        let tmp = keys[i].value;
        keys[i].value = keys[j].value;
        keys[j].value = tmp;
    }
}

/// Scales keyframe timestamps around `anchor_ms` by `factor` (e.g. `2.0` doubles duration).
pub fn scale_keyframe_times(keys: &mut [TimedKey], anchor_ms: i32, factor: f32) {
    if !factor.is_finite() || factor <= 0.01 {
        return;
    }
    let f = factor.clamp(0.01, 100.0) as f64;
    for k in keys.iter_mut() {
        let delta = (k.time_ms as f64 - anchor_ms as f64) * f;
        k.time_ms = (anchor_ms as f64 + delta)
            .round()
            .clamp(0.0, i32::MAX as f64) as i32;
    }
    keys.sort_by_key(|k| k.time_ms);
}

/// Quantizes keyframe timestamps to the nearest frame boundary at `fps`.
pub fn quantize_keyframes_to_fps(keys: &mut [TimedKey], fps: u32) {
    let safe_fps = fps.max(1) as f64;
    let frame_ms = 1000.0 / safe_fps;
    for k in keys.iter_mut() {
        let snapped = ((k.time_ms as f64 / frame_ms).round() * frame_ms).round();
        k.time_ms = snapped.clamp(0.0, i32::MAX as f64) as i32;
    }
    keys.sort_by_key(|k| k.time_ms);
}

/// Computes staggered start offsets for `count` layers separated by `step_ms`.
pub fn compute_stagger_offsets(count: usize, step_ms: i32, reverse: bool) -> Vec<i32> {
    let capped = count.min(4_096);
    (0..capped)
        .map(|i| {
            let idx = if reverse { capped - 1 - i } else { i };
            (idx as i32).saturating_mul(step_ms)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reverse_scale_and_stagger() {
        let mut keys = vec![
            TimedKey {
                time_ms: 0,
                value: 1.0,
            },
            TimedKey {
                time_ms: 500,
                value: 2.0,
            },
            TimedKey {
                time_ms: 1000,
                value: 3.0,
            },
        ];
        reverse_keyframe_values(&mut keys);
        assert_eq!(keys[0].value, 3.0);
        assert_eq!(keys[2].value, 1.0);
        scale_keyframe_times(&mut keys, 0, 2.0);
        assert_eq!(keys[2].time_ms, 2000);
        assert_eq!(compute_stagger_offsets(3, 100, false), vec![0, 100, 200]);
        assert_eq!(compute_stagger_offsets(3, 100, true), vec![200, 100, 0]);
    }
}
