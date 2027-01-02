//! Freeverb-style algorithmic stereo reverb (Schroeder comb + allpass network).

#[derive(Clone, Debug)]
struct CombFilter {
    buf: Vec<f32>,
    idx: usize,
    filter_store: f32,
}

impl CombFilter {
    fn new(len: usize) -> Self {
        Self {
            buf: vec![0.0; len.max(1)],
            idx: 0,
            filter_store: 0.0,
        }
    }

    fn process(&mut self, input: f32, feedback: f32, damp1: f32, damp2: f32) -> f32 {
        let out = self.buf[self.idx];
        self.filter_store = out * damp2 + self.filter_store * damp1;
        let next = input + self.filter_store * feedback;
        self.buf[self.idx] = if next.is_finite() { next } else { 0.0 };
        self.idx += 1;
        if self.idx >= self.buf.len() {
            self.idx = 0;
        }
        out
    }

    fn clear(&mut self) {
        self.buf.fill(0.0);
        self.filter_store = 0.0;
        self.idx = 0;
    }
}

#[derive(Clone, Debug)]
struct AllpassFilter {
    buf: Vec<f32>,
    idx: usize,
}

impl AllpassFilter {
    fn new(len: usize) -> Self {
        Self {
            buf: vec![0.0; len.max(1)],
            idx: 0,
        }
    }

    fn process(&mut self, input: f32) -> f32 {
        let buf_out = self.buf[self.idx];
        let out = -input + buf_out;
        let next = input + buf_out * 0.5;
        self.buf[self.idx] = if next.is_finite() { next } else { 0.0 };
        self.idx += 1;
        if self.idx >= self.buf.len() {
            self.idx = 0;
        }
        out
    }

    fn clear(&mut self) {
        self.buf.fill(0.0);
        self.idx = 0;
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReverbParams {
    pub room_size: f32,
    pub damping: f32,
    pub wet: f32,
    pub dry: f32,
    pub width: f32,
}

impl Default for ReverbParams {
    fn default() -> Self {
        Self {
            room_size: 0.55,
            damping: 0.45,
            wet: 0.25,
            dry: 0.85,
            width: 1.0,
        }
    }
}

impl ReverbParams {
    pub fn plate() -> Self {
        Self {
            room_size: 0.72,
            damping: 0.25,
            wet: 0.35,
            dry: 0.75,
            width: 1.0,
        }
    }

    pub fn hall() -> Self {
        Self {
            room_size: 0.88,
            damping: 0.35,
            wet: 0.42,
            dry: 0.65,
            width: 1.0,
        }
    }
}

const COMB_TUNINGS_44K: [usize; 4] = [1116, 1188, 1277, 1356];
const ALLPASS_TUNINGS_44K: [usize; 2] = [556, 441];
const STEREO_SPREAD_44K: usize = 23;

pub struct StereoReverb {
    combs_l: Vec<CombFilter>,
    combs_r: Vec<CombFilter>,
    allpass_l: Vec<AllpassFilter>,
    allpass_r: Vec<AllpassFilter>,
    pub params: ReverbParams,
}

impl StereoReverb {
    pub fn new(sample_rate: u32, params: ReverbParams) -> Self {
        let scale = (sample_rate.max(8000) as f32) / 44_100.0;
        let spread = ((STEREO_SPREAD_44K as f32) * scale).round() as usize;
        let combs_l = COMB_TUNINGS_44K
            .iter()
            .map(|&n| CombFilter::new(((n as f32) * scale).round() as usize))
            .collect();
        let combs_r = COMB_TUNINGS_44K
            .iter()
            .map(|&n| CombFilter::new(((n as f32) * scale).round() as usize + spread))
            .collect();
        let allpass_l = ALLPASS_TUNINGS_44K
            .iter()
            .map(|&n| AllpassFilter::new(((n as f32) * scale).round() as usize))
            .collect();
        let allpass_r = ALLPASS_TUNINGS_44K
            .iter()
            .map(|&n| AllpassFilter::new(((n as f32) * scale).round() as usize + spread))
            .collect();
        Self {
            combs_l,
            combs_r,
            allpass_l,
            allpass_r,
            params,
        }
    }

    pub fn reset(&mut self) {
        for c in &mut self.combs_l {
            c.clear();
        }
        for c in &mut self.combs_r {
            c.clear();
        }
        for a in &mut self.allpass_l {
            a.clear();
        }
        for a in &mut self.allpass_r {
            a.clear();
        }
    }

    /// Process interleaved stereo audio in-place (`[L0, R0, L1, R1, ...]`).
    pub fn process_stereo_interleaved(&mut self, buf: &mut [f32]) {
        let feedback = (self.params.room_size.clamp(0.0, 1.0) * 0.28 + 0.7).min(0.98);
        let damp1 = self.params.damping.clamp(0.0, 1.0) * 0.4;
        let damp2 = 1.0 - damp1;
        let wet = self.params.wet.clamp(0.0, 2.0);
        let dry = self.params.dry.clamp(0.0, 2.0);
        let width = self.params.width.clamp(0.0, 1.0);
        let wet1 = wet * (width * 0.5 + 0.5);
        let wet2 = wet * ((1.0 - width) * 0.5);

        for frame in buf.chunks_exact_mut(2) {
            let in_l = if frame[0].is_finite() { frame[0] } else { 0.0 };
            let in_r = if frame[1].is_finite() { frame[1] } else { 0.0 };
            let input = (in_l + in_r) * 0.015;
            let mut out_l = 0.0f32;
            let mut out_r = 0.0f32;
            for c in &mut self.combs_l {
                out_l += c.process(input, feedback, damp1, damp2);
            }
            for c in &mut self.combs_r {
                out_r += c.process(input, feedback, damp1, damp2);
            }
            for a in &mut self.allpass_l {
                out_l = a.process(out_l);
            }
            for a in &mut self.allpass_r {
                out_r = a.process(out_r);
            }
            let l = out_l * wet1 + out_r * wet2 + in_l * dry;
            let r = out_r * wet1 + out_l * wet2 + in_r * dry;
            frame[0] = if l.is_finite() {
                l.clamp(-4.0, 4.0)
            } else {
                0.0
            };
            frame[1] = if r.is_finite() {
                r.clamp(-4.0, 4.0)
            } else {
                0.0
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reverb_produces_decaying_tail_after_impulse() {
        let mut rev = StereoReverb::new(48_000, ReverbParams::hall());
        let mut buf = vec![0.0f32; 8000];
        buf[0] = 1.0;
        buf[1] = 1.0;
        rev.process_stereo_interleaved(&mut buf);
        assert!(buf.iter().all(|v| v.is_finite()));
        let tail_energy: f32 = buf[2000..].iter().map(|v| v * v).sum();
        assert!(
            tail_energy > 1e-6,
            "expected reverb tail energy, got {tail_energy}"
        );
    }

    #[test]
    fn reverb_reset_clears_state() {
        let mut rev = StereoReverb::new(44_100, ReverbParams::default());
        let mut buf = vec![1.0f32; 4000];
        rev.process_stereo_interleaved(&mut buf);
        rev.reset();
        let mut silent = vec![0.0f32; 256];
        rev.process_stereo_interleaved(&mut silent);
        assert!(silent.iter().all(|v| v.abs() < 1e-6));
    }
}
