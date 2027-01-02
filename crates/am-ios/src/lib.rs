//! `am-ios` — iOS staticlib/C-ABI bridge and Metal configuration for the Swift host shell.

pub mod codec_profile;
pub mod engine;
pub mod ffi;
pub mod lifecycle;
pub mod metal;

pub use engine::IosEngine;
pub use ffi::{
    am_ios_destroy, am_ios_export, am_ios_init, am_ios_is_failed, am_ios_render_frame,
    am_ios_resize, am_ios_set_scene, am_ios_trim,
};
pub use metal::{IosBackend, IosError, MetalConfig, MetalPixelFormat};

pub mod prelude {
    pub use crate::{IosBackend, IosEngine, IosError, MetalConfig, MetalPixelFormat};
}
