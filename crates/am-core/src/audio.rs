use crate::scene::Scene;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Debug, PartialEq)]
pub struct Wav {
    pub sample_rate: u32,
    pub channels: u16,
    pub samples: Vec<f32>,
}

impl Wav {
    pub fn new(sample_rate: u32, channels: u16, frames: usize) -> Self {
        Self {
            sample_rate,
            channels,
            samples: vec![0.0; frames * channels.max(1) as usize],
        }
    }

    pub fn frames(&self) -> usize {
        if self.channels == 0 {
            0
        } else {
            self.samples.len() / self.channels as usize
        }
    }

    pub fn duration_ms(&self) -> u32 {
        if self.sample_rate == 0 {
            0
        } else {
            (self.frames() as u64 * 1000 / self.sample_rate as u64) as u32
        }
    }

    pub fn peak(&self) -> f32 {
        self.samples.iter().map(|s| s.abs()).fold(0.0f32, f32::max)
    }

    pub fn read(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
            return Err("not a RIFF/WAVE file".to_string());
        }
        let mut offset = 12usize;
        let mut format = None;
        let mut data: Option<&[u8]> = None;
        while offset + 8 <= bytes.len() {
            let id = &bytes[offset..offset + 4];
            let size = u32::from_le_bytes([
                bytes[offset + 4],
                bytes[offset + 5],
                bytes[offset + 6],
                bytes[offset + 7],
            ]) as usize;
            let start = offset + 8;
            let end = start
                .checked_add(size)
                .ok_or_else(|| "wav chunk overflow".to_string())?
                .min(bytes.len());
            if id == b"fmt " && end - start >= 16 {
                let chunk = &bytes[start..end];
                let tag = u16::from_le_bytes([chunk[0], chunk[1]]);
                let channels = u16::from_le_bytes([chunk[2], chunk[3]]);
                let sample_rate = u32::from_le_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]);
                let bits = u16::from_le_bytes([chunk[14], chunk[15]]);
                format = Some((tag, channels, sample_rate, bits));
            } else if id == b"data" {
                data = Some(&bytes[start..end]);
            }
            offset = start + size + (size & 1);
        }
        let (tag, channels, sample_rate, bits) =
            format.ok_or_else(|| "wav has no fmt chunk".to_string())?;
        let data = data.ok_or_else(|| "wav has no data chunk".to_string())?;
        if channels == 0 || sample_rate == 0 {
            return Err("wav has zero channels or sample rate".to_string());
        }
        let bytes_per_sample = (bits as usize + 7) / 8;
        if bytes_per_sample == 0 {
            return Err("wav has zero bit depth".to_string());
        }
        let mut samples = Vec::with_capacity(data.len() / bytes_per_sample);
        let mut pos = 0usize;
        while pos + bytes_per_sample <= data.len() {
            let value = match (tag, bits) {
                (1, 8) => (data[pos] as f32 - 128.0) / 128.0,
                (1, 16) => i16::from_le_bytes([data[pos], data[pos + 1]]) as f32 / 32768.0,
                (1, 24) => {
                    let raw = (data[pos] as i32)
                        | ((data[pos + 1] as i32) << 8)
                        | ((data[pos + 2] as i32) << 16);
                    let signed = if raw & 0x800000 != 0 {
                        raw | !0xffffff
                    } else {
                        raw
                    };
                    signed as f32 / 8388608.0
                }
                (1, 32) => {
                    i32::from_le_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]])
                        as f32
                        / 2147483648.0
                }
                (3, 32) => {
                    f32::from_le_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]])
                }
                (tag, bits) => {
                    return Err(format!("unsupported wav format {tag} with {bits} bits"))
                }
            };
            samples.push(value.clamp(-1.0, 1.0));
            pos += bytes_per_sample;
        }
        Ok(Self {
            sample_rate,
            channels,
            samples,
        })
    }

    pub fn read_file(path: &Path) -> Result<Self, String> {
        let bytes =
            std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        Self::read(&bytes)
    }

    pub fn to_wav_bytes(&self) -> Vec<u8> {
        let channels = self.channels.max(1);
        let sample_rate = self.sample_rate.max(1);
        let data_size = self.samples.len() * 2;
        let mut out = Vec::with_capacity(44 + data_size);
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&((36 + data_size) as u32).to_le_bytes());
        out.extend_from_slice(b"WAVE");
        out.extend_from_slice(b"fmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&channels.to_le_bytes());
        out.extend_from_slice(&sample_rate.to_le_bytes());
        out.extend_from_slice(&(sample_rate * channels as u32 * 2).to_le_bytes());
        out.extend_from_slice(&(channels * 2).to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&(data_size as u32).to_le_bytes());
        for sample in &self.samples {
            let value = (sample.clamp(-1.0, 1.0) * 32767.0).round() as i16;
            out.extend_from_slice(&value.to_le_bytes());
        }
        out
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
            }
        }
        std::fs::write(path, self.to_wav_bytes())
            .map_err(|e| format!("cannot write {}: {e}", path.display()))
    }

    pub fn convert(&self, sample_rate: u32, channels: u16) -> Self {
        let sample_rate = sample_rate.max(1);
        let channels = channels.max(1);
        if self.channels == 0 || self.frames() == 0 {
            return Self {
                sample_rate,
                channels,
                samples: Vec::new(),
            };
        }
        let source_frames = self.frames();
        let duration_ms = self.duration_ms() as u64;
        let target_frames = ((duration_ms * sample_rate as u64 + 999) / 1000).max(1) as usize;
        let mut samples = vec![0.0f32; target_frames * channels as usize];
        for frame in 0..target_frames {
            let source_pos = if target_frames > 1 {
                frame as f32 * (source_frames - 1) as f32 / (target_frames - 1) as f32
            } else {
                0.0
            };
            let low = source_pos.floor() as usize;
            let high = (low + 1).min(source_frames - 1);
            let t = source_pos - low as f32;
            for out_ch in 0..channels as usize {
                let sample = if self.channels as usize == channels as usize {
                    let a = self.samples[low * self.channels as usize + out_ch];
                    let b = self.samples[high * self.channels as usize + out_ch];
                    a + (b - a) * t
                } else if self.channels == 1 {
                    let a = self.samples[low];
                    let b = self.samples[high];
                    a + (b - a) * t
                } else if channels == 1 {
                    let a = self.samples
                        [low * self.channels as usize..(low + 1) * self.channels as usize]
                        .iter()
                        .sum::<f32>()
                        / self.channels as f32;
                    let b = self.samples
                        [high * self.channels as usize..(high + 1) * self.channels as usize]
                        .iter()
                        .sum::<f32>()
                        / self.channels as f32;
                    a + (b - a) * t
                } else {
                    let ch = out_ch.min(self.channels as usize - 1);
                    let a = self.samples[low * self.channels as usize + ch];
                    let b = self.samples[high * self.channels as usize + ch];
                    a + (b - a) * t
                };
                samples[frame * channels as usize + out_ch] = sample;
            }
        }
        Self {
            sample_rate,
            channels,
            samples,
        }
    }
}

fn resolve_path(base_dir: Option<&Path>, rel: &str) -> PathBuf {
    let rel = rel.strip_prefix("file://").unwrap_or(rel);
    let path = PathBuf::from(rel);
    match base_dir {
        Some(base) if !path.is_absolute() => base.join(path),
        _ => path,
    }
}

pub fn decode_audio(path: &Path) -> Result<Wav, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    if bytes.starts_with(b"RIFF") {
        return Wav::read(&bytes);
    }
    let output = Command::new("ffmpeg")
        .args(["-v", "error", "-i"])
        .arg(path)
        .args([
            "-f",
            "f32le",
            "-acodec",
            "pcm_f32le",
            "-ac",
            "2",
            "-ar",
            "48000",
            "-",
        ])
        .output()
        .map_err(|e| format!("cannot start ffmpeg to decode {}: {e}", path.display()))?;
    if !output.status.success() {
        return Err(format!(
            "ffmpeg decode failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let mut samples = Vec::with_capacity(output.stdout.len() / 4);
    for chunk in output.stdout.chunks_exact(4) {
        samples.push(f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]) / 1.0);
    }
    Ok(Wav {
        sample_rate: 48000,
        channels: 2,
        samples,
    })
}

pub fn mix_scene_audio(
    scene: &Scene,
    base_dir: Option<&Path>,
    duration_ms: Option<u32>,
) -> Result<Wav, String> {
    let sample_rate = 48000u32;
    let channels = 2u16;
    let duration = duration_ms.unwrap_or_else(|| scene.total_time().max(1));
    let frames = (duration as usize * sample_rate as usize + 999) / 1000;
    let mut mix = Wav::new(sample_rate, channels, frames);
    for layer in scene.layers_at(0) {
        if layer.kind() != "audio" {
            continue;
        }
        let Some(src) = layer.node.get("src") else {
            continue;
        };
        let path = resolve_path(base_dir, src);
        let Ok(source) = decode_audio(&path) else {
            continue;
        };
        let source = source.convert(sample_rate, channels);
        let source_frames = source.frames();
        if source_frames == 0 {
            continue;
        }
        let start_ms = layer.start_time().max(0) as usize;
        let end_ms = layer.end_time().max(layer.start_time()) as usize;
        let layer_frames = ((end_ms.saturating_sub(start_ms)) * sample_rate as usize) / 1000;
        let start_frame = (start_ms * sample_rate as usize) / 1000;
        let looped =
            layer.node.get("loop") == Some("true") || layer.node.get("loopAudio") == Some("true");
        for i in 0..layer_frames {
            let dest_frame = start_frame + i;
            if dest_frame >= frames {
                break;
            }
            let src_frame = if looped { i % source_frames } else { i };
            if src_frame >= source_frames {
                break;
            }
            for ch in 0..channels as usize {
                mix.samples[dest_frame * channels as usize + ch] +=
                    source.samples[src_frame * channels as usize + ch];
            }
        }
    }
    Ok(mix)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Scene;

    fn tone(sample_rate: u32, channels: u16, ms: u32, hz: f32) -> Wav {
        let frames = (sample_rate as usize * ms as usize) / 1000;
        let mut wav = Wav::new(sample_rate, channels, frames);
        for i in 0..frames {
            let value = ((i as f32 * hz * std::f32::consts::TAU / sample_rate as f32).sin()) * 0.5;
            for ch in 0..channels as usize {
                wav.samples[i * channels as usize + ch] = value;
            }
        }
        wav
    }

    #[test]
    fn wav_round_trips_samples() {
        let wav = tone(8000, 1, 100, 440.0);
        let bytes = wav.to_wav_bytes();
        assert_eq!(&bytes[..4], b"RIFF");
        let restored = Wav::read(&bytes).unwrap();
        assert_eq!(restored.sample_rate, 8000);
        assert_eq!(restored.channels, 1);
        assert_eq!(restored.frames(), wav.frames());
        assert!(restored.peak() > 0.4);
        assert!((restored.samples[10] - wav.samples[10]).abs() < 0.001);
    }

    #[test]
    fn wav_converts_sample_rate_and_channels() {
        let mono = tone(8000, 1, 100, 440.0);
        let stereo = mono.convert(16000, 2);
        assert_eq!(stereo.sample_rate, 16000);
        assert_eq!(stereo.channels, 2);
        assert!((stereo.duration_ms() as i32 - 100).abs() <= 1);
        assert_eq!(stereo.samples[0], stereo.samples[1]);
        let back = stereo.convert(8000, 1);
        assert_eq!(back.channels, 1);
        assert!(back.peak() > 0.3);
    }

    #[test]
    fn scene_audio_is_mixed_into_a_timeline() {
        let dir = tempdir();
        let file = dir.join("tone.wav");
        tone(8000, 1, 100, 440.0).save(&file).unwrap();
        let xml = format!(
            r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Audio" width="100" height="100" bgcolor="#ff000000" totalTime="500" fps="30">
  <audio id="1" label="Tone" startTime="100" endTime="400" src="tone.wav" />
</scene>
"##
        );
        let scene = Scene::parse(&xml).unwrap();
        let mixed = mix_scene_audio(&scene, Some(&dir), None).unwrap();
        assert_eq!(mixed.duration_ms(), 500);
        let start_frame = 48000 * 100 / 1000;
        assert_eq!(mixed.samples[start_frame * 2], 0.0);
        let audible = mixed.samples[start_frame * 2..(start_frame + 4800) * 2]
            .iter()
            .any(|s| s.abs() > 0.05);
        assert!(audible, "audio should be mixed after 100ms");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ffmpeg_decodes_m4a_when_available() {
        if Command::new("ffmpeg").arg("-version").output().is_err() {
            eprintln!("ffmpeg not available, skipping m4a decode test");
            return;
        }
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/media/test-audio.m4a");
        if !path.is_file() {
            return;
        }
        let wav = decode_audio(&path).unwrap();
        assert_eq!(wav.sample_rate, 48000);
        assert!(wav.duration_ms() > 5000);
        assert!(wav.peak() > 0.001);
    }

    fn tempdir() -> PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("am-audio-test-{}-{id}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }
}
