//! Stereo panning, balance, mid/side encoding/decoding, and stereo width processing.

use std::f32::consts::FRAC_PI_4;

/// Compute equal-power pan gains `(left, right)` for `pan in [-1.0, 1.0]`.
pub fn equal_power_pan_gains(pan: f32) -> (f32, f32) {
    let p = if pan.is_finite() {
        pan.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let angle = (p + 1.0) * FRAC_PI_4;
    (angle.cos(), angle.sin())
}

/// Apply equal-power panning to interleaved stereo samples in-place.
pub fn apply_stereo_balance(buf: &mut [f32], balance: f32) {
    let (lg, rg) = equal_power_pan_gains(balance);
    for frame in buf.chunks_exact_mut(2) {
        frame[0] = (frame[0] * lg * std::f32::consts::SQRT_2).clamp(-4.0, 4.0);
        frame[1] = (frame[1] * rg * std::f32::consts::SQRT_2).clamp(-4.0, 4.0);
    }
}

/// Convert mono samples into interleaved stereo with equal-power pan.
pub fn mono_to_stereo_panned(mono: &[f32], pan: f32) -> Vec<f32> {
    let (lg, rg) = equal_power_pan_gains(pan);
    let mut out = Vec::with_capacity(mono.len() * 2);
    for &s in mono {
        let v = if s.is_finite() { s } else { 0.0 };
        out.push(v * lg);
        out.push(v * rg);
    }
    out
}

/// Encode stereo `(L, R)` to mid/side `(M, S)`.
#[inline]
pub fn stereo_to_mid_side(l: f32, r: f32) -> (f32, f32) {
    ((l + r) * 0.5, (l - r) * 0.5)
}

/// Decode mid/side `(M, S)` back to stereo `(L, R)`.
#[inline]
pub fn mid_side_to_stereo(m: f32, s: f32) -> (f32, f32) {
    (m + s, m - s)
}

/// Adjust stereo width (`0.0` = mono, `1.0` = unchanged, `2.0` = wide).
pub fn apply_stereo_width(buf: &mut [f32], width: f32) {
    let w = if width.is_finite() {
        width.clamp(0.0, 2.0)
    } else {
        1.0
    };
    for frame in buf.chunks_exact_mut(2) {
        let (m, s) = stereo_to_mid_side(frame[0], frame[1]);
        let (l, r) = mid_side_to_stereo(m, s * w);
        frame[0] = if l.is_finite() { l } else { 0.0 };
        frame[1] = if r.is_finite() { r } else { 0.0 };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_power_pan_and_width_behave_correctly() {
        let (l, r) = equal_power_pan_gains(0.0);
        assert!((l * l + r * r - 1.0).abs() < 1e-5);
        assert!((l - r).abs() < 1e-5);

        let mut stereo = vec![0.8, 0.2, -0.4, 0.6];
        apply_stereo_width(&mut stereo, 0.0);
        assert!((stereo[0] - stereo[1]).abs() < 1e-5);
        assert!((stereo[2] - stereo[3]).abs() < 1e-5);
    }
}
