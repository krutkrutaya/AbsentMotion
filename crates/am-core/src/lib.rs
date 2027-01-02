pub mod alight;
pub mod audio;
pub mod beat_link;
pub mod bone_dynamics;
pub mod color;
pub mod easing;
pub mod effects;
pub mod layers_ops;
pub mod motion_track;
pub mod presets;
pub mod recovery;
pub mod scene;
pub mod stabilize;
pub mod store;
pub mod svg_import;
pub mod templates;
pub mod xml;

pub use alight::{
    export_alight_file, export_alight_xml, export_alight_zip, import_alight_bytes,
    import_alight_file, import_alight_xml, AlightImport,
};
pub use audio::{decode_audio, mix_scene_audio, Wav};
pub use beat_link::BeatTrack;
pub use bone_dynamics::{BoneChain, BoneNode, DynamicsParams};
pub use color::{format_color, lerp_color, parse_color};
pub use easing::Easing;
pub use effects::{EffectCatalog, EffectDef, EffectParam};
pub use layers_ops::{set_layer_parent, shift_layer_time, split_layer_at, trim_layer};
pub use motion_track::{smooth_track, track_patch_sad, GrayFrame, TrackSample};
pub use presets::{PresetItem, PresetKind, PresetLibrary};
pub use recovery::{CheckpointInfo, RecoveryManager};
pub use scene::{Layer, Scene, LAYER_TAGS};
pub use stabilize::{
    compute_stabilization, required_crop_zoom, CameraTransform, StabilizationOffset,
};
pub use store::{ProjectInfo, ProjectStore, Settings};
pub use svg_import::{import_svg, SvgImportReport, SvgImportResult, MAX_SVG_LAYERS};
pub use templates::ProjectTemplate;
pub use xml::XmlNode;

pub const RUST_REWRITE_VERSION: &str = env!("CARGO_PKG_VERSION");
