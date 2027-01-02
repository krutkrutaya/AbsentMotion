//! `am-android` — Android JNI/C-ABI bridge (`cdylib` + `rlib`) for `NativeEngine`.
//!
//! Keeps zero `.kt`/`.java` files in the Rust repository while exposing the
//! opaque handle registry, backend selection, lazy `HybridRenderer`, and
//! `extern "system"` entrypoints compatible with the Android shell.

pub mod codec_profile;
pub mod jni;
pub mod lifecycle;

pub use jni::bridge::{read_c_str, AndroidError, Backend, HandleRegistry};
pub use jni::engine::{
    AndroidEngine, EngineConfig, ExportRequest, DEFAULT_MAX_PICTURE_SIZE, DEFAULT_TRAIL_BUDGET_MB,
};
pub use jni::{
    am_android_create, am_android_destroy, am_android_export_png, am_android_failed,
    am_android_max_picture_size, am_android_set_scene, am_android_trim,
    Java_app_absentmotion_engine_NativeEngine_nativeCreate,
    Java_app_absentmotion_engine_NativeEngine_nativeDestroy,
    Java_app_absentmotion_engine_NativeEngine_nativeFailed,
    Java_app_absentmotion_engine_NativeEngine_nativeMaxPictureSize,
    Java_app_absentmotion_engine_NativeEngine_nativeTrim,
};

pub mod prelude {
    pub use crate::{
        AndroidEngine, AndroidError, Backend, EngineConfig, ExportRequest, HandleRegistry,
    };
}
