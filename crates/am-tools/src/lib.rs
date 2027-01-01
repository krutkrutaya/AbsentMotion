//! `am-tools` — WASM tool sandbox metadata, video downloader argv builder, and community preset sync.

pub mod community;
pub mod downloader;
pub mod sandbox;

pub use community::{CommunityPreset, PresetIndex};
pub use downloader::{build_yt_dlp_args, validate_url, DownloadRequest, VideoQuality};
pub use sandbox::{
    is_valid_wasm_header, Capability, SandboxLimits, ToolManifest, ToolRegistry, WASM_MAGIC_V1,
};

pub mod prelude {
    pub use crate::{
        build_yt_dlp_args, is_valid_wasm_header, CommunityPreset, DownloadRequest, PresetIndex,
        SandboxLimits, ToolManifest, ToolRegistry, VideoQuality,
    };
}
