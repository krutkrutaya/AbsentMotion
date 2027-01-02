//! Export preset selector cards and bitrate/size estimation for the export dialog UI.

#[derive(Clone, Debug, PartialEq)]
pub struct UiExportPreset {
    pub id: String,
    pub label: String,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub video_bitrate_kbps: u32,
    pub audio_bitrate_kbps: u32,
    pub container: String,
}

impl UiExportPreset {
    /// Estimate output file size in MiB for the given duration.
    pub fn estimate_size_mib(&self, duration_ms: u64) -> f64 {
        let secs = duration_ms as f64 / 1000.0;
        let total_kbps = self.video_bitrate_kbps as f64 + self.audio_bitrate_kbps as f64;
        (total_kbps * secs) / 8.0 / 1024.0
    }

    pub fn aspect_label(&self) -> &'static str {
        if self.width == 0 || self.height == 0 {
            return "custom";
        }
        let ratio = self.width as f32 / self.height as f32;
        if (ratio - 16.0 / 9.0).abs() < 0.05 {
            "16:9"
        } else if (ratio - 9.0 / 16.0).abs() < 0.05 {
            "9:16"
        } else if (ratio - 1.0).abs() < 0.05 {
            "1:1"
        } else if (ratio - 4.0 / 5.0).abs() < 0.05 {
            "4:5"
        } else {
            "custom"
        }
    }
}

pub fn builtin_export_presets() -> Vec<UiExportPreset> {
    vec![
        UiExportPreset {
            id: "yt_1080p60".into(),
            label: "YouTube 1080p60".into(),
            width: 1920,
            height: 1080,
            fps: 60,
            video_bitrate_kbps: 12_000,
            audio_bitrate_kbps: 192,
            container: "mp4".into(),
        },
        UiExportPreset {
            id: "yt_4k30".into(),
            label: "YouTube 4K30".into(),
            width: 3840,
            height: 2160,
            fps: 30,
            video_bitrate_kbps: 35_000,
            audio_bitrate_kbps: 256,
            container: "mp4".into(),
        },
        UiExportPreset {
            id: "reels_1080p60".into(),
            label: "Reels / TikTok 9:16".into(),
            width: 1080,
            height: 1920,
            fps: 60,
            video_bitrate_kbps: 10_000,
            audio_bitrate_kbps: 160,
            container: "mp4".into(),
        },
        UiExportPreset {
            id: "square_1080".into(),
            label: "Square 1:1".into(),
            width: 1080,
            height: 1080,
            fps: 30,
            video_bitrate_kbps: 8_000,
            audio_bitrate_kbps: 128,
            container: "mp4".into(),
        },
        UiExportPreset {
            id: "gif_preview".into(),
            label: "GIF Preview".into(),
            width: 640,
            height: 360,
            fps: 15,
            video_bitrate_kbps: 4_000,
            audio_bitrate_kbps: 0,
            container: "gif".into(),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estimates_file_size_and_aspect_labels() {
        let presets = builtin_export_presets();
        let yt = &presets[0];
        assert_eq!(yt.aspect_label(), "16:9");
        let mb = yt.estimate_size_mib(10_000);
        assert!(mb > 14.0 && mb < 16.0);
        assert_eq!(presets[2].aspect_label(), "9:16");
        assert_eq!(presets[3].aspect_label(), "1:1");
    }
}
