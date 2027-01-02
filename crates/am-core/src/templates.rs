//! Project aspect-ratio and FPS templates matching `NewProjectSheet.kt`.

use crate::scene::Scene;

/// Preset canvas template for creating a new project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectTemplate {
    pub id: &'static str,
    pub label: &'static str,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub duration_ms: u32,
    pub bg_color: u32,
}

impl ProjectTemplate {
    /// Built-in templates mirroring AbsentMotion's project creator.
    pub const ALL: [Self; 6] = [
        Self {
            id: "yt-1080p",
            label: "16:9 Full HD",
            width: 1920,
            height: 1080,
            fps: 30,
            duration_ms: 10_000,
            bg_color: 0xFF10_131C,
        },
        Self {
            id: "yt-60",
            label: "16:9 60 FPS",
            width: 1920,
            height: 1080,
            fps: 60,
            duration_ms: 10_000,
            bg_color: 0xFF10_131C,
        },
        Self {
            id: "reels-9-16",
            label: "9:16 Vertical",
            width: 1080,
            height: 1920,
            fps: 60,
            duration_ms: 15_000,
            bg_color: 0xFF00_0000,
        },
        Self {
            id: "square-1-1",
            label: "1:1 Square",
            width: 1080,
            height: 1080,
            fps: 30,
            duration_ms: 10_000,
            bg_color: 0xFF14_161A,
        },
        Self {
            id: "portrait-4-5",
            label: "4:5 Portrait",
            width: 1080,
            height: 1350,
            fps: 30,
            duration_ms: 10_000,
            bg_color: 0xFF14_161A,
        },
        Self {
            id: "cinema-21-9",
            label: "21:9 Cinema",
            width: 2560,
            height: 1080,
            fps: 24,
            duration_ms: 10_000,
            bg_color: 0xFF00_0000,
        },
    ];

    /// Look up a built-in template by id.
    pub fn find(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.id == id)
    }

    /// Ensure an arbitrary dimension is even and clamped to `[16, 8192]` for video encoders.
    pub fn sanitize_dim(dim: u32) -> u32 {
        let clamped = dim.clamp(16, 8192);
        if clamped % 2 == 0 {
            clamped
        } else {
            clamped.saturating_add(1).min(8192)
        }
    }

    /// Instantiate a [`Scene`] from this template.
    pub fn create_scene(&self, title: &str) -> Scene {
        let name = if title.trim().is_empty() {
            self.label
        } else {
            title.trim()
        };
        Scene::new(
            name,
            Self::sanitize_dim(self.width),
            Self::sanitize_dim(self.height),
            self.fps.clamp(1, 240),
            self.duration_ms.max(100),
            self.bg_color,
        )
    }

    /// Simplified aspect ratio `(width / gcd, height / gcd)`.
    pub fn aspect_ratio(&self) -> (u32, u32) {
        let g = gcd(self.width.max(1), self.height.max(1));
        (self.width.max(1) / g, self.height.max(1) / g)
    }
}

fn gcd(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a.max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn templates_create_even_encoder_safe_scenes() {
        assert_eq!(ProjectTemplate::ALL.len(), 6);
        let tpl = ProjectTemplate::find("reels-9-16").unwrap();
        assert_eq!(tpl.aspect_ratio(), (9, 16));
        let scene = tpl.create_scene("My Reel");
        assert_eq!((scene.width(), scene.height()), (1080, 1920));
        assert_eq!(scene.fps(), 60);
        assert_eq!(ProjectTemplate::sanitize_dim(1081), 1082);
        assert_eq!(ProjectTemplate::sanitize_dim(1), 16);
    }
}
