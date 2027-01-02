//! 2D Skyline bottom-left rectangle packer for atlas textures and thumbnail contact sheets.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PackedRect {
    pub id: u64,
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

#[derive(Debug, Clone, Copy)]
struct SkylineSpan {
    x: u32,
    y: u32,
    width: u32,
}

pub struct SkylinePacker {
    width: u32,
    height: u32,
    spans: Vec<SkylineSpan>,
    packed_area: u64,
}

impl SkylinePacker {
    pub fn new(width: u32, height: u32) -> Self {
        let w = width.clamp(1, 16384);
        let h = height.clamp(1, 16384);
        Self {
            width: w,
            height: h,
            spans: vec![SkylineSpan {
                x: 0,
                y: 0,
                width: w,
            }],
            packed_area: 0,
        }
    }

    pub fn pack(&mut self, id: u64, rect_w: u32, rect_h: u32) -> Option<PackedRect> {
        if rect_w == 0 || rect_h == 0 || rect_w > self.width || rect_h > self.height {
            return None;
        }
        let mut best_y = u32::MAX;
        let mut best_w = u32::MAX;
        let mut best_idx: Option<usize> = None;
        let mut best_x = 0u32;

        for i in 0..self.spans.len() {
            if let Some(y) = self.fit_at(i, rect_w, rect_h) {
                let w = self.spans[i].width;
                if y < best_y || (y == best_y && w < best_w) {
                    best_y = y;
                    best_w = w;
                    best_idx = Some(i);
                    best_x = self.spans[i].x;
                }
            }
        }
        let idx = best_idx?;
        self.add_level(idx, best_x, best_y, rect_w, rect_h);
        self.packed_area = self
            .packed_area
            .saturating_add((rect_w as u64).saturating_mul(rect_h as u64));
        Some(PackedRect {
            id,
            x: best_x,
            y: best_y,
            w: rect_w,
            h: rect_h,
        })
    }

    pub fn occupancy(&self) -> f32 {
        let total = (self.width as u64).saturating_mul(self.height as u64);
        if total == 0 {
            0.0
        } else {
            (self.packed_area as f32 / total as f32).clamp(0.0, 1.0)
        }
    }

    fn fit_at(&self, index: usize, w: u32, h: u32) -> Option<u32> {
        let x = self.spans[index].x;
        if x.saturating_add(w) > self.width {
            return None;
        }
        let mut width_left = w;
        let mut i = index;
        let mut y = self.spans[index].y;
        while width_left > 0 {
            let span = self.spans.get(i)?;
            y = y.max(span.y);
            if y.saturating_add(h) > self.height {
                return None;
            }
            if span.width >= width_left {
                break;
            }
            width_left -= span.width;
            i += 1;
        }
        Some(y)
    }

    fn add_level(&mut self, index: usize, x: u32, y: u32, w: u32, h: u32) {
        let new_span = SkylineSpan {
            x,
            y: y.saturating_add(h),
            width: w,
        };
        self.spans.insert(index, new_span);
        let i = index + 1;
        while i < self.spans.len() {
            let prev = self.spans[i - 1];
            let prev_end = prev.x.saturating_add(prev.width);
            if self.spans[i].x < prev_end {
                let shrink = prev_end - self.spans[i].x;
                if self.spans[i].width <= shrink {
                    self.spans.remove(i);
                    continue;
                } else {
                    self.spans[i].x += shrink;
                    self.spans[i].width -= shrink;
                    break;
                }
            } else {
                break;
            }
        }
        // Merge adjacent spans sharing the same height.
        let mut j = 0;
        while j + 1 < self.spans.len() {
            if self.spans[j].y == self.spans[j + 1].y {
                self.spans[j].width = self.spans[j].width.saturating_add(self.spans[j + 1].width);
                self.spans.remove(j + 1);
            } else {
                j += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skyline_packs_without_overlap() {
        let mut p = SkylinePacker::new(100, 100);
        let a = p.pack(1, 60, 40).unwrap();
        let b = p.pack(2, 40, 60).unwrap();
        let c = p.pack(3, 60, 60).unwrap();
        assert_eq!((a.x, a.y), (0, 0));
        assert_eq!((b.x, b.y), (60, 0));
        assert_eq!((c.x, c.y), (0, 40));
        assert!(p.occupancy() > 0.8);
    }
}
