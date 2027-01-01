//! Stateful iOS rendering engine backed by `am-core` and `am-render`.

use crate::metal::{IosError, MetalConfig};
use am_core::Scene;
use am_render::{ExportFormat, FrameBuffer, HybridRenderer};
use std::path::Path;

/// Engine instance backing a Swift/Objective-C `MetalView` controller.
pub struct IosEngine {
    config: MetalConfig,
    renderer: Option<HybridRenderer>,
    scene: Option<Scene>,
    failed: bool,
    last_error: Option<String>,
}

impl std::fmt::Debug for IosEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IosEngine")
            .field("config", &self.config)
            .field("has_scene", &self.scene.is_some())
            .field("has_renderer", &self.renderer.is_some())
            .field("failed", &self.failed)
            .finish()
    }
}

impl IosEngine {
    /// Construct a new iOS engine instance with lazy renderer initialization.
    pub fn new(config: MetalConfig) -> Result<Self, IosError> {
        config.validate()?;
        Ok(Self {
            config,
            renderer: None,
            scene: None,
            failed: false,
            last_error: None,
        })
    }

    /// Borrow the active Metal configuration.
    pub fn config(&self) -> MetalConfig {
        self.config
    }

    /// Whether the last render call left the engine in a failed state.
    pub fn is_failed(&self) -> bool {
        self.failed
    }

    /// Last recorded error message, if any.
    pub fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }

    /// Update drawable dimensions after rotation or window resize.
    pub fn resize(&mut self, width: u32, height: u32, scale_factor: f32) -> Result<(), IosError> {
        let next = MetalConfig {
            width,
            height,
            scale_factor,
            ..self.config
        };
        next.validate()?;
        self.config = next;
        Ok(())
    }

    /// Return a compact JSON description for the Swift host shell.
    pub fn info_json(&self) -> String {
        format!(
            r#"{{"backend":"{}","width":{},"height":{},"scale":{},"version":"{}","hasScene":{}}}"#,
            self.config.backend.as_str(),
            self.config.width,
            self.config.height,
            self.config.scale_factor,
            env!("CARGO_PKG_VERSION"),
            self.scene.is_some(),
        )
    }

    /// Parse and install a scene from XML.
    pub fn set_scene_xml(&mut self, xml: &str) -> Result<(), IosError> {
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
                Err(IosError::SceneParse(msg))
            }
        }
    }

    /// Release cached renderer state under iOS memory warning pressure.
    pub fn trim(&mut self) {
        self.renderer = None;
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
        base_dir: Option<&Path>,
    ) -> Result<FrameBuffer, IosError> {
        let scene = self.scene.clone().ok_or(IosError::NoSceneLoaded)?;
        let width = self.config.clamped_width();
        let height = self.config.clamped_height();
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
                Err(IosError::Render(msg))
            }
        }
    }

    /// Export a single PNG frame from `scene_xml` to `out_path`.
    pub fn export_png(
        &mut self,
        scene_xml: &str,
        out_path: &Path,
        time_ms: i32,
        format: ExportFormat,
    ) -> Result<(), IosError> {
        if format != ExportFormat::Png {
            return Err(IosError::UnsupportedFormat(format!("{format:?}")));
        }
        self.set_scene_xml(scene_xml)?;
        let frame = self.render_frame(time_ms, None)?;
        frame
            .save_png(out_path)
            .map_err(|e| IosError::Export(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metal::IosBackend;

    fn sample_xml() -> &'static str {
        r##"<?xml version="1.0" encoding="UTF-8"?>
<scene title="IosTest" width="64" height="64" bgcolor="#ff000000" totalTime="1000" fps="30">
  <shape id="1" label="Box" startTime="0" endTime="1000" fillType="color" s=".rect">
    <fillColor value="#ff3388ff" />
  </shape>
</scene>"##
    }

    #[test]
    fn ios_engine_render_resize_and_export() {
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("ios.png");
        let mut engine = IosEngine::new(MetalConfig {
            backend: IosBackend::Software,
            width: 64,
            height: 64,
            scale_factor: 2.0,
            ..MetalConfig::default()
        })
        .unwrap();

        assert_eq!(
            engine.render_frame(0, None).unwrap_err(),
            IosError::NoSceneLoaded
        );
        engine
            .export_png(sample_xml(), &out, 0, ExportFormat::Png)
            .unwrap();
        assert!(out.is_file());

        engine.resize(48, 32, 3.0).unwrap();
        let frame = engine.render_frame(0, None).unwrap();
        assert_eq!((frame.width, frame.height), (48, 32));
        assert!(engine.info_json().contains(r#""backend":"software""#));
        engine.trim();
    }
}
