//! Registry of built-in visual effect shaders with `foss` vs `compat` capability flags.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShaderCategory {
    Blur,
    Color,
    Distort,
    Stylize,
    Glow,
    Composite,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShaderEntry {
    pub id: &'static str,
    pub display_name: &'static str,
    pub category: ShaderCategory,
    pub compat_supported: bool,
    pub gpu_required: bool,
    pub uniform_bytes: usize,
    pub passes: u8,
}

pub const BUILTIN_SHADERS: &[ShaderEntry] = &[
    ShaderEntry {
        id: "gaussian_blur",
        display_name: "Gaussian Blur",
        category: ShaderCategory::Blur,
        compat_supported: true,
        gpu_required: false,
        uniform_bytes: 16,
        passes: 2,
    },
    ShaderEntry {
        id: "box_blur",
        display_name: "Box Blur",
        category: ShaderCategory::Blur,
        compat_supported: true,
        gpu_required: false,
        uniform_bytes: 16,
        passes: 2,
    },
    ShaderEntry {
        id: "motion_blur",
        display_name: "Directional Motion Blur",
        category: ShaderCategory::Blur,
        compat_supported: false,
        gpu_required: true,
        uniform_bytes: 32,
        passes: 1,
    },
    ShaderEntry {
        id: "glow",
        display_name: "Glow",
        category: ShaderCategory::Glow,
        compat_supported: true,
        gpu_required: false,
        uniform_bytes: 32,
        passes: 3,
    },
    ShaderEntry {
        id: "chromatic_aberration",
        display_name: "Chromatic Aberration",
        category: ShaderCategory::Distort,
        compat_supported: true,
        gpu_required: false,
        uniform_bytes: 16,
        passes: 1,
    },
    ShaderEntry {
        id: "rgb_split",
        display_name: "RGB Split",
        category: ShaderCategory::Distort,
        compat_supported: true,
        gpu_required: false,
        uniform_bytes: 16,
        passes: 1,
    },
    ShaderEntry {
        id: "color_grade",
        display_name: "Color Grade",
        category: ShaderCategory::Color,
        compat_supported: true,
        gpu_required: false,
        uniform_bytes: 48,
        passes: 1,
    },
    ShaderEntry {
        id: "lut_3d",
        display_name: "3D LUT",
        category: ShaderCategory::Color,
        compat_supported: false,
        gpu_required: true,
        uniform_bytes: 16,
        passes: 1,
    },
    ShaderEntry {
        id: "hue_shift",
        display_name: "Hue Shift",
        category: ShaderCategory::Color,
        compat_supported: true,
        gpu_required: false,
        uniform_bytes: 16,
        passes: 1,
    },
    ShaderEntry {
        id: "temperature",
        display_name: "Temperature & Tint",
        category: ShaderCategory::Color,
        compat_supported: true,
        gpu_required: false,
        uniform_bytes: 16,
        passes: 1,
    },
    ShaderEntry {
        id: "pixelate",
        display_name: "Pixelate",
        category: ShaderCategory::Stylize,
        compat_supported: true,
        gpu_required: false,
        uniform_bytes: 16,
        passes: 1,
    },
    ShaderEntry {
        id: "posterize",
        display_name: "Posterize",
        category: ShaderCategory::Stylize,
        compat_supported: true,
        gpu_required: false,
        uniform_bytes: 16,
        passes: 1,
    },
    ShaderEntry {
        id: "scanlines",
        display_name: "CRT Scanlines",
        category: ShaderCategory::Stylize,
        compat_supported: true,
        gpu_required: false,
        uniform_bytes: 16,
        passes: 1,
    },
    ShaderEntry {
        id: "vignette",
        display_name: "Vignette",
        category: ShaderCategory::Stylize,
        compat_supported: true,
        gpu_required: false,
        uniform_bytes: 16,
        passes: 1,
    },
    ShaderEntry {
        id: "sharpen",
        display_name: "Sharpen",
        category: ShaderCategory::Stylize,
        compat_supported: true,
        gpu_required: false,
        uniform_bytes: 16,
        passes: 1,
    },
    ShaderEntry {
        id: "displacement_map",
        display_name: "Displacement Map",
        category: ShaderCategory::Distort,
        compat_supported: false,
        gpu_required: true,
        uniform_bytes: 32,
        passes: 1,
    },
    ShaderEntry {
        id: "turbulent_displace",
        display_name: "Turbulent Displace",
        category: ShaderCategory::Distort,
        compat_supported: false,
        gpu_required: true,
        uniform_bytes: 32,
        passes: 1,
    },
    ShaderEntry {
        id: "threshold",
        display_name: "Threshold",
        category: ShaderCategory::Color,
        compat_supported: true,
        gpu_required: false,
        uniform_bytes: 16,
        passes: 1,
    },
    ShaderEntry {
        id: "sepia",
        display_name: "Sepia",
        category: ShaderCategory::Color,
        compat_supported: true,
        gpu_required: false,
        uniform_bytes: 16,
        passes: 1,
    },
    ShaderEntry {
        id: "invert",
        display_name: "Invert",
        category: ShaderCategory::Color,
        compat_supported: true,
        gpu_required: false,
        uniform_bytes: 16,
        passes: 1,
    },
];

pub fn find_shader(id: &str) -> Option<&'static ShaderEntry> {
    BUILTIN_SHADERS.iter().find(|s| s.id == id)
}

pub fn list_shaders_for_profile(compat_only: bool) -> Vec<&'static ShaderEntry> {
    BUILTIN_SHADERS
        .iter()
        .filter(|s| !compat_only || s.compat_supported)
        .collect()
}

pub fn search_shaders(query: &str, compat_only: bool) -> Vec<&'static ShaderEntry> {
    let q = query.trim().to_ascii_lowercase();
    BUILTIN_SHADERS
        .iter()
        .filter(|s| !compat_only || s.compat_supported)
        .filter(|s| {
            q.is_empty() || s.id.contains(&q) || s.display_name.to_ascii_lowercase().contains(&q)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compat_subset_excludes_gpu_only_shaders() {
        let all = list_shaders_for_profile(false);
        let compat = list_shaders_for_profile(true);
        assert!(compat.len() < all.len());
        assert!(compat.iter().all(|s| !s.gpu_required));
    }

    #[test]
    fn search_finds_blur_shaders() {
        let hits = search_shaders("blur", false);
        assert!(hits.len() >= 3);
    }
}
