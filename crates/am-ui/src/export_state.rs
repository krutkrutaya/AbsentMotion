//! Export dialog state model, presets, validation, and size estimation.
//!
//! Ported conceptually from `shared/kotlin/app/absentmotion/ui/export/ExportScreen.kt`.

/// Output format tab inside the Export dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ExportFormatTab {
    #[default]
    Mp4,
    Gif,
    Png,
    Wav,
}

impl ExportFormatTab {
    pub const ALL: [Self; 4] = [Self::Mp4, Self::Gif, Self::Png, Self::Wav];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Mp4 => "mp4",
            Self::Gif => "gif",
            Self::Png => "png",
            Self::Wav => "wav",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Mp4 => "MP4 Video",
            Self::Gif => "Animated GIF",
            Self::Png => "PNG Frame",
            Self::Wav => "WAV Audio",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "gif" => Self::Gif,
            "png" => Self::Png,
            "wav" => Self::Wav,
            _ => Self::Mp4,
        }
    }
}

/// Resolution preset selectable in the export screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResolutionOption {
    pub label: &'static str,
    pub width: u32,
    pub height: u32,
}

impl ResolutionOption {
    pub const PRESETS: [Self; 5] = [
        Self {
            label: "480p",
            width: 854,
            height: 480,
        },
        Self {
            label: "720p",
            width: 1280,
            height: 720,
        },
        Self {
            label: "1080p",
            width: 1920,
            height: 1080,
        },
        Self {
            label: "1440p",
            width: 2560,
            height: 1440,
        },
        Self {
            label: "4K",
            width: 3840,
            height: 2160,
        },
    ];
}

/// State backing the Export dialog UI.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportDialogState {
    pub format: ExportFormatTab,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub start_ms: i32,
    pub end_ms: i32,
    pub quality_pct: u8,
    pub include_audio: bool,
    pub transparent_bg: bool,
    pub busy: bool,
    pub progress: f32,
}

impl Default for ExportDialogState {
    fn default() -> Self {
        Self {
            format: ExportFormatTab::Mp4,
            width: 1920,
            height: 1080,
            fps: 30,
            start_ms: 0,
            end_ms: 10_000,
            quality_pct: 80,
            include_audio: true,
            transparent_bg: false,
            busy: false,
            progress: 0.0,
        }
    }
}

impl ExportDialogState {
    /// Validate dimensions, FPS, and timeline range.
    pub fn validate(&self) -> Result<(), String> {
        if self.width < 16 || self.height < 16 || self.width > 8192 || self.height > 8192 {
            return Err("resolution must be within 16..=8192".to_string());
        }
        if self.fps == 0 || self.fps > 120 {
            return Err("fps must be within 1..=120".to_string());
        }
        if self.end_ms <= self.start_ms && self.format != ExportFormatTab::Png {
            return Err("export end time must be greater than start time".to_string());
        }
        if self.transparent_bg && self.format == ExportFormatTab::Mp4 {
            return Err("MP4 does not support transparent background".to_string());
        }
        Ok(())
    }

    /// Estimated duration in seconds.
    pub fn duration_secs(&self) -> f64 {
        (self.end_ms - self.start_ms).max(0) as f64 / 1000.0
    }

    /// Estimated total output file size in MiB.
    pub fn estimated_mb(&self) -> f64 {
        let secs = self.duration_secs();
        let q = (self.quality_pct.clamp(10, 100) as f64) / 100.0;
        let pixels = self.width as f64 * self.height as f64;
        let bytes_per_sec = match self.format {
            ExportFormatTab::Mp4 => pixels * self.fps as f64 * (0.04 + 0.14 * q) / 8.0,
            ExportFormatTab::Gif => pixels * self.fps.min(30) as f64 * 0.25 * q,
            ExportFormatTab::Png => pixels * 0.6,
            ExportFormatTab::Wav => 48_000.0 * 2.0 * 2.0,
        };
        let audio = if self.include_audio && self.format == ExportFormatTab::Mp4 {
            24_000.0 * secs
        } else {
            0.0
        };
        let total = if self.format == ExportFormatTab::Png {
            bytes_per_sec
        } else {
            bytes_per_sec * secs + audio
        };
        total / (1024.0 * 1024.0)
    }

    /// Format a human-readable summary label for the Export button.
    pub fn summary_label(&self) -> String {
        match self.format {
            ExportFormatTab::Wav => format!(
                "WAV · {:.1}s · ~{:.1} MB",
                self.duration_secs(),
                self.estimated_mb()
            ),
            ExportFormatTab::Png => format!(
                "PNG · {}x{} · ~{:.1} MB",
                self.width,
                self.height,
                self.estimated_mb()
            ),
            other => format!(
                "{} · {}x{} @ {}fps · ~{:.1} MB",
                other.as_str().to_ascii_uppercase(),
                self.width,
                self.height,
                self.fps,
                self.estimated_mb()
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_dialog_validation_and_estimate() {
        let mut st = ExportDialogState::default();
        assert!(st.validate().is_ok());
        assert!(st.estimated_mb() > 1.0);
        assert!(st.summary_label().contains("1920x1080"));

        st.transparent_bg = true;
        assert!(st.validate().is_err());
        st.format = ExportFormatTab::Png;
        assert!(st.validate().is_ok());
    }
}
