//! Video/audio muxer configuration, hardware encoder profiles, and safe FFmpeg argv builder.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContainerFormat {
    Mp4,
    Mkv,
    Mov,
    Webm,
    Gif,
    PngSequence,
}

impl ContainerFormat {
    pub fn extension(&self) -> &'static str {
        match self {
            Self::Mp4 => "mp4",
            Self::Mkv => "mkv",
            Self::Mov => "mov",
            Self::Webm => "webm",
            Self::Gif => "gif",
            Self::PngSequence => "png",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoEncoder {
    LibX264,
    LibX265,
    LibSvtAv1,
    LibVpxVp9,
    ProRes422,
    ProRes4444,
    H264Nvenc,
    HevcNvenc,
    H264VideoToolbox,
    HevcVideoToolbox,
    H264MediaCodec,
    Gif,
    Png,
}

impl VideoEncoder {
    pub fn ffmpeg_name(&self) -> &'static str {
        match self {
            Self::LibX264 => "libx264",
            Self::LibX265 => "libx265",
            Self::LibSvtAv1 => "libsvtav1",
            Self::LibVpxVp9 => "libvpx-vp9",
            Self::ProRes422 | Self::ProRes4444 => "prores_ks",
            Self::H264Nvenc => "h264_nvenc",
            Self::HevcNvenc => "hevc_nvenc",
            Self::H264VideoToolbox => "h264_videotoolbox",
            Self::HevcVideoToolbox => "hevc_videotoolbox",
            Self::H264MediaCodec => "h264_mediacodec",
            Self::Gif => "gif",
            Self::Png => "png",
        }
    }

    pub fn supports_alpha(&self) -> bool {
        matches!(
            self,
            Self::ProRes4444 | Self::LibVpxVp9 | Self::Png | Self::Gif
        )
    }

    pub fn is_hardware(&self) -> bool {
        matches!(
            self,
            Self::H264Nvenc
                | Self::HevcNvenc
                | Self::H264VideoToolbox
                | Self::HevcVideoToolbox
                | Self::H264MediaCodec
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PixelFormat {
    Yuv420p,
    Yuv420p10le,
    Yuv422p10le,
    Yuva444p10le,
    Rgba,
}

impl PixelFormat {
    pub fn ffmpeg_name(&self) -> &'static str {
        match self {
            Self::Yuv420p => "yuv420p",
            Self::Yuv420p10le => "yuv420p10le",
            Self::Yuv422p10le => "yuv422p10le",
            Self::Yuva444p10le => "yuva444p10le",
            Self::Rgba => "rgba",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MuxerConfig {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub container: ContainerFormat,
    pub encoder: VideoEncoder,
    pub pixel_format: PixelFormat,
    pub crf: Option<u8>,
    pub video_bitrate_kbps: Option<u32>,
    pub audio_bitrate_kbps: u32,
    pub include_audio: bool,
    pub faststart: bool,
}

impl Default for MuxerConfig {
    fn default() -> Self {
        Self {
            width: 1920,
            height: 1080,
            fps: 60,
            container: ContainerFormat::Mp4,
            encoder: VideoEncoder::LibX264,
            pixel_format: PixelFormat::Yuv420p,
            crf: Some(18),
            video_bitrate_kbps: None,
            audio_bitrate_kbps: 192,
            include_audio: true,
            faststart: true,
        }
    }
}

impl MuxerConfig {
    /// Validates dimensions, FPS, and container/codec compatibility.
    pub fn validate(&self) -> Result<(), String> {
        if self.width < 16 || self.height < 16 || self.width > 16384 || self.height > 16384 {
            return Err(format!(
                "invalid output dimensions {}x{}",
                self.width, self.height
            ));
        }
        if self.fps == 0 || self.fps > 240 {
            return Err(format!("invalid fps {}", self.fps));
        }
        if matches!(
            self.pixel_format,
            PixelFormat::Yuv420p | PixelFormat::Yuv420p10le
        ) && (self.width % 2 != 0 || self.height % 2 != 0)
        {
            return Err("YUV420 formats require even width and height".to_string());
        }
        if self.container == ContainerFormat::Mp4
            && matches!(
                self.encoder,
                VideoEncoder::LibVpxVp9 | VideoEncoder::ProRes422 | VideoEncoder::ProRes4444
            )
        {
            return Err(format!(
                "encoder {} is not compatible with mp4 container",
                self.encoder.ffmpeg_name()
            ));
        }
        Ok(())
    }

    /// Estimates output file size in MiB for a given duration in seconds.
    pub fn estimate_size_mib(&self, duration_secs: f64) -> f64 {
        if !duration_secs.is_finite() || duration_secs <= 0.0 {
            return 0.0;
        }
        let v_kbps = self
            .video_bitrate_kbps
            .unwrap_or_else(|| suggested_bitrate_kbps(self.width, self.height, self.fps));
        let a_kbps = if self.include_audio
            && !matches!(
                self.container,
                ContainerFormat::Gif | ContainerFormat::PngSequence
            ) {
            self.audio_bitrate_kbps
        } else {
            0
        };
        let total_bits = (v_kbps as f64 + a_kbps as f64) * 1000.0 * duration_secs;
        total_bits / 8.0 / (1024.0 * 1024.0)
    }

    /// Builds FFmpeg CLI arguments reading raw RGBA frames from stdin.
    pub fn build_ffmpeg_args(&self, output_path: &str, audio_path: Option<&str>) -> Vec<String> {
        let mut args = vec![
            "-y".into(),
            "-f".into(),
            "rawvideo".into(),
            "-pix_fmt".into(),
            "rgba".into(),
            "-s".into(),
            format!("{}x{}", self.width, self.height),
            "-r".into(),
            self.fps.to_string(),
            "-i".into(),
            "-".into(),
        ];
        if let Some(audio) = audio_path.filter(|_| self.include_audio) {
            args.push("-i".into());
            args.push(audio.to_string());
        }
        args.push("-c:v".into());
        args.push(self.encoder.ffmpeg_name().into());
        args.push("-pix_fmt".into());
        args.push(self.pixel_format.ffmpeg_name().into());

        if matches!(self.encoder, VideoEncoder::ProRes422) {
            args.push("-profile:v".into());
            args.push("2".into());
        } else if matches!(self.encoder, VideoEncoder::ProRes4444) {
            args.push("-profile:v".into());
            args.push("4".into());
        }

        if let Some(crf) = self.crf {
            if !self.encoder.is_hardware()
                && !matches!(
                    self.encoder,
                    VideoEncoder::ProRes422
                        | VideoEncoder::ProRes4444
                        | VideoEncoder::Gif
                        | VideoEncoder::Png
                )
            {
                args.push("-crf".into());
                args.push(crf.min(51).to_string());
            }
        }
        if let Some(br) = self.video_bitrate_kbps {
            args.push("-b:v".into());
            args.push(format!("{br}k"));
        }
        if self.include_audio && audio_path.is_some() {
            let acodec = match self.container {
                ContainerFormat::Webm => "libopus",
                ContainerFormat::Mov => "pcm_s16le",
                _ => "aac",
            };
            args.push("-c:a".into());
            args.push(acodec.into());
            if acodec != "pcm_s16le" {
                args.push("-b:a".into());
                args.push(format!("{}k", self.audio_bitrate_kbps));
            }
            args.push("-shortest".into());
        }
        if self.faststart && self.container == ContainerFormat::Mp4 {
            args.push("-movflags".into());
            args.push("+faststart".into());
        }
        args.push(output_path.to_string());
        args
    }
}

/// Returns a balanced H.264 target bitrate heuristic in kbps.
pub fn suggested_bitrate_kbps(width: u32, height: u32, fps: u32) -> u32 {
    let pixels = (width as f64) * (height as f64);
    let bpp = 0.08;
    let bps = pixels * (fps.max(1) as f64) * bpp;
    ((bps / 1000.0).round() as u32).clamp(500, 120_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_even_dims_and_container_compat() {
        let mut cfg = MuxerConfig::default();
        assert!(cfg.validate().is_ok());
        cfg.width = 1921;
        assert!(cfg.validate().is_err());
        cfg.width = 1920;
        cfg.encoder = VideoEncoder::ProRes422;
        assert!(cfg.validate().is_err());
        cfg.container = ContainerFormat::Mov;
        assert!(cfg.validate().is_ok());
    }

    #[test]
    fn builds_ffmpeg_args_with_faststart() {
        let cfg = MuxerConfig::default();
        let args = cfg.build_ffmpeg_args("out.mp4", Some("audio.wav"));
        assert!(args.contains(&"libx264".to_string()));
        assert!(args.contains(&"+faststart".to_string()));
        assert_eq!(args.last().map(String::as_str), Some("out.mp4"));
    }
}
