//! Layer panel tool actions, multi-selection, alignment, and distribution math.
//!
//! Ported conceptually from `shared/kotlin/app/absentmotion/ui/editor/LayerTools.kt`.

use std::collections::BTreeSet;

/// Axis-aligned layer box in canvas coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayerBox {
    pub id: i64,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl LayerBox {
    pub fn left(self) -> f32 {
        self.x - self.width * 0.5
    }
    pub fn right(self) -> f32 {
        self.x + self.width * 0.5
    }
    pub fn top(self) -> f32 {
        self.y - self.height * 0.5
    }
    pub fn bottom(self) -> f32 {
        self.y + self.height * 0.5
    }
}

/// Alignment operation applied relative to the canvas or selection bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlignOp {
    Left,
    CenterH,
    Right,
    Top,
    CenterV,
    Bottom,
}

/// Distribution operation spacing 3+ selected layers evenly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DistributeOp {
    Horizontal,
    Vertical,
}

/// Masking mode between adjacent layers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MaskMode {
    #[default]
    None,
    Mask,
    Exclude,
}

impl MaskMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Mask => "mask",
            Self::Exclude => "exclude",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "mask" => Self::Mask,
            "exclude" => Self::Exclude,
            _ => Self::None,
        }
    }
}

/// Multi-layer selection state supporting single pick, additive toggle, and range select.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LayerSelection {
    primary: Option<i64>,
    selected: BTreeSet<i64>,
}

impl LayerSelection {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn select_single(&mut self, id: i64) {
        self.selected.clear();
        self.selected.insert(id);
        self.primary = Some(id);
    }

    pub fn toggle(&mut self, id: i64) {
        if self.selected.remove(&id) {
            if self.primary == Some(id) {
                self.primary = self.selected.iter().next().copied();
            }
        } else {
            self.selected.insert(id);
            self.primary = Some(id);
        }
    }

    pub fn select_range(&mut self, ordered_ids: &[i64], target_id: i64) {
        let Some(anchor) = self.primary else {
            self.select_single(target_id);
            return;
        };
        let Some(a_idx) = ordered_ids.iter().position(|&id| id == anchor) else {
            self.select_single(target_id);
            return;
        };
        let Some(b_idx) = ordered_ids.iter().position(|&id| id == target_id) else {
            return;
        };
        let (lo, hi) = if a_idx <= b_idx {
            (a_idx, b_idx)
        } else {
            (b_idx, a_idx)
        };
        self.selected.clear();
        for &id in &ordered_ids[lo..=hi] {
            self.selected.insert(id);
        }
        self.primary = Some(target_id);
    }

    pub fn clear(&mut self) {
        self.primary = None;
        self.selected.clear();
    }

    pub fn primary(&self) -> Option<i64> {
        self.primary
    }

    pub fn contains(&self, id: i64) -> bool {
        self.selected.contains(&id)
    }

    pub fn ids(&self) -> Vec<i64> {
        self.selected.iter().copied().collect()
    }

    pub fn len(&self) -> usize {
        self.selected.len()
    }

    pub fn is_empty(&self) -> bool {
        self.selected.is_empty()
    }
}

/// Align `boxes` inside `(canvas_w, canvas_h)` and return new `(id, x, y)` centers.
pub fn align_layers(
    boxes: &[LayerBox],
    op: AlignOp,
    canvas_w: f32,
    canvas_h: f32,
) -> Vec<(i64, f32, f32)> {
    boxes
        .iter()
        .map(|b| {
            let (nx, ny) = match op {
                AlignOp::Left => (b.width * 0.5, b.y),
                AlignOp::CenterH => (canvas_w * 0.5, b.y),
                AlignOp::Right => (canvas_w - b.width * 0.5, b.y),
                AlignOp::Top => (b.x, b.height * 0.5),
                AlignOp::CenterV => (b.x, canvas_h * 0.5),
                AlignOp::Bottom => (b.x, canvas_h - b.height * 0.5),
            };
            (b.id, nx, ny)
        })
        .collect()
}

/// Distribute 3+ layers evenly by center along the chosen axis.
pub fn distribute_layers(boxes: &[LayerBox], op: DistributeOp) -> Vec<(i64, f32, f32)> {
    if boxes.len() < 3 {
        return boxes.iter().map(|b| (b.id, b.x, b.y)).collect();
    }
    let mut sorted = boxes.to_vec();
    match op {
        DistributeOp::Horizontal => {
            sorted.sort_by(|a, b| a.x.total_cmp(&b.x));
            let min_x = sorted[0].x;
            let max_x = sorted[sorted.len() - 1].x;
            let step = (max_x - min_x) / (sorted.len() - 1) as f32;
            sorted
                .iter()
                .enumerate()
                .map(|(i, b)| (b.id, min_x + i as f32 * step, b.y))
                .collect()
        }
        DistributeOp::Vertical => {
            sorted.sort_by(|a, b| a.y.total_cmp(&b.y));
            let min_y = sorted[0].y;
            let max_y = sorted[sorted.len() - 1].y;
            let step = (max_y - min_y) / (sorted.len() - 1) as f32;
            sorted
                .iter()
                .enumerate()
                .map(|(i, b)| (b.id, b.x, min_y + i as f32 * step))
                .collect()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_range_and_toggle() {
        let mut sel = LayerSelection::new();
        let order = [10, 20, 30, 40];
        sel.select_single(10);
        sel.select_range(&order, 30);
        assert_eq!(sel.ids(), vec![10, 20, 30]);
        sel.toggle(20);
        assert_eq!(sel.ids(), vec![10, 30]);
    }

    #[test]
    fn align_and_distribute_math() {
        let boxes = vec![
            LayerBox {
                id: 1,
                x: 0.0,
                y: 0.0,
                width: 100.0,
                height: 50.0,
            },
            LayerBox {
                id: 2,
                x: 20.0,
                y: 0.0,
                width: 100.0,
                height: 50.0,
            },
            LayerBox {
                id: 3,
                x: 200.0,
                y: 0.0,
                width: 100.0,
                height: 50.0,
            },
        ];
        let centered = align_layers(&boxes, AlignOp::CenterH, 1000.0, 500.0);
        assert_eq!(centered[0].1, 500.0);
        let dist = distribute_layers(&boxes, DistributeOp::Horizontal);
        assert!((dist[1].1 - 100.0).abs() < 1e-4);
    }
}
