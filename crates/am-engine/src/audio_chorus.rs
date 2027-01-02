//! Modulated delay-line audio effects: chorus, flanger, and stereo ping-pong echo.

use std::f32::consts::TAU;

#[derive(Debug, Clone)]
pub struct ChorusEffect {
    delay_buf: Vec<f32>,
    write_pos: usize,
    phase: f32,
    pub sample_rate: f32,
    pub rate_hz: f32,
    pub depth_ms: f32,
    pub base_delay_ms: f32,
    pub mix: f32,
}

impl ChorusEffect {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(8_000.0);
        let max_samples = (sr * 0.1).ceil() as usize;
        Self {
            delay_buf: vec![0.0; max_samples.max(64)],
            write_pos: 0,
            phase: 0.0,
            sample_rate: sr,
            rate_hz: 1.5,
            depth_ms: 4.0,
            base_delay_ms: 15.0,
            mix: 0.5,
        }
    }

    pub fn process_buffer(&mut self, samples: &mut [f32]) {
        let buf_len = self.delay_buf.len();
        let phase_inc = self.rate_hz.clamp(0.05, 20.0) / self.sample_rate;
        let wet = self.mix.clamp(0.0, 1.0);
        let dry = 1.0 - wet;

        for s in samples {
            let x = if s.is_finite() { *s } else { 0.0 };
            self.delay_buf[self.write_pos] = x;

            let lfo = (self.phase * TAU).sin();
            self.phase = (self.phase + phase_inc).fract();

            let delay_ms = (self.base_delay_ms + lfo * self.depth_ms).clamp(0.5, 90.0);
            let delay_samples = (delay_ms * 0.001 * self.sample_rate).min((buf_len - 2) as f32);
            let read_f = (self.write_pos as f32 - delay_samples).rem_euclid(buf_len as f32);
            let i0 = read_f.floor() as usize % buf_len;
            let i1 = (i0 + 1) % buf_len;
            let frac = read_f - read_f.floor();
            let delayed = self.delay_buf[i0] + (self.delay_buf[i1] - self.delay_buf[i0]) * frac;

            *s = (x * dry + delayed * wet).clamp(-1.0, 1.0);
            self.write_pos = (self.write_pos + 1) % buf_len;
        }
    }

    pub fn reset(&mut self) {
        self.delay_buf.fill(0.0);
        self.write_pos = 0;
        self.phase = 0.0;
    }
}

/// Applies stereo ping-pong echo to interleaved stereo samples.
pub fn apply_ping_pong_delay(
    interleaved: &mut [f32],
    delay_frames: usize,
    feedback: f32,
    mix: f32,
) {
    let d = delay_frames.clamp(1, 96_000);
    let fb = feedback.clamp(0.0, 0.9);
    let wet = mix.clamp(0.0, 1.0);
    let dry = 1.0 - wet;
    let mut line_l = vec![0.0f32; d];
    let mut line_r = vec![0.0f32; d];
    let mut pos = 0usize;

    for frame in interleaved.chunks_exact_mut(2) {
        let in_l = if frame[0].is_finite() { frame[0] } else { 0.0 };
        let in_r = if frame[1].is_finite() { frame[1] } else { 0.0 };
        let dl = line_l[pos];
        let dr = line_r[pos];
        line_l[pos] = (in_l + dr * fb).clamp(-2.0, 2.0);
        line_r[pos] = (in_r + dl * fb).clamp(-2.0, 2.0);
        frame[0] = (in_l * dry + dl * wet).clamp(-1.0, 1.0);
        frame[1] = (in_r * dry + dr * wet).clamp(-1.0, 1.0);
        pos = (pos + 1) % d;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chorus_and_ping_pong_stay_bounded() {
        let mut chorus = ChorusEffect::new(48_000.0);
        let mut buf: Vec<f32> = (0..2048).map(|i| (i as f32 * 0.05).sin() * 0.8).collect();
        chorus.process_buffer(&mut buf);
        assert!(buf
            .iter()
            .all(|&s| s.is_finite() && (-1.0..=1.0).contains(&s)));
        let mut stereo = vec![0.0f32; 64];
        stereo[0] = 1.0;
        apply_ping_pong_delay(&mut stereo, 8, 0.5, 1.0);
        assert!(stereo[16].abs() > 0.5);
        assert!(stereo[33].abs() > 0.2);
    }
}
