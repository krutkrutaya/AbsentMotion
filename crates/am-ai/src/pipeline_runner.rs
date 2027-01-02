//! AI frame tiling, overlap feathering, and bounded job tracking.
//!
//! Large images (4K+) exceed mobile/low-VRAM ONNX buffers. This module splits frames
//! into overlapping tiles and blends processed tiles back with linear feather weights.

use crate::pipelines::{AiPipeline, ExecutionProvider};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// Rectangular tile inside a larger frame, including overlap margins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageTile {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
}

/// Partition a `(width, height)` frame into overlapping tiles capped at `tile_size`.
pub fn plan_tiles(width: usize, height: usize, tile_size: usize, overlap: usize) -> Vec<ImageTile> {
    if width == 0 || height == 0 || tile_size == 0 {
        return Vec::new();
    }
    let ts = tile_size.max(16);
    let ov = overlap.min(ts / 2);
    let step = (ts - ov).max(1);
    let mut tiles = Vec::new();

    let mut y = 0usize;
    loop {
        let th = ts.min(height.saturating_sub(y));
        let mut x = 0usize;
        loop {
            let tw = ts.min(width.saturating_sub(x));
            tiles.push(ImageTile {
                x,
                y,
                width: tw,
                height: th,
            });
            if x + tw >= width {
                break;
            }
            x = x.saturating_add(step);
        }
        if y + th >= height {
            break;
        }
        y = y.saturating_add(step);
    }
    tiles
}

/// Compute a smooth feather weight (`0.0..=1.0`) for a pixel inside a tile.
#[inline]
pub fn tile_weight(
    local_x: usize,
    local_y: usize,
    tile_w: usize,
    tile_h: usize,
    overlap: usize,
) -> f32 {
    if overlap == 0 {
        return 1.0;
    }
    let ov = overlap as f32;
    let dx = local_x.min(tile_w.saturating_sub(1).saturating_sub(local_x)) as f32;
    let dy = local_y.min(tile_h.saturating_sub(1).saturating_sub(local_y)) as f32;
    let wx = ((dx + 1.0) / ov).clamp(0.0, 1.0);
    let wy = ((dy + 1.0) / ov).clamp(0.0, 1.0);
    wx * wy
}

/// Cancellation handle shared between the UI thread and an AI worker.
#[derive(Debug, Clone, Default)]
pub struct CancelToken {
    cancelled: Arc<AtomicBool>,
}

impl CancelToken {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }
}

/// Runtime status snapshot for a queued or active AI task.
#[derive(Debug, Clone, PartialEq)]
pub struct AiJobStatus {
    pub id: u64,
    pub pipeline: AiPipeline,
    pub provider: ExecutionProvider,
    pub completed_tiles: usize,
    pub total_tiles: usize,
    pub cancelled: bool,
}

impl AiJobStatus {
    /// Progress fraction clamped to `[0.0, 1.0]`.
    pub fn progress(&self) -> f32 {
        if self.total_tiles == 0 {
            return 0.0;
        }
        (self.completed_tiles as f32 / self.total_tiles as f32).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_planner_covers_entire_image() {
        let tiles = plan_tiles(1000, 600, 512, 32);
        assert!(tiles.len() >= 4);
        let max_x = tiles.iter().map(|t| t.x + t.width).max().unwrap();
        let max_y = tiles.iter().map(|t| t.y + t.height).max().unwrap();
        assert_eq!((max_x, max_y), (1000, 600));
    }

    #[test]
    fn cancel_token_and_progress() {
        let tok = CancelToken::new();
        assert!(!tok.is_cancelled());
        tok.cancel();
        assert!(tok.is_cancelled());

        let st = AiJobStatus {
            id: 1,
            pipeline: AiPipeline::Enhance,
            provider: ExecutionProvider::Cpu,
            completed_tiles: 2,
            total_tiles: 8,
            cancelled: false,
        };
        assert!((st.progress() - 0.25).abs() < 1e-4);
    }
}
