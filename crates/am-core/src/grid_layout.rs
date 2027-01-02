//! 2D layout helpers: grid, stack (row/column), masonry, alignment, and inset rects.

use crate::path2d::Rect2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Start,
    Center,
    End,
    Stretch,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Insets {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl Insets {
    pub const ZERO: Self = Self {
        top: 0.0,
        right: 0.0,
        bottom: 0.0,
        left: 0.0,
    };

    pub fn uniform(v: f32) -> Self {
        let s = if v.is_finite() { v.max(0.0) } else { 0.0 };
        Self {
            top: s,
            right: s,
            bottom: s,
            left: s,
        }
    }

    pub fn symmetric(horizontal: f32, vertical: f32) -> Self {
        let h = if horizontal.is_finite() {
            horizontal.max(0.0)
        } else {
            0.0
        };
        let v = if vertical.is_finite() {
            vertical.max(0.0)
        } else {
            0.0
        };
        Self {
            top: v,
            right: h,
            bottom: v,
            left: h,
        }
    }

    pub fn apply(self, rect: Rect2) -> Rect2 {
        let min_x = rect.min_x + self.left;
        let min_y = rect.min_y + self.top;
        let max_x = (rect.max_x - self.right).max(min_x);
        let max_y = (rect.max_y - self.bottom).max(min_y);
        Rect2 {
            min_x,
            min_y,
            max_x,
            max_y,
        }
    }
}

/// Grid layout specification with equal or weighted columns.
#[derive(Clone, Debug, PartialEq)]
pub struct GridSpec {
    pub cols: usize,
    pub col_gap: f32,
    pub row_gap: f32,
    pub row_height: f32,
    pub padding: Insets,
}

impl GridSpec {
    pub fn new(cols: usize, row_height: f32) -> Self {
        Self {
            cols: cols.max(1),
            col_gap: 0.0,
            row_gap: 0.0,
            row_height: row_height.max(0.0),
            padding: Insets::ZERO,
        }
    }

    /// Compute cell rectangles for `count` items inside `bounds`.
    pub fn layout(&self, bounds: Rect2, count: usize) -> Vec<Rect2> {
        if count == 0 {
            return Vec::new();
        }
        let inner = self.padding.apply(bounds);
        let total_w = (inner.max_x - inner.min_x).max(0.0);
        let cols = self.cols.max(1);
        let cg = self.col_gap.max(0.0);
        let rg = self.row_gap.max(0.0);
        let rh = self.row_height.max(0.0);
        let cell_w = ((total_w - cg * (cols.saturating_sub(1) as f32)) / cols as f32).max(0.0);

        let mut out = Vec::with_capacity(count.min(100_000));
        for i in 0..count {
            let r = i / cols;
            let c = i % cols;
            let min_x = inner.min_x + c as f32 * (cell_w + cg);
            let min_y = inner.min_y + r as f32 * (rh + rg);
            out.push(Rect2 {
                min_x,
                min_y,
                max_x: min_x + cell_w,
                max_y: min_y + rh,
            });
        }
        out
    }

    /// Compute the total content height required for `count` items.
    pub fn content_height(&self, count: usize) -> f32 {
        if count == 0 {
            return self.padding.top + self.padding.bottom;
        }
        let cols = self.cols.max(1);
        let rows = count.div_ceil(cols);
        self.padding.top
            + self.padding.bottom
            + rows as f32 * self.row_height.max(0.0)
            + rows.saturating_sub(1) as f32 * self.row_gap.max(0.0)
    }
}

/// Lay out a horizontal row of items with explicit widths (or `None` to share remaining space).
pub fn layout_row(
    bounds: Rect2,
    widths: &[Option<f32>],
    gap: f32,
    cross_align: Align,
    item_height: f32,
) -> Vec<Rect2> {
    if widths.is_empty() {
        return Vec::new();
    }
    let g = if gap.is_finite() { gap.max(0.0) } else { 0.0 };
    let total_w = (bounds.max_x - bounds.min_x).max(0.0);
    let total_h = (bounds.max_y - bounds.min_y).max(0.0);
    let total_gap = g * widths.len().saturating_sub(1) as f32;
    let fixed: f32 = widths
        .iter()
        .filter_map(|w| *w)
        .filter(|w| w.is_finite() && *w > 0.0)
        .sum();
    let flex_count = widths.iter().filter(|w| w.is_none()).count();
    let flex_w = if flex_count > 0 {
        ((total_w - fixed - total_gap) / flex_count as f32).max(0.0)
    } else {
        0.0
    };
    let ih = item_height.max(0.0).min(total_h);
    let (y0, y1) = match cross_align {
        Align::Start => (bounds.min_y, bounds.min_y + ih),
        Align::Center => {
            let y = bounds.min_y + (total_h - ih) * 0.5;
            (y, y + ih)
        }
        Align::End => (bounds.max_y - ih, bounds.max_y),
        Align::Stretch => (bounds.min_y, bounds.max_y),
    };

    let mut x = bounds.min_x;
    let mut out = Vec::with_capacity(widths.len());
    for w in widths {
        let cw = match w {
            Some(v) if v.is_finite() => v.max(0.0),
            _ => flex_w,
        };
        out.push(Rect2 {
            min_x: x,
            min_y: y0,
            max_x: x + cw,
            max_y: y1,
        });
        x += cw + g;
    }
    out
}

/// Lay out a vertical column of items with explicit heights (or `None` to share remaining space).
pub fn layout_column(
    bounds: Rect2,
    heights: &[Option<f32>],
    gap: f32,
    cross_align: Align,
    item_width: f32,
) -> Vec<Rect2> {
    if heights.is_empty() {
        return Vec::new();
    }
    let g = if gap.is_finite() { gap.max(0.0) } else { 0.0 };
    let total_w = (bounds.max_x - bounds.min_x).max(0.0);
    let total_h = (bounds.max_y - bounds.min_y).max(0.0);
    let total_gap = g * heights.len().saturating_sub(1) as f32;
    let fixed: f32 = heights
        .iter()
        .filter_map(|h| *h)
        .filter(|h| h.is_finite() && *h > 0.0)
        .sum();
    let flex_count = heights.iter().filter(|h| h.is_none()).count();
    let flex_h = if flex_count > 0 {
        ((total_h - fixed - total_gap) / flex_count as f32).max(0.0)
    } else {
        0.0
    };
    let iw = item_width.max(0.0).min(total_w);
    let (x0, x1) = match cross_align {
        Align::Start => (bounds.min_x, bounds.min_x + iw),
        Align::Center => {
            let x = bounds.min_x + (total_w - iw) * 0.5;
            (x, x + iw)
        }
        Align::End => (bounds.max_x - iw, bounds.max_x),
        Align::Stretch => (bounds.min_x, bounds.max_x),
    };

    let mut y = bounds.min_y;
    let mut out = Vec::with_capacity(heights.len());
    for h in heights {
        let ch = match h {
            Some(v) if v.is_finite() => v.max(0.0),
            _ => flex_h,
        };
        out.push(Rect2 {
            min_x: x0,
            min_y: y,
            max_x: x1,
            max_y: y + ch,
        });
        y += ch + g;
    }
    out
}

/// Masonry layout: places each item into the shortest column.
pub fn layout_masonry(
    bounds: Rect2,
    cols: usize,
    item_heights: &[f32],
    col_gap: f32,
    row_gap: f32,
) -> Vec<Rect2> {
    if item_heights.is_empty() {
        return Vec::new();
    }
    let c = cols.max(1);
    let cg = col_gap.max(0.0);
    let rg = row_gap.max(0.0);
    let total_w = (bounds.max_x - bounds.min_x).max(0.0);
    let cell_w = ((total_w - cg * (c.saturating_sub(1) as f32)) / c as f32).max(0.0);
    let mut col_y = vec![bounds.min_y; c];
    let mut out = Vec::with_capacity(item_heights.len());

    for &h in item_heights {
        let ih = if h.is_finite() { h.max(0.0) } else { 0.0 };
        let (best_col, &y) = col_y
            .iter()
            .enumerate()
            .min_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
            .unwrap_or((0, &bounds.min_y));
        let x = bounds.min_x + best_col as f32 * (cell_w + cg);
        out.push(Rect2 {
            min_x: x,
            min_y: y,
            max_x: x + cell_w,
            max_y: y + ih,
        });
        col_y[best_col] = y + ih + rg;
    }
    out
}

/// Fit a content rectangle of `(src_w, src_h)` inside `container` preserving aspect ratio.
pub fn fit_aspect(container: Rect2, src_w: f32, src_h: f32) -> Rect2 {
    if src_w <= 0.0 || src_h <= 0.0 || !src_w.is_finite() || !src_h.is_finite() {
        return container;
    }
    let cw = (container.max_x - container.min_x).max(0.0);
    let ch = (container.max_y - container.min_y).max(0.0);
    let scale = (cw / src_w).min(ch / src_h);
    let w = src_w * scale;
    let h = src_h * scale;
    let x = container.min_x + (cw - w) * 0.5;
    let y = container.min_y + (ch - h) * 0.5;
    Rect2 {
        min_x: x,
        min_y: y,
        max_x: x + w,
        max_y: y + h,
    }
}

/// Intersect two rectangles, returning `None` if they do not overlap.
pub fn intersect_rect(a: Rect2, b: Rect2) -> Option<Rect2> {
    let min_x = a.min_x.max(b.min_x);
    let min_y = a.min_y.max(b.min_y);
    let max_x = a.max_x.min(b.max_x);
    let max_y = a.max_y.min(b.max_y);
    if max_x > min_x && max_y > min_y {
        Some(Rect2 {
            min_x,
            min_y,
            max_x,
            max_y,
        })
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_layout_places_items_with_gaps() {
        let g = GridSpec {
            cols: 2,
            col_gap: 10.0,
            row_gap: 5.0,
            row_height: 20.0,
            padding: Insets::uniform(5.0),
        };
        let bounds = Rect2 {
            min_x: 0.0,
            min_y: 0.0,
            max_x: 120.0,
            max_y: 100.0,
        };
        let cells = g.layout(bounds, 3);
        assert_eq!(cells.len(), 3);
        assert!((cells[0].max_x - cells[0].min_x - 50.0).abs() < 1e-4);
        assert!((cells[1].min_x - 65.0).abs() < 1e-4);
        assert!((cells[2].min_y - 30.0).abs() < 1e-4);
        assert!((g.content_height(3) - 55.0).abs() < 1e-4);
    }

    #[test]
    fn row_and_column_distribute_flex_space() {
        let bounds = Rect2 {
            min_x: 0.0,
            min_y: 0.0,
            max_x: 220.0,
            max_y: 40.0,
        };
        let row = layout_row(bounds, &[Some(50.0), None, None], 10.0, Align::Center, 20.0);
        assert!((row[1].max_x - row[1].min_x - 75.0).abs() < 1e-4);
        assert!((row[1].min_y - 10.0).abs() < 1e-4);

        let col = layout_column(bounds, &[Some(10.0), None], 6.0, Align::Stretch, 0.0);
        assert!((col[1].max_y - col[1].min_y - 24.0).abs() < 1e-4);
    }

    #[test]
    fn masonry_chooses_shortest_column() {
        let bounds = Rect2 {
            min_x: 0.0,
            min_y: 0.0,
            max_x: 210.0,
            max_y: 300.0,
        };
        let items = layout_masonry(bounds, 2, &[100.0, 40.0, 30.0], 10.0, 5.0);
        assert!((items[2].min_x - 110.0).abs() < 1e-4);
        assert!((items[2].min_y - 45.0).abs() < 1e-4);
    }

    #[test]
    fn fit_aspect_centers_inside_container() {
        let c = Rect2 {
            min_x: 0.0,
            min_y: 0.0,
            max_x: 200.0,
            max_y: 100.0,
        };
        let r = fit_aspect(c, 100.0, 100.0);
        assert!((r.min_x - 50.0).abs() < 1e-4);
        assert!((r.max_x - 150.0).abs() < 1e-4);
    }
}
