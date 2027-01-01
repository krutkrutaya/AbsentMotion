//! Frame server — request/response frame rendering with cache.
//!
//! Used by MCP `render_frame` / `scene_timeline_sheet` and UI preview.

use crate::cache::{PreviewCache, PreviewKey};
use am_core::Scene;
use am_render::{FrameBuffer, HybridRenderer};
use std::path::PathBuf;
use std::sync::Arc;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum FrameServerError {
    #[error("scene parse failed: {0}")]
    SceneParse(String),
    #[error("render failed: {0}")]
    Render(String),
    #[error("cache error: {0}")]
    Cache(String),
    #[error("invalid dimensions: {0}x{1}")]
    InvalidDimensions(u32, u32),
}

/// Request to render a single frame.
#[derive(Debug, Clone)]
pub struct FrameRequest {
    pub scene_xml: String,
    pub time_ms: i32,
    pub width: u32,
    pub height: u32,
    pub base_dir: Option<PathBuf>,
    pub use_gpu: bool,
    pub use_cache: bool,
}

/// Response with rendered frame.
#[derive(Debug, Clone)]
pub struct FrameResponse {
    pub frame: Arc<FrameBuffer>,
    pub scene_hash: u64,
    pub time_ms: i32,
    pub cache_hit: bool,
}

/// Frame server with optional cache.
pub struct FrameServer {
    renderer: HybridRenderer,
    cache: Option<PreviewCache>,
}

impl std::fmt::Debug for FrameServer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FrameServer")
            .field("has_cache", &self.cache.is_some())
            .finish()
    }
}

impl FrameServer {
    /// Create a new frame server without cache.
    pub fn new() -> Self {
        Self {
            renderer: HybridRenderer::new(true),
            cache: None,
        }
    }

    /// Create a new frame server with cache.
    pub fn with_cache(cache: PreviewCache) -> Self {
        Self {
            renderer: HybridRenderer::new(true),
            cache: Some(cache),
        }
    }

    /// Render a frame, using cache if available.
    pub fn render(&self, req: FrameRequest) -> Result<FrameResponse, FrameServerError> {
        if req.width == 0 || req.height == 0 {
            return Err(FrameServerError::InvalidDimensions(req.width, req.height));
        }

        // Parse scene
        let scene = Scene::parse(&req.scene_xml)
            .map_err(|e| FrameServerError::SceneParse(e.to_string()))?;

        let key = PreviewKey::new(&scene, req.time_ms, req.width, req.height);

        // Try cache
        if let Some(cache) = &self.cache {
            if req.use_cache {
                if let Some(cached) = cache.peek(&key) {
                    return Ok(FrameResponse {
                        frame: Arc::new(cached.buffer),
                        scene_hash: key.scene_hash,
                        time_ms: req.time_ms,
                        cache_hit: true,
                    });
                }
            }
        }

        // Render
        let frame = self
            .renderer
            .render(
                &scene,
                req.time_ms,
                req.width,
                req.height,
                req.base_dir.as_deref(),
            )
            .map_err(|e| FrameServerError::Render(e.to_string()))?;

        let frame = Arc::new(frame);

        // Store in cache
        if let Some(cache) = &self.cache {
            if req.use_cache {
                cache.insert(key.clone(), (*frame).clone());
            }
        }

        Ok(FrameResponse {
            frame,
            scene_hash: key.scene_hash,
            time_ms: req.time_ms,
            cache_hit: false,
        })
    }

    /// Render a contact sheet (grid of frames across timeline).
    pub fn render_timeline_sheet(
        &self,
        req: FrameRequest,
        frames: u32,
        columns: u32,
    ) -> Result<Arc<FrameBuffer>, FrameServerError> {
        if req.width == 0 || req.height == 0 {
            return Err(FrameServerError::InvalidDimensions(req.width, req.height));
        }

        let scene = Scene::parse(&req.scene_xml)
            .map_err(|e| FrameServerError::SceneParse(e.to_string()))?;

        let total_time = scene.total_time().max(1) as i64;
        let columns = columns.clamp(1, 16);
        let frames = frames.clamp(1, 64);
        let rows = (frames + columns - 1) / columns;

        let cell_w = req.width;
        let cell_h = req.height;
        let sheet_w = columns * cell_w;
        let sheet_h = rows * cell_h;

        let mut sheet = FrameBuffer::new(sheet_w, sheet_h);

        for i in 0..frames {
            let t = if frames <= 1 {
                0
            } else {
                (total_time * i as i64 / (frames as i64 - 1)) as i32
            };

            let frame_req = FrameRequest {
                scene_xml: req.scene_xml.clone(),
                time_ms: t,
                width: cell_w,
                height: cell_h,
                base_dir: req.base_dir.clone(),
                use_gpu: req.use_gpu,
                use_cache: req.use_cache,
            };

            let resp = self.render(frame_req)?;

            let col = i % columns;
            let row = i / columns;

            for y in 0..cell_h.min(resp.frame.height) {
                for x in 0..cell_w.min(resp.frame.width) {
                    let px = resp.frame.pixel(x, y);
                    sheet.set_pixel(col * cell_w + x, row * cell_h + y, px);
                }
            }
        }

        Ok(Arc::new(sheet))
    }
}

impl Default for FrameServer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_scene_xml() -> String {
        r##"<?xml version="1.0" encoding="UTF-8" ?>
<scene title="Test" width="100" height="100" bgcolor="#ff000000" totalTime="1000" fps="30">
  <shape id="1" label="Box" startTime="0" endTime="1000" fillType="color" s=".rect">
    <fillColor value="#ffff0000" />
  </shape>
</scene>
"##
        .to_string()
    }

    #[test]
    fn frame_server_basic_render() {
        let server = FrameServer::new();
        let req = FrameRequest {
            scene_xml: sample_scene_xml(),
            time_ms: 0,
            width: 100,
            height: 100,
            base_dir: None,
            use_gpu: false,
            use_cache: false,
        };

        let resp = server.render(req).unwrap();
        assert_eq!(resp.frame.width, 100);
        assert_eq!(resp.frame.height, 100);
        assert!(!resp.cache_hit);
    }

    #[test]
    fn frame_server_timeline_sheet() {
        let server = FrameServer::new();
        let req = FrameRequest {
            scene_xml: sample_scene_xml(),
            time_ms: 0,
            width: 50,
            height: 50,
            base_dir: None,
            use_gpu: false,
            use_cache: false,
        };

        let sheet = server.render_timeline_sheet(req, 4, 2).unwrap();
        assert_eq!(sheet.width, 100);
        assert_eq!(sheet.height, 100);
    }

    #[test]
    fn frame_server_cache_hit() {
        let server = FrameServer::with_cache(PreviewCache::new());
        let req = FrameRequest {
            scene_xml: sample_scene_xml(),
            time_ms: 0,
            width: 100,
            height: 100,
            base_dir: None,
            use_gpu: false,
            use_cache: true,
        };
        let r1 = server.render(req.clone()).unwrap();
        assert!(!r1.cache_hit);
        let r2 = server.render(req).unwrap();
        assert!(r2.cache_hit);
    }
}
