pub mod alight;
pub mod anim_presets;
pub mod audio;
pub mod audio_theory;
pub mod base64_lite;
pub mod beat_link;
pub mod blend_math;
pub mod bone_dynamics;
pub mod camera3d;
pub mod camera_shake;
pub mod color;
pub mod color_grade;
pub mod color_harmony;
pub mod color_names;
pub mod csv_markers;
pub mod easing;
pub mod effect_params;
pub mod effects;
pub mod expressions;
pub mod face_track;
pub mod font_table;
pub mod gradient;
pub mod history;
pub mod ik_solver;
pub mod image_histogram;
pub mod json_lite;
pub mod keyframe_curve;
pub mod keying;
pub mod layers_ops;
pub mod mask_ops;
pub mod math2d;
pub mod motion_track;
pub mod nested_scene;
pub mod noise_field;
pub mod optical_flow;
pub mod path2d;
pub mod path_boolean;
pub mod path_effects;
pub mod path_flatten;
pub mod path_morph;
pub mod presets;
pub mod project_diff;
pub mod project_pack;
pub mod raster_ops;
pub mod recovery;
pub mod scene;
pub mod scene_stats;
pub mod schema_validate;
pub mod shape_gen;
pub mod spline_path;
pub mod spring_physics;
pub mod stabilize;
pub mod store;
pub mod stroke_geom;
pub mod svg_import;
pub mod svg_writer;
pub mod templates;
pub mod text_fx;
pub mod text_model;
pub mod time_remap;
pub mod timeline_math;
pub mod transform2d;
pub mod typography;
pub mod uuid_lite;
pub mod xml;

pub use alight::{
    export_alight_file, export_alight_xml, export_alight_zip, import_alight_bytes,
    import_alight_file, import_alight_xml, AlightImport,
};
pub use audio::{decode_audio, mix_scene_audio, Wav};
pub use beat_link::BeatTrack;
pub use bone_dynamics::{BoneChain, BoneNode, DynamicsParams};
pub use color::{format_color, lerp_color, parse_color};
pub use color_grade::{
    hsv_to_rgb, linear_rgb_to_oklab, linear_to_srgb, rgb_to_hsv, srgb_to_linear, GradeParams,
    Histogram, Lut3D, RgbaF,
};
pub use easing::Easing;
pub use effects::{EffectCatalog, EffectDef, EffectParam};
pub use expressions::{eval_expression, ExprContext, MAX_EXPR_DEPTH, MAX_EXPR_TOKENS};
pub use layers_ops::{set_layer_parent, shift_layer_time, split_layer_at, trim_layer};
pub use math2d::{Mat3, Mat4, Quat, Vec3};
pub use motion_track::{smooth_track, track_patch_sad, GrayFrame, TrackSample};
pub use path2d::{FillRule, Path2D, PathCmd, Point2, Rect2};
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
