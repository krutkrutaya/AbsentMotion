//! iOS 17+ VideoToolbox encoder configuration and color space tag descriptors.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IosVideoCodec {
    H264,
    Hevc,
    HevcAlpha,
    ProRes422,
    ProRes4444,
}

impl IosVideoCodec {
    pub fn fourcc(self) -> &'static str {
        match self {
            Self::H264 => "avc1",
            Self::Hevc | Self::HevcAlpha => "hvc1",
            Self::ProRes422 => "apcn",
            Self::ProRes4444 => "ap4h",
        }
    }

    pub fn supports_alpha(self) -> bool {
        matches!(self, Self::HevcAlpha | Self::ProRes4444)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IosColorPrimaries {
    Rec709,
    DisplayP3,
    Rec2020,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoToolboxConfig {
    pub codec: IosVideoCodec,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub primaries: IosColorPrimaries,
    pub average_bitrate_bps: u32,
    pub allow_frame_reordering: bool,
    pub realtime: bool,
}

impl VideoToolboxConfig {
    pub fn hd_60(codec: IosVideoCodec) -> Self {
        Self {
            codec,
            width: 1920,
            height: 1080,
            fps: 60,
            primaries: IosColorPrimaries::Rec709,
            average_bitrate_bps: 16_000_000,
            allow_frame_reordering: true,
            realtime: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fourcc_and_alpha_support() {
        assert_eq!(IosVideoCodec::ProRes4444.fourcc(), "ap4h");
        assert!(IosVideoCodec::ProRes4444.supports_alpha());
        assert!(!IosVideoCodec::H264.supports_alpha());
    }
}
