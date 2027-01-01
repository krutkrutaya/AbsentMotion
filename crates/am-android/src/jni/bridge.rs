//! Safe handle table, backend enum, and C/JNI string conversion helpers.

use std::collections::BTreeMap;
use std::ffi::CStr;
use std::os::raw::c_char;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

/// Rendering backend selector matching `NativeEngine.Backend` ordinals.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(i32)]
pub enum Backend {
    #[default]
    Graphite = 0,
    Ganesh = 1,
    Gl = 2,
}

impl Backend {
    /// Convert a Kotlin ordinal (`0`, `1`, `2`) into a [`Backend`].
    pub fn from_ordinal(ordinal: i32) -> Option<Self> {
        match ordinal {
            0 => Some(Self::Graphite),
            1 => Some(Self::Ganesh),
            2 => Some(Self::Gl),
            _ => None,
        }
    }

    /// Lowercase backend identifier used in `nativeInfo` JSON.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Graphite => "graphite",
            Self::Ganesh => "ganesh",
            Self::Gl => "gl",
        }
    }

    /// Whether this backend prefers GPU acceleration.
    pub fn uses_gpu(self) -> bool {
        !matches!(self, Self::Gl)
    }
}

/// Errors produced by the Android native bridge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AndroidError {
    InvalidHandle(u64),
    InvalidBackend(i32),
    InvalidUtf8,
    NullPointer,
    InvalidDimensions { width: u32, height: u32 },
    SceneParse(String),
    NoSceneLoaded,
    Render(String),
    Export(String),
    UnsupportedFormat(String),
}

impl std::fmt::Display for AndroidError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidHandle(h) => write!(f, "invalid engine handle: {h}"),
            Self::InvalidBackend(b) => write!(f, "invalid backend ordinal: {b}"),
            Self::InvalidUtf8 => write!(f, "invalid UTF-8 string"),
            Self::NullPointer => write!(f, "null pointer argument"),
            Self::InvalidDimensions { width, height } => {
                write!(f, "invalid dimensions: {width}x{height}")
            }
            Self::SceneParse(msg) => write!(f, "scene parse failed: {msg}"),
            Self::NoSceneLoaded => write!(f, "no scene loaded"),
            Self::Render(msg) => write!(f, "render failed: {msg}"),
            Self::Export(msg) => write!(f, "export failed: {msg}"),
            Self::UnsupportedFormat(fmt) => write!(f, "unsupported export format: {fmt}"),
        }
    }
}

impl std::error::Error for AndroidError {}

/// Thread-safe registry mapping opaque non-zero `u64` handles to engine instances.
///
/// Using opaque integer handles avoids passing raw heap pointers across the
/// JNI/C boundary and turns stale or fabricated handles into clean errors.
pub struct HandleRegistry<T> {
    next_id: AtomicU64,
    entries: Mutex<BTreeMap<u64, Arc<Mutex<T>>>>,
}

impl<T> HandleRegistry<T> {
    /// Create an empty registry. Handles start at `1`; `0` is reserved for invalid.
    pub fn new() -> Self {
        Self {
            next_id: AtomicU64::new(1),
            entries: Mutex::new(BTreeMap::new()),
        }
    }

    /// Insert a value and return its unique non-zero handle.
    pub fn insert(&self, value: T) -> u64 {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let mut map = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        map.insert(id, Arc::new(Mutex::new(value)));
        id
    }

    /// Look up a handle and return a cloned `Arc` guard handle.
    pub fn get(&self, id: u64) -> Option<Arc<Mutex<T>>> {
        if id == 0 {
            return None;
        }
        let map = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        map.get(&id).cloned()
    }

    /// Remove a handle from the registry, returning `true` if it existed.
    pub fn remove(&self, id: u64) -> bool {
        if id == 0 {
            return false;
        }
        let mut map = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        map.remove(&id).is_some()
    }

    /// Number of live handles currently stored.
    pub fn len(&self) -> usize {
        self.entries.lock().unwrap_or_else(|e| e.into_inner()).len()
    }

    /// Whether the registry contains no live handles.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl<T> Default for HandleRegistry<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// Convert a nullable NUL-terminated C string pointer into a Rust `String`.
///
/// # Safety
/// If `ptr` is non-null, it must point to a valid NUL-terminated C string that
/// remains readable for the duration of this call.
pub unsafe fn read_c_str(ptr: *const c_char) -> Result<String, AndroidError> {
    if ptr.is_null() {
        return Err(AndroidError::NullPointer);
    }
    // SAFETY: caller guarantees non-null `ptr` points to a valid NUL-terminated string.
    let cstr = unsafe { CStr::from_ptr(ptr) };
    cstr.to_str()
        .map(str::to_string)
        .map_err(|_| AndroidError::InvalidUtf8)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    #[test]
    fn backend_ordinals_roundtrip() {
        assert_eq!(Backend::from_ordinal(0), Some(Backend::Graphite));
        assert_eq!(Backend::from_ordinal(1), Some(Backend::Ganesh));
        assert_eq!(Backend::from_ordinal(2), Some(Backend::Gl));
        assert_eq!(Backend::from_ordinal(99), None);
        assert_eq!(Backend::Gl.as_str(), "gl");
    }

    #[test]
    fn handle_registry_lifecycle() {
        let reg = HandleRegistry::new();
        assert!(reg.get(0).is_none());
        let h1 = reg.insert(42i32);
        let h2 = reg.insert(99i32);
        assert_ne!(h1, 0);
        assert_ne!(h1, h2);
        assert_eq!(reg.len(), 2);
        assert_eq!(*reg.get(h1).unwrap().lock().unwrap(), 42);
        assert!(reg.remove(h1));
        assert!(!reg.remove(h1));
        assert!(reg.get(h1).is_none());
        assert_eq!(reg.len(), 1);
    }

    #[test]
    fn read_c_str_handles_null_and_valid() {
        // SAFETY: passing null is explicitly handled by `read_c_str`.
        assert_eq!(
            unsafe { read_c_str(std::ptr::null()) },
            Err(AndroidError::NullPointer)
        );
        let valid = CString::new("absentmotion").unwrap();
        // SAFETY: `valid` is alive and NUL-terminated for the duration of the call.
        assert_eq!(
            unsafe { read_c_str(valid.as_ptr()) },
            Ok("absentmotion".to_string())
        );
    }
}
