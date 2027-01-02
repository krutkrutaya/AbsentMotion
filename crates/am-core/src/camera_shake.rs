//! Procedural handheld camera shake, earthquake impulse, and rotational sway synthesis.

use crate::noise_field::gradient_noise_2d;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShakeParams {
    pub freq_hz: f32,
    pub amp_x_px: f32,
    pub amp_y_px: f32,
    pub amp_rot_deg: f32,
    pub amp_zoom: f32,
    pub decay_per_sec: f32,
    pub octaves: u8,
    pub seed: u32,
}

impl Default for ShakeParams {
    fn default() -> Self {
        Self {
            freq_hz: 6.0,
            amp_x_px: 14.0,
            amp_y_px: 10.0,
            amp_rot_deg: 1.5,
            amp_zoom: 0.02,
            decay_per_sec: 0.0,
            octaves: 2,
            seed: 1337,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ShakeOffset {
    pub dx: f32,
    pub dy: f32,
    pub rot_deg: f32,
    pub zoom_delta: f32,
}

impl ShakeParams {
    pub fn sample(&self, time_sec: f32) -> ShakeOffset {
        if !time_sec.is_finite() || time_sec < 0.0 {
            return ShakeOffset::default();
        }
        let env = if self.decay_per_sec.is_finite() && self.decay_per_sec > 0.0 {
            (-self.decay_per_sec * time_sec).exp()
        } else {
            1.0
        };
        let f = self.freq_hz.clamp(0.1, 60.0);
        let t = time_sec * f;
        let oct = self.octaves.clamp(1, 4);

        let nx = layered_noise(t, 0.37, oct, self.seed);
        let ny = layered_noise(t, 7.13, oct, self.seed.wrapping_add(11));
        let nr = layered_noise(t, 19.7, oct, self.seed.wrapping_add(23));
        let nz = layered_noise(t, 31.1, oct, self.seed.wrapping_add(37));

        ShakeOffset {
            dx: nx * self.amp_x_px * env,
            dy: ny * self.amp_y_px * env,
            rot_deg: nr * self.amp_rot_deg * env,
            zoom_delta: nz * self.amp_zoom * env,
        }
    }
}

fn layered_noise(x: f32, y: f32, octaves: u8, seed: u32) -> f32 {
    let mut sum = 0.0f32;
    let mut norm = 0.0f32;
    let mut amp = 1.0f32;
    let mut freq = 1.0f32;
    for i in 0..octaves {
        sum += gradient_noise_2d(x * freq, y, seed.wrapping_add(i as u32 * 53)) * amp;
        norm += amp;
        amp *= 0.5;
        freq *= 2.0;
    }
    if norm > 1e-6 {
        sum / norm
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shake_decays_over_time() {
        let p = ShakeParams {
            decay_per_sec: 2.0,
            ..ShakeParams::default()
        };
        let early = p.sample(0.1);
        let late = p.sample(5.0);
        assert!(early.dx.is_finite() && late.dx.is_finite());
        assert!(late.dx.abs() < 0.1);
    }
}
