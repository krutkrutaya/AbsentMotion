//! Ready-to-use procedural animation expression functions (overshoot, pendulum, bounce, blink).

use std::f32::consts::TAU;

/// Inertial bounce decay oscillating after a sudden stop at `t = 0`.
pub fn inertial_bounce(time_sec: f32, amp: f32, freq_hz: f32, decay: f32) -> f32 {
    if !time_sec.is_finite() || time_sec <= 0.0 {
        return 0.0;
    }
    let f = freq_hz.clamp(0.1, 30.0);
    let d = decay.clamp(0.1, 20.0);
    let val = amp * (time_sec * f * TAU).sin() / (d * time_sec).exp();
    if val.is_finite() {
        val
    } else {
        0.0
    }
}

/// Smooth pendulum swing angle (degrees).
pub fn pendulum_deg(time_sec: f32, max_angle_deg: f32, freq_hz: f32, damping: f32) -> f32 {
    if !time_sec.is_finite() || time_sec < 0.0 {
        return 0.0;
    }
    let env = if damping > 0.0 {
        (-damping * time_sec).exp()
    } else {
        1.0
    };
    max_angle_deg * (time_sec * freq_hz.max(0.01) * TAU).cos() * env
}

/// Square-wave blink opacity (`0.0` or `1.0`) with adjustable duty cycle (`0..=1`).
pub fn blink_opacity(time_sec: f32, freq_hz: f32, duty_cycle: f32) -> f32 {
    if !time_sec.is_finite() || freq_hz <= 0.0 {
        return 1.0;
    }
    let phase = (time_sec * freq_hz).rem_euclid(1.0);
    if phase < duty_cycle.clamp(0.0, 1.0) {
        1.0
    } else {
        0.0
    }
}

/// Double-bump heartbeat pulse multiplier centered at `1.0`.
pub fn heartbeat_scale(time_sec: f32, bpm: f32, strength: f32) -> f32 {
    if !time_sec.is_finite() || bpm <= 0.0 {
        return 1.0;
    }
    let period = 60.0 / bpm.clamp(30.0, 220.0);
    let p = (time_sec / period).rem_euclid(1.0);
    let bump = |center: f32, width: f32| -> f32 {
        let d = (p - center) / width;
        (-d * d).exp()
    };
    1.0 + strength.clamp(0.0, 1.0) * (bump(0.15, 0.04) + 0.6 * bump(0.32, 0.05))
}

/// Remaps `value` from `[in_min, in_max]` into `[out_min, out_max]`, optionally clamped.
pub fn remap_range(
    value: f32,
    in_min: f32,
    in_max: f32,
    out_min: f32,
    out_max: f32,
    clamp: bool,
) -> f32 {
    let span = in_max - in_min;
    if !value.is_finite() || span.abs() <= 1e-6 {
        return out_min;
    }
    let mut t = (value - in_min) / span;
    if clamp {
        t = t.clamp(0.0, 1.0);
    }
    out_min + (out_max - out_min) * t
}

/// Periodic triangle wave in `[-1.0, 1.0]`.
pub fn triangle_wave(time_sec: f32, freq_hz: f32) -> f32 {
    let p = (time_sec * freq_hz).rem_euclid(1.0);
    1.0 - 4.0 * (p - 0.5).abs()
}

/// Exponential loop ping-pong between `0.0` and `1.0`.
pub fn ping_pong_01(time_sec: f32, period_sec: f32) -> f32 {
    if !time_sec.is_finite() || period_sec <= 1e-4 {
        return 0.0;
    }
    let p = (time_sec / period_sec).rem_euclid(2.0);
    if p <= 1.0 {
        p
    } else {
        2.0 - p
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expressions_stay_finite_and_in_expected_ranges() {
        assert!(inertial_bounce(0.1, 10.0, 4.0, 2.0).abs() > 0.0);
        assert_eq!(inertial_bounce(0.0, 10.0, 4.0, 2.0), 0.0);
        assert_eq!(blink_opacity(0.1, 1.0, 0.5), 1.0);
        assert_eq!(blink_opacity(0.7, 1.0, 0.5), 0.0);
        assert!((remap_range(5.0, 0.0, 10.0, 0.0, 100.0, true) - 50.0).abs() < 1e-4);
        assert!((ping_pong_01(1.5, 1.0) - 0.5).abs() < 1e-4);
        assert!(heartbeat_scale(0.15, 60.0, 0.2) > 1.15);
    }
}
