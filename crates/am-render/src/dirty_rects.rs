//! Dirty-rectangle tracking and tile invalidation for incremental rendering.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DirtyRect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

impl DirtyRect {
    pub fn new(x: u32, y: u32, w: u32, h: u32) -> Self {
        Self { x, y, w, h }
    }

    pub fn is_empty(&self) -> bool {
        self.w == 0 || self.h == 0
    }

    pub fn right(&self) -> u32 {
        self.x.saturating_add(self.w)
    }

    pub fn bottom(&self) -> u32 {
        self.y.saturating_add(self.h)
    }

    pub fn area(&self) -> u64 {
        (self.w as u64).saturating_mul(self.h as u64)
    }

    pub fn clamp_to(self, width: u32, height: u32) -> Self {
        let x0 = self.x.min(width);
        let y0 = self.y.min(height);
        let x1 = self.right().min(width);
        let y1 = self.bottom().min(height);
        Self {
            x: x0,
            y: y0,
            w: x1.saturating_sub(x0),
            h: y1.saturating_sub(y0),
        }
    }

    pub fn intersects(&self, other: &Self) -> bool {
        !self.is_empty()
            && !other.is_empty()
            && self.x < other.right()
            && self.right() > other.x
            && self.y < other.bottom()
            && self.bottom() > other.y
    }

    pub fn union(&self, other: &Self) -> Self {
        if self.is_empty() {
            return *other;
        }
        if other.is_empty() {
            return *self;
        }
        let x0 = self.x.min(other.x);
        let y0 = self.y.min(other.y);
        let x1 = self.right().max(other.right());
        let y1 = self.bottom().max(other.bottom());
        Self {
            x: x0,
            y: y0,
            w: x1.saturating_sub(x0),
            h: y1.saturating_sub(y0),
        }
    }
}

#[derive(Debug, Clone)]
pub struct DirtyTracker {
    canvas_w: u32,
    canvas_h: u32,
    max_rects: usize,
    rects: Vec<DirtyRect>,
}

impl DirtyTracker {
    pub fn new(canvas_w: u32, canvas_h: u32, max_rects: usize) -> Self {
        Self {
            canvas_w,
            canvas_h,
            max_rects: max_rects.clamp(1, 256),
            rects: Vec::new(),
        }
    }

    pub fn mark(&mut self, rect: DirtyRect) {
        let clamped = rect.clamp_to(self.canvas_w, self.canvas_h);
        if clamped.is_empty() {
            return;
        }
        // Merge with overlapping rects iteratively.
        let mut merged = clamped;
        let mut i = 0;
        while i < self.rects.len() {
            if self.rects[i].intersects(&merged) {
                merged = merged.union(&self.rects.swap_remove(i));
                i = 0;
            } else {
                i += 1;
            }
        }
        self.rects.push(merged);
        // Coalesce smallest-area pair when over budget.
        while self.rects.len() > self.max_rects {
            let last = self.rects.pop().unwrap_or(merged);
            if let Some(first) = self.rects.first_mut() {
                *first = first.union(&last);
            }
        }
    }

    pub fn mark_full(&mut self) {
        self.rects.clear();
        if self.canvas_w > 0 && self.canvas_h > 0 {
            self.rects
                .push(DirtyRect::new(0, 0, self.canvas_w, self.canvas_h));
        }
    }

    pub fn take_rects(&mut self) -> Vec<DirtyRect> {
        std::mem::take(&mut self.rects)
    }

    pub fn rects(&self) -> &[DirtyRect] {
        &self.rects
    }

    pub fn is_clean(&self) -> bool {
        self.rects.is_empty()
    }

    /// Fraction of canvas pixels covered by dirty rects (`0.0..=1.0`).
    pub fn dirty_fraction(&self) -> f32 {
        let total = (self.canvas_w as u64).saturating_mul(self.canvas_h as u64);
        if total == 0 {
            return 0.0;
        }
        let dirty: u64 = self.rects.iter().map(DirtyRect::area).sum();
        (dirty as f32 / total as f32).clamp(0.0, 1.0)
    }

    /// Returns true if repainting the whole canvas is cheaper than tile dispatch.
    pub fn should_full_repaint(&self, threshold: f32) -> bool {
        self.dirty_fraction() >= threshold.clamp(0.1, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_overlapping_rects() {
        let mut t = DirtyTracker::new(100, 100, 8);
        t.mark(DirtyRect::new(10, 10, 20, 20));
        t.mark(DirtyRect::new(20, 20, 20, 20));
        assert_eq!(t.rects().len(), 1);
        assert_eq!(t.rects()[0], DirtyRect::new(10, 10, 30, 30));
    }

    #[test]
    fn full_repaint_threshold() {
        let mut t = DirtyTracker::new(100, 100, 8);
        t.mark(DirtyRect::new(0, 0, 80, 80));
        assert!(t.should_full_repaint(0.6));
    }
}
