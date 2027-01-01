pub mod audio;
pub mod color;
pub mod easing;
pub mod effects;
pub mod scene;
pub mod store;
pub mod xml;

pub use audio::{decode_audio, mix_scene_audio, Wav};
pub use color::{format_color, lerp_color, parse_color};
pub use easing::Easing;
pub use effects::{EffectCatalog, EffectDef, EffectParam};
pub use scene::{Layer, Scene, LAYER_TAGS};
pub use store::{ProjectInfo, ProjectStore, Settings};
pub use xml::XmlNode;

pub const RUST_REWRITE_VERSION: &str = env!("CARGO_PKG_VERSION");
