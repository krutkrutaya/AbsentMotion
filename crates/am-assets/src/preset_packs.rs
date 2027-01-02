//! Curated canvas resolution and social-media export preset definitions.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanvasCategory {
    Vertical,
    Landscape,
    Square,
    Cinema,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanvasPreset {
    pub id: &'static str,
    pub label: &'static str,
    pub category: CanvasCategory,
    pub width: u32,
    pub height: u32,
    pub default_fps: u32,
}

pub const CANVAS_PRESETS: &[CanvasPreset] = &[
    CanvasPreset {
        id: "reels_1080",
        label: "Reels / TikTok / Shorts (1080x1920)",
        category: CanvasCategory::Vertical,
        width: 1080,
        height: 1920,
        default_fps: 60,
    },
    CanvasPreset {
        id: "vertical_4k",
        label: "Vertical 4K (2160x3840)",
        category: CanvasCategory::Vertical,
        width: 2160,
        height: 3840,
        default_fps: 60,
    },
    CanvasPreset {
        id: "hd_1080",
        label: "Full HD (1920x1080)",
        category: CanvasCategory::Landscape,
        width: 1920,
        height: 1080,
        default_fps: 60,
    },
    CanvasPreset {
        id: "uhd_4k",
        label: "4K UHD (3840x2160)",
        category: CanvasCategory::Landscape,
        width: 3840,
        height: 2160,
        default_fps: 60,
    },
    CanvasPreset {
        id: "hd_720",
        label: "HD 720p (1280x720)",
        category: CanvasCategory::Landscape,
        width: 1280,
        height: 720,
        default_fps: 30,
    },
    CanvasPreset {
        id: "square_1080",
        label: "Square (1080x1080)",
        category: CanvasCategory::Square,
        width: 1080,
        height: 1080,
        default_fps: 30,
    },
    CanvasPreset {
        id: "portrait_4_5",
        label: "Portrait 4:5 (1080x1350)",
        category: CanvasCategory::Vertical,
        width: 1080,
        height: 1350,
        default_fps: 30,
    },
    CanvasPreset {
        id: "cinema_21_9",
        label: "Ultrawide 21:9 (2560x1080)",
        category: CanvasCategory::Cinema,
        width: 2560,
        height: 1080,
        default_fps: 24,
    },
];

pub fn find_canvas_preset(id: &str) -> Option<&'static CanvasPreset> {
    CANVAS_PRESETS.iter().find(|p| p.id == id)
}

pub fn presets_by_category(cat: CanvasCategory) -> Vec<&'static CanvasPreset> {
    CANVAS_PRESETS
        .iter()
        .filter(|p| p.category == cat)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_presets_have_even_dimensions() {
        for p in CANVAS_PRESETS {
            assert_eq!(p.width % 2, 0);
            assert_eq!(p.height % 2, 0);
            assert!(p.default_fps >= 24);
        }
    }
}
