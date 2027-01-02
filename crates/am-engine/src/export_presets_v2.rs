//! Ready-made export delivery profiles for social platforms, master mezzanine, and web GIF.

use crate::muxer_config::{ContainerFormat, MuxerConfig, PixelFormat, VideoEncoder};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeliveryPreset {
    pub id: &'static str,
    pub label: &'static str,
    pub config: MuxerConfig,
}

pub fn builtin_delivery_presets() -> Vec<DeliveryPreset> {
    vec![
        DeliveryPreset {
            id: "tiktok_1080p60",
            label: "TikTok / Reels 1080x1920 60fps",
            config: MuxerConfig {
                width: 1080,
                height: 1920,
                fps: 60,
                container: ContainerFormat::Mp4,
                encoder: VideoEncoder::LibX264,
                pixel_format: PixelFormat::Yuv420p,
                crf: Some(19),
                video_bitrate_kbps: Some(12_000),
                audio_bitrate_kbps: 192,
                include_audio: true,
                faststart: true,
            },
        },
        DeliveryPreset {
            id: "youtube_4k60",
            label: "YouTube 4K UHD 60fps",
            config: MuxerConfig {
                width: 3840,
                height: 2160,
                fps: 60,
                container: ContainerFormat::Mp4,
                encoder: VideoEncoder::LibX264,
                pixel_format: PixelFormat::Yuv420p,
                crf: Some(17),
                video_bitrate_kbps: Some(45_000),
                audio_bitrate_kbps: 320,
                include_audio: true,
                faststart: true,
            },
        },
        DeliveryPreset {
            id: "youtube_1080p60",
            label: "YouTube 1080p 60fps",
            config: MuxerConfig::default(),
        },
        DeliveryPreset {
            id: "prores_422_master",
            label: "ProRes 422 Master (MOV)",
            config: MuxerConfig {
                width: 1920,
                height: 1080,
                fps: 60,
                container: ContainerFormat::Mov,
                encoder: VideoEncoder::ProRes422,
                pixel_format: PixelFormat::Yuv422p10le,
                crf: None,
                video_bitrate_kbps: None,
                audio_bitrate_kbps: 0,
                include_audio: true,
                faststart: false,
            },
        },
        DeliveryPreset {
            id: "prores_4444_alpha",
            label: "ProRes 4444 + Alpha (MOV)",
            config: MuxerConfig {
                width: 1920,
                height: 1080,
                fps: 60,
                container: ContainerFormat::Mov,
                encoder: VideoEncoder::ProRes4444,
                pixel_format: PixelFormat::Yuva444p10le,
                crf: None,
                video_bitrate_kbps: None,
                audio_bitrate_kbps: 0,
                include_audio: true,
                faststart: false,
            },
        },
        DeliveryPreset {
            id: "webm_alpha",
            label: "WebM VP9 + Alpha",
            config: MuxerConfig {
                width: 1080,
                height: 1080,
                fps: 30,
                container: ContainerFormat::Webm,
                encoder: VideoEncoder::LibVpxVp9,
                pixel_format: PixelFormat::Rgba,
                crf: Some(24),
                video_bitrate_kbps: None,
                audio_bitrate_kbps: 128,
                include_audio: true,
                faststart: false,
            },
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_delivery_presets_pass_validation() {
        let presets = builtin_delivery_presets();
        assert!(presets.len() >= 6);
        for p in presets {
            assert!(p.config.validate().is_ok(), "failed preset {}", p.id);
        }
    }
}
