//! Uniform 2D spatial hash grid for fast layer/handle/particle range queries.

use crate::path2d::{Point2, Rect2};
use std::collections::HashMap;

pub struct SpatialHashGrid {
    cell_size: f32,
    inv_cell: f32,
    cells: HashMap<(i32, i32), Vec<(u64, Point2)>>,
}

impl SpatialHashGrid {
    pub fn new(cell_size: f32) -> Self {
        let cs = if cell_size.is_finite() && cell_size >= 1.0 {
            cell_size
        } else {
            64.0
        };
        Self {
            cell_size: cs,
            inv_cell: 1.0 / cs,
            cells: HashMap::new(),
        }
    }

    pub fn cell_size(&self) -> f32 {
        self.cell_size
    }

    pub fn clear(&mut self) {
        self.cells.clear();
    }

    fn cell_of(&self, x: f32, y: f32) -> (i32, i32) {
        (
            (x * self.inv_cell).floor() as i32,
            (y * self.inv_cell).floor() as i32,
        )
    }

    pub fn insert(&mut self, id: u64, pos: Point2) {
        if !pos.is_finite() {
            return;
        }
        let key = self.cell_of(pos.x, pos.y);
        self.cells.entry(key).or_default().push((id, pos));
    }

    /// Queries all items within `radius` Euclidean distance of `center`.
    pub fn query_radius(&self, center: Point2, radius: f32) -> Vec<(u64, Point2)> {
        if !center.is_finite() || !radius.is_finite() || radius < 0.0 {
            return Vec::new();
        }
        let (x0, y0) = self.cell_of(center.x - radius, center.y - radius);
        let (x1, y1) = self.cell_of(center.x + radius, center.y + radius);
        let r2 = radius * radius;
        let mut out = Vec::new();
        for cy in y0..=y1 {
            for cx in x0..=x1 {
                if let Some(bucket) = self.cells.get(&(cx, cy)) {
                    for &(id, p) in bucket {
                        let dx = p.x - center.x;
                        let dy = p.y - center.y;
                        if dx * dx + dy * dy <= r2 {
                            out.push((id, p));
                        }
                    }
                }
            }
        }
        out
    }

    /// Queries all items inside an axis-aligned rectangle.
    pub fn query_rect(&self, rect: Rect2) -> Vec<(u64, Point2)> {
        let (x0, y0) = self.cell_of(rect.min_x, rect.min_y);
        let (x1, y1) = self.cell_of(rect.max_x, rect.max_y);
        let mut out = Vec::new();
        for cy in y0..=y1 {
            for cx in x0..=x1 {
                if let Some(bucket) = self.cells.get(&(cx, cy)) {
                    for &(id, p) in bucket {
                        if p.x >= rect.min_x
                            && p.x <= rect.max_x
                            && p.y >= rect.min_y
                            && p.y <= rect.max_y
                        {
                            out.push((id, p));
                        }
                    }
                }
            }
        }
        out
    }

    /// Returns the nearest item within `max_radius`.
    pub fn nearest(&self, center: Point2, max_radius: f32) -> Option<(u64, Point2, f32)> {
        let cands = self.query_radius(center, max_radius);
        let mut best: Option<(u64, Point2, f32)> = None;
        for (id, p) in cands {
            let d = center.distance(p);
            if best.is_none_or(|(_, _, bd)| d < bd) {
                best = Some((id, p, d));
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn radius_rect_and_nearest_queries() {
        let mut grid = SpatialHashGrid::new(32.0);
        grid.insert(1, Point2::new(10.0, 10.0));
        grid.insert(2, Point2::new(25.0, 20.0));
        grid.insert(3, Point2::new(200.0, 200.0));
        assert_eq!(grid.query_radius(Point2::new(10.0, 10.0), 30.0).len(), 2);
        let (id, _, _) = grid.nearest(Point2::new(24.0, 19.0), 50.0).unwrap();
        assert_eq!(id, 2);
        assert_eq!(
            grid.query_rect(Rect2 {
                min_x: 150.0,
                min_y: 150.0,
                max_x: 250.0,
                max_y: 250.0
            })
            .len(),
            1
        );
    }
}
