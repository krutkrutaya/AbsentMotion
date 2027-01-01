//! JNI/C-ABI entrypoint declarations for `am-android`.

pub mod bridge;
pub mod engine;

use am_render::ExportFormat;
use bridge::{read_c_str, Backend, HandleRegistry};
use engine::{AndroidEngine, EngineConfig, ExportRequest, DEFAULT_MAX_PICTURE_SIZE};
use std::os::raw::c_char;
use std::sync::OnceLock;

static REGISTRY: OnceLock<HandleRegistry<AndroidEngine>> = OnceLock::new();

fn registry() -> &'static HandleRegistry<AndroidEngine> {
    REGISTRY.get_or_init(HandleRegistry::new)
}

/// Create a new engine instance and return its opaque handle (`0` on invalid backend).
#[no_mangle]
pub extern "system" fn am_android_create(backend_ordinal: i32) -> u64 {
    let Some(backend) = Backend::from_ordinal(backend_ordinal) else {
        return 0;
    };
    registry().insert(AndroidEngine::new(EngineConfig {
        backend,
        ..EngineConfig::default()
    }))
}

/// Destroy an engine instance by handle. Safe to call with `0` or an already-destroyed handle.
#[no_mangle]
pub extern "system" fn am_android_destroy(handle: u64) -> bool {
    registry().remove(handle)
}

/// Return whether the engine instance is currently in a failed state.
#[no_mangle]
pub extern "system" fn am_android_failed(handle: u64) -> bool {
    registry()
        .get(handle)
        .map(|inst| inst.lock().unwrap_or_else(|e| e.into_inner()).is_failed())
        .unwrap_or(true)
}

/// Return the maximum texture/picture edge supported by the engine.
#[no_mangle]
pub extern "system" fn am_android_max_picture_size(handle: u64) -> i32 {
    registry()
        .get(handle)
        .map(|inst| {
            inst.lock()
                .unwrap_or_else(|e| e.into_inner())
                .max_picture_size()
        })
        .unwrap_or(DEFAULT_MAX_PICTURE_SIZE)
}

/// Release cached render resources on memory pressure.
#[no_mangle]
pub extern "system" fn am_android_trim(handle: u64) {
    if let Some(inst) = registry().get(handle) {
        inst.lock().unwrap_or_else(|e| e.into_inner()).trim();
    }
}

/// Parse and install a scene XML string into the given engine handle.
///
/// # Safety
/// `xml_ptr` must be null or point to a valid NUL-terminated UTF-8 C string.
#[no_mangle]
pub unsafe extern "system" fn am_android_set_scene(handle: u64, xml_ptr: *const c_char) -> i32 {
    let Ok(xml) = (unsafe { read_c_str(xml_ptr) }) else {
        return -1;
    };
    let Some(inst) = registry().get(handle) else {
        return -2;
    };
    let mut engine = inst.lock().unwrap_or_else(|e| e.into_inner());
    if engine.set_scene_xml(&xml).is_ok() {
        0
    } else {
        -3
    }
}

/// Export a single PNG frame from `scene_xml_ptr` to `out_path_ptr`.
///
/// # Safety
/// Both string pointers must be null or valid NUL-terminated UTF-8 C strings.
#[no_mangle]
pub unsafe extern "system" fn am_android_export_png(
    handle: u64,
    scene_xml_ptr: *const c_char,
    out_path_ptr: *const c_char,
    time_ms: i32,
    width: u32,
    height: u32,
) -> bool {
    let (Ok(scene_xml), Ok(out_path)) = (unsafe { read_c_str(scene_xml_ptr) }, unsafe {
        read_c_str(out_path_ptr)
    }) else {
        return false;
    };
    let Some(inst) = registry().get(handle) else {
        return false;
    };
    let mut engine = inst.lock().unwrap_or_else(|e| e.into_inner());
    engine
        .export_png(&ExportRequest {
            scene_xml,
            out_path,
            format: ExportFormat::Png,
            width,
            height,
            time_ms,
        })
        .is_ok()
}

/// JNI-named entrypoint matching `NativeEngine.nativeCreate(backend: Int): Long`.
#[no_mangle]
pub extern "system" fn Java_app_absentmotion_engine_NativeEngine_nativeCreate(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    backend: i32,
) -> i64 {
    am_android_create(backend) as i64
}

/// JNI-named entrypoint matching `NativeEngine.nativeDestroy(engine: Long)`.
#[no_mangle]
pub extern "system" fn Java_app_absentmotion_engine_NativeEngine_nativeDestroy(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    handle: i64,
) {
    let _ = am_android_destroy(handle.max(0) as u64);
}

/// JNI-named entrypoint matching `NativeEngine.nativeFailed(engine: Long): Boolean`.
#[no_mangle]
pub extern "system" fn Java_app_absentmotion_engine_NativeEngine_nativeFailed(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    handle: i64,
) -> u8 {
    u8::from(am_android_failed(handle.max(0) as u64))
}

/// JNI-named entrypoint matching `NativeEngine.nativeMaxPictureSize(engine: Long): Int`.
#[no_mangle]
pub extern "system" fn Java_app_absentmotion_engine_NativeEngine_nativeMaxPictureSize(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    handle: i64,
) -> i32 {
    am_android_max_picture_size(handle.max(0) as u64)
}

/// JNI-named entrypoint matching `NativeEngine.nativeTrim(engine: Long)`.
#[no_mangle]
pub extern "system" fn Java_app_absentmotion_engine_NativeEngine_nativeTrim(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    handle: i64,
) {
    am_android_trim(handle.max(0) as u64);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    #[test]
    fn c_abi_lifecycle_and_null_safety() {
        assert_eq!(am_android_create(99), 0);
        let h = am_android_create(Backend::Gl as i32);
        assert_ne!(h, 0);
        assert!(!am_android_failed(h));
        assert_eq!(am_android_max_picture_size(h), DEFAULT_MAX_PICTURE_SIZE);

        // SAFETY: null pointer is handled explicitly.
        assert_eq!(unsafe { am_android_set_scene(h, std::ptr::null()) }, -1);

        let xml = CString::new(
            r##"<scene title="ABI" width="32" height="32" bgcolor="#ff000000" totalTime="500" fps="30"></scene>"##,
        )
        .unwrap();
        // SAFETY: `xml` is valid and NUL-terminated.
        assert_eq!(unsafe { am_android_set_scene(h, xml.as_ptr()) }, 0);

        am_android_trim(h);
        assert!(am_android_destroy(h));
        assert!(!am_android_destroy(h));
        assert!(am_android_failed(h));
    }
}
