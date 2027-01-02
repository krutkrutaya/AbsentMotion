//! Export preset definitions, bitrate estimation, and output size calculation.
//!
//! Ported conceptually from `shared/kotlin/app/absentmotion/export/Exporter.kt`.

/// Target output video/image/audio codec family.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportCodec {
    H264,
    Hevc,
    Gif,
    PngSequence,
    PcmWav,
}

/// Quality tier controlling target bitrate multiplier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ExportQuality {
    Draft,
    #[default]
    Standard,
    High,
    Master,
}

impl ExportQuality {
    /// Bits-per-pixel-per-frame multiplier used for video bitrate estimation.
    pub fn bpp(self) -> f64 {
        match self {
            Self::Draft => 0.05,
            Self::Standard => 0.10,
            Self::High => 0.16,
            Self::Master => 0.28,
        }
    }
}

/// Export encoding preset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportPreset {
    pub name: String,
    pub codec: ExportCodec,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub quality: ExportQuality,
    pub audio_bitrate_kbps: u32,
}

impl ExportPreset {
    /// 1080p 30fps H.264 preset.
    pub fn full_hd_30() -> Self {
        Self {
            name: "1080p 30fps".into(),
            codec: ExportCodec::H264,
            width: 1920,
            height: 1080,
            fps: 30,
            quality: ExportQuality::Standard,
            audio_bitrate_kbps: 192,
        }
    }

    /// 4K 60fps HEVC preset.
    pub fn uhd_60() -> Self {
        Self {
            name: "4K 60fps".into(),
            codec: ExportCodec::Hevc,
            width: 3840,
            height: 2160,
            fps: 60,
            quality: ExportQuality::High,
            audio_bitrate_kbps: 320,
        }
    }

    /// Validate preset dimensions and frame rate.
    pub fn validate(&self) -> Result<(), String> {
        if self.width == 0 || self.height == 0 || self.width > 8192 || self.height > 8192 {
            return Err("dimensions must be within 1..=8192".to_string());
        }
        if self.fps == 0 || self.fps > 240 {
            return Err("fps must be within 1..=240".to_string());
        }
        Ok(())
    }

    /// Estimate video bitrate in kilobits per second.
    pub fn video_bitrate_kbps(&self) -> u32 {
        let pixels = self.width as f64 * self.height as f64;
        let codec_factor = match self.codec {
            ExportCodec::H264 => 1.0,
            ExportCodec::Hevc => 0.65,
            ExportCodec::Gif | ExportCodec::PngSequence | ExportCodec::PcmWav => 0.0,
        };
        ((pixels * self.fps as f64 * self.quality.bpp() * codec_factor) / 1000.0)
            .round()
            .max(0.0) as u32
    }

    /// Estimate total file size in bytes for `duration_ms`.
    pub fn estimated_bytes(&self, duration_ms: u32) -> u64 {
        let secs = duration_ms as f64 / 1000.0;
        let total_kbps = self.video_bitrate_kbps() as f64 + self.audio_bitrate_kbps as f64;
        ((total_kbps * 1000.0 / 8.0) * secs).round().max(0.0) as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preset_validation_and_bitrate() {
        let hd = ExportPreset::full_hd_30();
        let uhd = ExportPreset::uhd_60();
        assert!(hd.validate().is_ok());
        assert!(uhd.validate().is_ok());
        assert!(uhd.video_bitrate_kbps() > hd.video_bitrate_kbps());
        assert!(hd.estimated_bytes(10_000) > 1_000_000);
    }
}
