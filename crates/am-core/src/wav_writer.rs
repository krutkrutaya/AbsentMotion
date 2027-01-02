//! Zero-dependency RIFF WAVE PCM16LE encoder and header inspector.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WavHeader {
    pub sample_rate: u32,
    pub channels: u16,
    pub bits_per_sample: u16,
    pub data_bytes: u32,
}

impl WavHeader {
    pub fn duration_ms(&self) -> u64 {
        let bytes_per_frame =
            (self.channels as u64).saturating_mul((self.bits_per_sample / 8) as u64);
        if self.sample_rate == 0 || bytes_per_frame == 0 {
            return 0;
        }
        let frames = self.data_bytes as u64 / bytes_per_frame;
        (frames.saturating_mul(1000)) / self.sample_rate as u64
    }
}

/// Encodes interleaved normalized `f32` audio samples (`[-1.0, 1.0]`) to a PCM16LE WAV byte vector.
pub fn encode_wav_pcm16(
    interleaved: &[f32],
    sample_rate: u32,
    channels: u16,
) -> Result<Vec<u8>, String> {
    if sample_rate == 0 || channels == 0 {
        return Err("invalid WAV sample rate or channel count".into());
    }
    let data_len = interleaved
        .len()
        .checked_mul(2)
        .ok_or("WAV buffer overflow")?;
    let total_len = 44usize.checked_add(data_len).ok_or("WAV size overflow")?;
    let byte_rate = sample_rate
        .saturating_mul(channels as u32)
        .saturating_mul(2);
    let block_align = channels.saturating_mul(2);

    let mut out = Vec::with_capacity(total_len);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&((36 + data_len) as u32).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&block_align.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&(data_len as u32).to_le_bytes());

    for &s in interleaved {
        let v = if s.is_finite() {
            s.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        out.extend_from_slice(&((v * 32767.0).round() as i16).to_le_bytes());
    }
    Ok(out)
}

/// Parses a standard canonical 44-byte RIFF WAVE PCM header.
pub fn parse_wav_header(bytes: &[u8]) -> Result<WavHeader, String> {
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("invalid RIFF/WAVE header".into());
    }
    let channels = u16::from_le_bytes([bytes[22], bytes[23]]);
    let sample_rate = u32::from_le_bytes([bytes[24], bytes[25], bytes[26], bytes[27]]);
    let bits_per_sample = u16::from_le_bytes([bytes[34], bytes[35]]);
    let data_bytes = u32::from_le_bytes([bytes[40], bytes[41], bytes[42], bytes[43]]);
    Ok(WavHeader {
        sample_rate,
        channels,
        bits_per_sample,
        data_bytes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_pcm16_roundtrip_header() {
        let samples = vec![0.0f32; 48_000 * 2];
        let wav = encode_wav_pcm16(&samples, 48_000, 2).unwrap();
        let hdr = parse_wav_header(&wav).unwrap();
        assert_eq!(hdr.sample_rate, 48_000);
        assert_eq!(hdr.channels, 2);
        assert_eq!(hdr.duration_ms(), 1000);
    }
}
