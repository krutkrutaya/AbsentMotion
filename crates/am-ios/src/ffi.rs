//! C/Objective-C ABI entrypoints for `am-ios`.

use crate::engine::IosEngine;
use crate::metal::{IosBackend, IosError, MetalConfig};
use am_render::ExportFormat;
use std::collections::BTreeMap;
use std::ffi::CStr;
use std::os::raw::c_char;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

struct Registry {
    next_id: AtomicU64,
    entries: Mutex<BTreeMap<u64, Arc<Mutex<IosEngine>>>>,
}

impl Registry {
    fn new() -> Self {
        Self {
            next_id: AtomicU64::new(1),
            entries: Mutex::new(BTreeMap::new()),
        }
    }

    fn insert(&self, engine: IosEngine) -> u64 {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        self.entries
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(id, Arc::new(Mutex::new(engine)));
        id
    }

    fn get(&self, id: u64) -> Option<Arc<Mutex<IosEngine>>> {
        if id == 0 {
            return None;
        }
        self.entries
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&id)
            .cloned()
    }

    fn remove(&self, id: u64) -> bool {
        if id == 0 {
            return false;
        }
        self.entries
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&id)
            .is_some()
    }
}

static REGISTRY: OnceLock<Registry> = OnceLock::new();

fn registry() -> &'static Registry {
    REGISTRY.get_or_init(Registry::new)
}

unsafe fn read_c_str(ptr: *const c_char) -> Result<String, IosError> {
    if ptr.is_null() {
        return Err(IosError::NullPointer);
    }
    // SAFETY: caller guarantees non-null `ptr` points to a valid NUL-terminated string.
    let cstr = unsafe { CStr::from_ptr(ptr) };
    cstr.to_str()
        .map(str::to_string)
        .map_err(|_| IosError::InvalidUtf8)
}

/// Initialize an iOS engine instance and return its opaque handle (`0` on invalid input).
#[no_mangle]
pub extern "C" fn am_ios_init(backend_raw: i32, width: u32, height: u32, scale_factor: f32) -> u64 {
    let Some(backend) = IosBackend::from_raw(backend_raw) else {
        return 0;
    };
    let Ok(engine) = IosEngine::new(MetalConfig {
        backend,
        width,
        height,
        scale_factor,
        ..MetalConfig::default()
    }) else {
        return 0;
    };
    registry().insert(engine)
}

/// Destroy an engine instance by handle.
#[no_mangle]
pub extern "C" fn am_ios_destroy(handle: u64) -> bool {
    registry().remove(handle)
}

/// Return whether the engine instance is currently in a failed state (or handle is invalid).
#[no_mangle]
pub extern "C" fn am_ios_is_failed(handle: u64) -> bool {
    registry()
        .get(handle)
        .map(|inst| inst.lock().unwrap_or_else(|e| e.into_inner()).is_failed())
        .unwrap_or(true)
}

/// Update drawable dimensions on rotation or window resize.
#[no_mangle]
pub extern "C" fn am_ios_resize(handle: u64, width: u32, height: u32, scale_factor: f32) -> bool {
    let Some(inst) = registry().get(handle) else {
        return false;
    };
    let ok = inst
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .resize(width, height, scale_factor)
        .is_ok();
    ok
}

/// Release cached renderer state under memory pressure.
#[no_mangle]
pub extern "C" fn am_ios_trim(handle: u64) {
    if let Some(inst) = registry().get(handle) {
        inst.lock().unwrap_or_else(|e| e.into_inner()).trim();
    }
}

/// Parse and install a scene XML string into the given engine handle.
///
/// # Safety
/// `xml_ptr` must be null or point to a valid NUL-terminated UTF-8 C string.
#[no_mangle]
pub unsafe extern "C" fn am_ios_set_scene(handle: u64, xml_ptr: *const c_char) -> i32 {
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

/// Render a single frame into a caller-provided RGBA buffer.
///
/// # Safety
/// If `out_rgba` is non-null, it must be writable for at least `out_len` bytes.
#[no_mangle]
pub unsafe extern "C" fn am_ios_render_frame(
    handle: u64,
    time_ms: i32,
    out_rgba: *mut u8,
    out_len: usize,
) -> bool {
    if out_rgba.is_null() {
        return false;
    }
    let Some(inst) = registry().get(handle) else {
        return false;
    };
    let mut engine = inst.lock().unwrap_or_else(|e| e.into_inner());
    let Ok(frame) = engine.render_frame(time_ms, None) else {
        return false;
    };
    if frame.rgba.len() > out_len {
        return false;
    }
    // SAFETY: `out_rgba` is non-null and caller guarantees `out_len` writable bytes.
    unsafe {
        std::ptr::copy_nonoverlapping(frame.rgba.as_ptr(), out_rgba, frame.rgba.len());
    }
    true
}

/// Export a single PNG frame from `scene_xml_ptr` to `out_path_ptr`.
///
/// # Safety
/// Both string pointers must be null or valid NUL-terminated UTF-8 C strings.
#[no_mangle]
pub unsafe extern "C" fn am_ios_export(
    handle: u64,
    scene_xml_ptr: *const c_char,
    out_path_ptr: *const c_char,
    time_ms: i32,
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
        .export_png(&scene_xml, Path::new(&out_path), time_ms, ExportFormat::Png)
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    #[test]
    fn c_abi_lifecycle_and_render_buffer() {
        assert_eq!(am_ios_init(99, 32, 32, 1.0), 0);
        assert_eq!(am_ios_init(1, 0, 32, 1.0), 0);

        let h = am_ios_init(IosBackend::Software as i32, 16, 16, 2.0);
        assert_ne!(h, 0);
        assert!(!am_ios_is_failed(h));

        let xml = CString::new(
            r##"<scene title="IosABI" width="16" height="16" bgcolor="#ff112233" totalTime="500" fps="30"></scene>"##,
        )
        .unwrap();
        // SAFETY: `xml` is valid and NUL-terminated.
        assert_eq!(unsafe { am_ios_set_scene(h, xml.as_ptr()) }, 0);

        let mut buf = vec![0u8; 16 * 16 * 4];
        // SAFETY: `buf` is allocated for `buf.len()` bytes.
        assert!(unsafe { am_ios_render_frame(h, 0, buf.as_mut_ptr(), buf.len()) });
        // Too-small buffer must fail cleanly.
        assert!(!unsafe { am_ios_render_frame(h, 0, buf.as_mut_ptr(), 4) });

        assert!(am_ios_resize(h, 8, 8, 1.0));
        am_ios_trim(h);
        assert!(am_ios_destroy(h));
        assert!(am_ios_is_failed(h));
    }
}
