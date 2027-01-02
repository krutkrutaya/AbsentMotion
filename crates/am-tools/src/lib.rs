//! `am-tools` — WASM tool sandbox metadata, video downloader argv builder, and community preset sync.

pub mod beam_tools;
pub mod community;
pub mod downloader;
pub mod generators;
pub mod lut_parser;
pub mod manifest_sign;
pub mod palette_io;
pub mod plugin_manifest;
pub mod sandbox;
pub mod wasm_runtime;

pub use beam_tools::{
    generate_beams, BeamConfig, BeamEvent, ToolParamDef, ToolParamKind, ToolParamValues,
};
pub use community::{CommunityPreset, PresetIndex};
pub use downloader::{build_yt_dlp_args, validate_url, DownloadRequest, VideoQuality};
pub use sandbox::{
    is_valid_wasm_header, Capability, SandboxLimits, ToolManifest, ToolRegistry, WASM_MAGIC_V1,
};
pub use wasm_runtime::{
    inspect_wasm_module, ExportKind, SectionId, WasmExport, WasmModuleInfo, WasmSection,
};

pub mod prelude {
    pub use crate::{
        build_yt_dlp_args, is_valid_wasm_header, CommunityPreset, DownloadRequest, PresetIndex,
        SandboxLimits, ToolManifest, ToolRegistry, VideoQuality,
    };
}
