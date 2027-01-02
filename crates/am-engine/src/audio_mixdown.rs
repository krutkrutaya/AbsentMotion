//! Multi-track audio bus mixer with solo/mute routing, soft limiting, and PCM16LE export.

use crate::audio_dsp::db_to_lin;

#[derive(Debug, Clone, PartialEq)]
pub struct AudioTrackBus {
    pub id: u64,
    pub label: String,
    pub gain_db: f32,
    /// Stereo pan in `[-1.0, 1.0]`.
    pub pan: f32,
    pub mute: bool,
    pub solo: bool,
    /// Interleaved stereo samples (`L, R, L, R, ...`).
    pub stereo_samples: Vec<f32>,
    /// Start offset in frames (1 frame = 2 interleaved samples).
    pub start_frame: usize,
}

impl AudioTrackBus {
    pub fn from_mono(id: u64, label: impl Into<String>, mono: &[f32], start_frame: usize) -> Self {
        let mut stereo = Vec::with_capacity(mono.len() * 2);
        for &s in mono {
            stereo.push(s);
            stereo.push(s);
        }
        Self {
            id,
            label: label.into(),
            gain_db: 0.0,
            pan: 0.0,
            mute: false,
            solo: false,
            stereo_samples: stereo,
            start_frame,
        }
    }
}

/// Mixes multiple stereo track buses into a single interleaved stereo buffer.
/// If any track has `solo == true`, only soloed non-muted tracks are summed.
pub fn mix_audio_buses(
    buses: &[AudioTrackBus],
    total_frames: usize,
    master_gain_db: f32,
    soft_clip: bool,
) -> Vec<f32> {
    if total_frames == 0 || buses.is_empty() {
        return vec![0.0; total_frames.saturating_mul(2)];
    }
    let any_solo = buses.iter().any(|b| b.solo);
    let master = db_to_lin(master_gain_db);
    let mut out = vec![0.0f32; total_frames.saturating_mul(2)];

    for bus in buses {
        if bus.mute || (any_solo && !bus.solo) {
            continue;
        }
        let gain = db_to_lin(bus.gain_db) * master;
        let p = if bus.pan.is_finite() {
            bus.pan.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        let angle = (p + 1.0) * 0.25 * std::f32::consts::PI;
        let lg = angle.cos() * gain;
        let rg = angle.sin() * gain;

        let frames = bus.stereo_samples.len() / 2;
        for f in 0..frames {
            let dst_f = bus.start_frame.saturating_add(f);
            if dst_f >= total_frames {
                break;
            }
            let si = f * 2;
            let di = dst_f * 2;
            let sl = bus.stereo_samples[si];
            let sr = bus.stereo_samples[si + 1];
            if sl.is_finite() {
                out[di] += sl * lg;
            }
            if sr.is_finite() {
                out[di + 1] += sr * rg;
            }
        }
    }

    for s in &mut out {
        if !s.is_finite() {
            *s = 0.0;
        } else if soft_clip {
            *s = s.tanh();
        } else {
            *s = s.clamp(-1.0, 1.0);
        }
    }
    out
}

/// Converts normalized `[-1.0, 1.0]` f32 samples into little-endian 16-bit PCM bytes.
pub fn f32_to_pcm16le(samples: &[f32]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(samples.len().saturating_mul(2));
    for &s in samples {
        let clamped = if s.is_finite() {
            s.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        let q = (clamped * 32767.0).round() as i16;
        bytes.extend_from_slice(&q.to_le_bytes());
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solo_excludes_other_tracks() {
        let a = AudioTrackBus::from_mono(1, "A", &[0.5; 4], 0);
        let mut b = AudioTrackBus::from_mono(2, "B", &[0.25; 4], 0);
        b.solo = true;
        let mixed = mix_audio_buses(&[a, b], 4, 0.0, false);
        assert!(mixed[0] > 0.1 && mixed[0] < 0.25);
        assert_eq!(f32_to_pcm16le(&mixed).len(), mixed.len() * 2);
    }
}
