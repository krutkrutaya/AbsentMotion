//! 2D tile grid subdivision for bounded-memory parallel/tiled frame rendering.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderTile {
    pub col: u32,
    pub row: u32,
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub pad_px: u32,
}

impl RenderTile {
    pub fn padded_rect(&self, canvas_w: u32, canvas_h: u32) -> (u32, u32, u32, u32) {
        let x0 = self.x.saturating_sub(self.pad_px);
        let y0 = self.y.saturating_sub(self.pad_px);
        let x1 = self
            .x
            .saturating_add(self.width)
            .saturating_add(self.pad_px)
            .min(canvas_w);
        let y1 = self
            .y
            .saturating_add(self.height)
            .saturating_add(self.pad_px)
            .min(canvas_h);
        (x0, y0, x1.saturating_sub(x0), y1.saturating_sub(y0))
    }
}

/// Partitions a `canvas_w x canvas_h` frame into non-overlapping tiles with optional halo padding.
pub fn partition_tiles(
    canvas_w: u32,
    canvas_h: u32,
    tile_size: u32,
    pad_px: u32,
) -> Vec<RenderTile> {
    if canvas_w == 0 || canvas_h == 0 {
        return Vec::new();
    }
    let ts = tile_size.clamp(32, 2048);
    let cols = (canvas_w + ts - 1) / ts;
    let rows = (canvas_h + ts - 1) / ts;
    let mut tiles = Vec::with_capacity((cols * rows) as usize);
    for row in 0..rows {
        let y = row * ts;
        let h = ts.min(canvas_h.saturating_sub(y));
        for col in 0..cols {
            let x = col * ts;
            let w = ts.min(canvas_w.saturating_sub(x));
            tiles.push(RenderTile {
                col,
                row,
                x,
                y,
                width: w,
                height: h,
                pad_px,
            });
        }
    }
    tiles
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles_cover_exact_canvas_area() {
        let tiles = partition_tiles(1920, 1080, 512, 16);
        let total: u64 = tiles.iter().map(|t| t.width as u64 * t.height as u64).sum();
        assert_eq!(total, 1920u64 * 1080u64);
    }
}
