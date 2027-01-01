//! `am-assets` — font loading, effect catalog hot-reload, and asset bundle management.

pub mod effects;
pub mod fonts;
pub mod manager;

pub use effects::EffectCatalogWatcher;
pub use fonts::{normalize_family_key, parse_google_font_ref, FontEntry, FontFormat, FontRegistry};
pub use manager::{AssetManager, AssetRecord, BundleKind};

pub mod prelude {
    pub use crate::{
        normalize_family_key, parse_google_font_ref, AssetManager, AssetRecord, BundleKind,
        EffectCatalogWatcher, FontEntry, FontFormat, FontRegistry,
    };
}
