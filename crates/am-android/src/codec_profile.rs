//! Android MediaCodec encoder profile and capability selection (`foss` API 33+ vs `compat` API 26+).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AndroidVideoCodec {
    H264,
    Hevc,
    Av1,
    Vp9,
}

impl AndroidVideoCodec {
    pub fn mime_type(self) -> &'static str {
        match self {
            Self::H264 => "video/avc",
            Self::Hevc => "video/hevc",
            Self::Av1 => "video/av01",
            Self::Vp9 => "video/x-vnd.on2.vp9",
        }
    }

    pub fn supported_on(self, api_level: u32, compat_flavor: bool) -> bool {
        match self {
            Self::H264 => true,
            Self::Hevc => api_level >= 26,
            Self::Vp9 => api_level >= 26,
            Self::Av1 => !compat_flavor && api_level >= 34,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaCodecConfig {
    pub codec: AndroidVideoCodec,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub bitrate_bps: u32,
    pub i_frame_interval_sec: u32,
    pub color_format_surface: bool,
}

impl MediaCodecConfig {
    pub fn pick_default(
        width: u32,
        height: u32,
        fps: u32,
        api_level: u32,
        compat_flavor: bool,
    ) -> Self {
        let max_dim = if compat_flavor || api_level < 33 {
            1920
        } else {
            3840
        };
        let safe_w = width.clamp(16, max_dim) & !1;
        let safe_h = height.clamp(16, max_dim) & !1;
        let safe_fps = fps.clamp(1, if compat_flavor { 30 } else { 60 });
        let bitrate_bps = ((safe_w as u64) * (safe_h as u64) * (safe_fps as u64) * 8 / 100)
            .clamp(500_000, 80_000_000) as u32;
        Self {
            codec: AndroidVideoCodec::H264,
            width: safe_w,
            height: safe_h,
            fps: safe_fps,
            bitrate_bps,
            i_frame_interval_sec: 2,
            color_format_surface: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn av1_requires_foss_api34() {
        assert!(!AndroidVideoCodec::Av1.supported_on(26, true));
        assert!(!AndroidVideoCodec::Av1.supported_on(33, false));
        assert!(AndroidVideoCodec::Av1.supported_on(34, false));
    }

    #[test]
    fn compat_clamps_dimensions_and_fps() {
        let cfg = MediaCodecConfig::pick_default(3840, 2160, 60, 26, true);
        assert_eq!(cfg.width, 1920);
        assert_eq!(cfg.fps, 30);
    }
}
