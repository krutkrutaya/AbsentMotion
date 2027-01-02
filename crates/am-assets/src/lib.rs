//! `am-assets` — font loading, effect catalog hot-reload, and asset bundle management.

pub mod archive;
pub mod audio_sfx_lib;
pub mod brushes;
pub mod compat;
pub mod effects;
pub mod font_catalog;
pub mod font_metrics;
pub mod fonts;
pub mod manager;
pub mod preset_packs;
pub mod shader_registry;
pub mod texture_pack;

pub use archive::{sanitize_bundle_path, BundleFile, BundleManifest, MAX_BUNDLE_ENTRIES};
pub use brushes::{interpolate_dabs, BrushDab, BrushPreset, BrushTip};
pub use compat::{inspect_scene_compat, CompatReport};
pub use effects::EffectCatalogWatcher;
pub use font_metrics::{layout_text, LayoutLine, TextAlign, TextLayout};
pub use fonts::{normalize_family_key, parse_google_font_ref, FontEntry, FontFormat, FontRegistry};
pub use manager::{AssetManager, AssetRecord, BundleKind};

pub mod prelude {
    pub use crate::{
        normalize_family_key, parse_google_font_ref, AssetManager, AssetRecord, BundleKind,
        EffectCatalogWatcher, FontEntry, FontFormat, FontRegistry,
    };
}
