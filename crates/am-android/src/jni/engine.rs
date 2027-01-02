//! Android engine instance mirroring `NativeEngine.kt` operations.

use crate::jni::bridge::{AndroidError, Backend};
use am_core::Scene;
use am_render::{ExportFormat, FrameBuffer, HybridRenderer};
use std::path::Path;

/// Default maximum picture dimension advertised to the Android shell (`foss` full profile).
pub const DEFAULT_MAX_PICTURE_SIZE: i32 = 4096;

/// Reduced maximum picture dimension used on `compat` (Android 8.0+ / API 26+).
pub const COMPAT_MAX_PICTURE_SIZE: i32 = 2048;

/// Default per-layer video trail memory budget (MiB) for `foss`.
pub const DEFAULT_TRAIL_BUDGET_MB: i32 = 64;

/// Reduced per-layer video trail memory budget (MiB) for `compat`.
pub const COMPAT_TRAIL_BUDGET_MB: i32 = 32;

/// Returns `true` when compiled with the reduced Android 8.0+ `compat` feature set.
pub const fn is_compat_profile() -> bool {
    cfg!(feature = "compat")
}

/// Configuration used when creating an [`AndroidEngine`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EngineConfig {
    pub backend: Backend,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            backend: Backend::Graphite,
            width: 1920,
            height: 1080,
            fps: 30,
        }
    }
}

/// Request to export a frame or scene from the Android shell.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportRequest {
    pub scene_xml: String,
    pub out_path: String,
    pub format: ExportFormat,
    pub width: u32,
    pub height: u32,
    pub time_ms: i32,
}

/// Stateful native engine backing one `NativeEngine` instance on Android.
pub struct AndroidEngine {
    config: EngineConfig,
    renderer: Option<HybridRenderer>,
    scene: Option<Scene>,
    camera_view: bool,
    accurate_blur: bool,
    trail_budget_mb: i32,
    failed: bool,
    last_error: Option<String>,
}

impl std::fmt::Debug for AndroidEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AndroidEngine")
            .field("config", &self.config)
            .field("has_scene", &self.scene.is_some())
            .field("has_renderer", &self.renderer.is_some())
            .field("camera_view", &self.camera_view)
            .field("accurate_blur", &self.accurate_blur)
            .field("trail_budget_mb", &self.trail_budget_mb)
            .field("failed", &self.failed)
            .finish()
    }
}

impl AndroidEngine {
    /// Construct a new engine instance with lazy renderer initialization.
    pub fn new(config: EngineConfig) -> Self {
        Self {
            config,
            renderer: None,
            scene: None,
            camera_view: false,
            accurate_blur: false,
            trail_budget_mb: if is_compat_profile() {
                COMPAT_TRAIL_BUDGET_MB
            } else {
                DEFAULT_TRAIL_BUDGET_MB
            },
            failed: false,
            last_error: None,
        }
    }

    /// Current engine configuration.
    pub fn config(&self) -> EngineConfig {
        self.config
    }

    /// Returns `true` if the last fatal operation left the engine in a failed state.
    pub fn is_failed(&self) -> bool {
        self.failed
    }

    /// Last recorded error message, if any.
    pub fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }

    /// Return the JSON metadata string expected by `NativeEngine.info`.
    pub fn info_json(&self) -> String {
        format!(
            r#"{{"backend":"{}","displayTiming":false,"version":"{}","compat":{},"minSdk":{},"maxPictureSize":{},"trailBudgetMb":{},"hasScene":{}}}"#,
            self.config.backend.as_str(),
            env!("CARGO_PKG_VERSION"),
            is_compat_profile(),
            if is_compat_profile() { 26 } else { 33 },
            self.max_picture_size(),
            self.trail_budget_mb,
            self.scene.is_some(),
        )
    }

    /// Maximum supported texture/picture edge in pixels.
    pub fn max_picture_size(&self) -> i32 {
        if is_compat_profile() {
            COMPAT_MAX_PICTURE_SIZE
        } else {
            DEFAULT_MAX_PICTURE_SIZE
        }
    }

    /// Parse and install a scene from XML.
    pub fn set_scene_xml(&mut self, xml: &str) -> Result<(), AndroidError> {
        match Scene::parse(xml) {
            Ok(scene) => {
                self.scene = Some(scene);
                self.failed = false;
                self.last_error = None;
                Ok(())
            }
            Err(e) => {
                let msg = e.to_string();
                self.last_error = Some(msg.clone());
                Err(AndroidError::SceneParse(msg))
            }
        }
    }

    /// Toggle camera view rendering.
    pub fn set_camera_view(&mut self, enabled: bool) {
        self.camera_view = enabled;
    }

    /// Toggle accurate blur rendering.
    pub fn set_accurate_blur(&mut self, enabled: bool) {
        self.accurate_blur = enabled;
    }

    /// Update per-layer video trail memory budget in MiB (clamped to `[1, 1024]`).
    pub fn set_trail_budget(&mut self, layer_mb: i32) {
        self.trail_budget_mb = layer_mb.clamp(1, 1024);
    }

    /// Drop held scene/renderer caches in response to Android memory pressure.
    pub fn trim(&mut self) {
        self.renderer = None;
    }

    /// Forget held scene data and clear cached error state.
    pub fn forget_held(&mut self) {
        self.scene = None;
        self.last_error = None;
    }

    fn ensure_renderer(&mut self) -> &HybridRenderer {
        let prefer_gpu = self.config.backend.uses_gpu();
        self.renderer
            .get_or_insert_with(|| HybridRenderer::new(prefer_gpu))
    }

    /// Render the currently loaded scene at `time_ms` into a CPU [`FrameBuffer`].
    pub fn render_frame(
        &mut self,
        time_ms: i32,
        width: u32,
        height: u32,
        base_dir: Option<&Path>,
    ) -> Result<FrameBuffer, AndroidError> {
        if width == 0 || height == 0 {
            return Err(AndroidError::InvalidDimensions { width, height });
        }
        let scene = self.scene.clone().ok_or(AndroidError::NoSceneLoaded)?;
        let renderer = self.ensure_renderer();
        match renderer.render(&scene, time_ms, width, height, base_dir) {
            Ok(frame) => {
                self.failed = false;
                self.last_error = None;
                Ok(frame)
            }
            Err(e) => {
                let msg = e.to_string();
                self.failed = true;
                self.last_error = Some(msg.clone());
                Err(AndroidError::Render(msg))
            }
        }
    }

    /// Render a single still frame and encode it as PNG bytes.
    pub fn still_png(
        &mut self,
        time_ms: i32,
        width: u32,
        height: u32,
    ) -> Result<Vec<u8>, AndroidError> {
        let frame = self.render_frame(time_ms, width, height, None)?;
        let tmp = std::env::temp_dir().join(format!(
            "am-android-still-{}-{}.png",
            std::process::id(),
            time_ms
        ));
        frame
            .save_png(&tmp)
            .map_err(|e| AndroidError::Export(e.to_string()))?;
        let bytes = std::fs::read(&tmp).map_err(|e| AndroidError::Export(e.to_string()));
        let _ = std::fs::remove_file(&tmp);
        bytes
    }

    /// Export a single PNG frame for the given [`ExportRequest`].
    pub fn export_png(&mut self, req: &ExportRequest) -> Result<(), AndroidError> {
        if req.format != ExportFormat::Png {
            return Err(AndroidError::UnsupportedFormat(format!("{:?}", req.format)));
        }
        self.set_scene_xml(&req.scene_xml)?;
        let frame = self.render_frame(req.time_ms, req.width, req.height, None)?;
        frame
            .save_png(Path::new(&req.out_path))
            .map_err(|e| AndroidError::Export(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_xml() -> &'static str {
        r##"<?xml version="1.0" encoding="UTF-8"?>
<scene title="AndroidTest" width="64" height="64" bgcolor="#ff000000" totalTime="1000" fps="30">
  <shape id="1" label="Box" startTime="0" endTime="1000" fillType="color" s=".rect">
    <fillColor value="#ff00ff00" />
  </shape>
</scene>"##
    }

    #[test]
    fn engine_lifecycle_and_info_json() {
        let mut engine = AndroidEngine::new(EngineConfig {
            backend: Backend::Gl,
            width: 320,
            height: 240,
            fps: 60,
        });
        assert!(!engine.is_failed());
        assert!(engine.info_json().contains(r#""backend":"gl""#));
        engine.set_trail_budget(5000);
        assert!(engine.info_json().contains(r#""trailBudgetMb":1024"#));
        engine.set_camera_view(true);
        engine.set_accurate_blur(true);
        engine.trim();
        engine.forget_held();
    }

    #[test]
    fn render_requires_scene_and_valid_dims() {
        let mut engine = AndroidEngine::new(EngineConfig {
            backend: Backend::Gl,
            ..EngineConfig::default()
        });
        assert_eq!(
            engine.render_frame(0, 0, 64, None).unwrap_err(),
            AndroidError::InvalidDimensions {
                width: 0,
                height: 64
            }
        );
        assert_eq!(
            engine.render_frame(0, 64, 64, None).unwrap_err(),
            AndroidError::NoSceneLoaded
        );
    }

    #[test]
    fn render_and_export_png() {
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("frame.png");
        let mut engine = AndroidEngine::new(EngineConfig {
            backend: Backend::Gl,
            width: 64,
            height: 64,
            fps: 30,
        });
        engine
            .export_png(&ExportRequest {
                scene_xml: sample_xml().to_string(),
                out_path: out.to_string_lossy().to_string(),
                format: ExportFormat::Png,
                width: 64,
                height: 64,
                time_ms: 0,
            })
            .unwrap();
        assert!(out.is_file());
        let png = engine.still_png(0, 32, 32).unwrap();
        assert!(png.starts_with(b"\x89PNG"));
    }
}
