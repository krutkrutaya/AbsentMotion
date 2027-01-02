//! `am-ai` — AI pipeline descriptors, model registry, and runtime probe (feature `compat`).

pub mod caption_align;
pub mod captions;
pub mod depth_ops;
pub mod face_blur;
pub mod models;
pub mod pipeline_runner;
pub mod pipelines;
pub mod runtime;
pub mod scene_cut;
pub mod tensor_ops;

pub use captions::{parse_srt, parse_timestamp, to_srt, to_vtt, CaptionCue};
pub use models::{is_valid_sha256_hex, ModelRegistry, ModelSpec};
pub use pipeline_runner::{plan_tiles, tile_weight, AiJobStatus, CancelToken, ImageTile};
pub use pipelines::{select_provider, AiPipeline, ExecutionProvider};
pub use runtime::{probe_runtime, AiRuntimeStatus};

pub mod prelude {
    pub use crate::{
        is_valid_sha256_hex, probe_runtime, select_provider, AiPipeline, AiRuntimeStatus,
        ExecutionProvider, ModelRegistry, ModelSpec,
    };
}
