//! Parser for FFmpeg `-encoders` output to detect available software & hardware codecs.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncoderInfo {
    pub name: String,
    pub is_video: bool,
    pub is_audio: bool,
    pub is_hardware: bool,
    pub description: String,
}

#[derive(Debug, Clone, Default)]
pub struct CodecCapabilities {
    pub encoders: Vec<EncoderInfo>,
}

impl CodecCapabilities {
    /// Parses text emitted by `ffmpeg -hide_banner -encoders`.
    pub fn parse_ffmpeg_encoders(stdout: &str) -> Self {
        let mut encoders = Vec::new();
        for line in stdout.lines() {
            let trimmed = line.trim();
            if trimmed.len() < 8 {
                continue;
            }
            let flags = &trimmed[..6];
            let first = flags.as_bytes()[0];
            if first != b'V' && first != b'A' {
                continue;
            }
            if flags.contains('=')
                || !flags
                    .bytes()
                    .skip(1)
                    .all(|b| b.is_ascii_alphabetic() || b == b'.')
            {
                continue;
            }
            let rest = trimmed[6..].trim();
            let mut parts = rest.splitn(2, char::is_whitespace);
            let Some(name) = parts.next().map(str::trim).filter(|s| !s.is_empty()) else {
                continue;
            };
            let description = parts.next().unwrap_or("").trim().to_string();
            let name_l = name.to_ascii_lowercase();
            let is_hardware = name_l.contains("nvenc")
                || name_l.contains("qsv")
                || name_l.contains("vaapi")
                || name_l.contains("amf")
                || name_l.contains("videotoolbox")
                || name_l.contains("mediacodec");

            encoders.push(EncoderInfo {
                name: name.to_string(),
                is_video: first == b'V',
                is_audio: first == b'A',
                is_hardware,
                description,
            });
        }
        Self { encoders }
    }

    pub fn has_encoder(&self, name: &str) -> bool {
        self.encoders.iter().any(|e| e.name == name)
    }

    pub fn preferred_h264(&self) -> Option<&str> {
        for cand in [
            "h264_nvenc",
            "h264_videotoolbox",
            "h264_qsv",
            "h264_vaapi",
            "h264_amf",
            "h264_mediacodec",
            "libx264",
        ] {
            if self.has_encoder(cand) {
                return Some(cand);
            }
        }
        None
    }

    pub fn hardware_video_encoders(&self) -> Vec<&EncoderInfo> {
        self.encoders
            .iter()
            .filter(|e| e.is_video && e.is_hardware)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ffmpeg_encoder_listing() {
        let sample = r#"
Encoders:
 V..... = Video
 A..... = Audio
 ------
 V....D libx264              libx264 H.264 / AVC / MPEG-4 AVC
 V....D h264_nvenc           NVIDIA NVENC H.264 encoder
 A....D aac                  AAC (Advanced Audio Coding)
"#;
        let caps = CodecCapabilities::parse_ffmpeg_encoders(sample);
        assert!(caps.has_encoder("libx264"));
        assert!(caps.has_encoder("h264_nvenc"));
        assert!(caps.has_encoder("aac"));
        assert_eq!(caps.preferred_h264(), Some("h264_nvenc"));
        assert_eq!(caps.hardware_video_encoders().len(), 1);
    }
}
