//! Block-matching motion vectors and motion-field magnitude/smoothing helpers.

use crate::motion_track::GrayFrame;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionVector {
    pub x: u32,
    pub y: u32,
    pub dx: f32,
    pub dy: f32,
    pub confidence: f32,
}

impl MotionVector {
    pub fn magnitude(&self) -> f32 {
        (self.dx * self.dx + self.dy * self.dy).sqrt()
    }

    pub fn angle_rad(&self) -> f32 {
        self.dy.atan2(self.dx)
    }
}

/// Estimates coarse block-matching motion vectors between two grayscale frames.
pub fn estimate_block_flow(
    prev: &GrayFrame,
    curr: &GrayFrame,
    block_size: u32,
    search_radius: i32,
) -> Vec<MotionVector> {
    if prev.width != curr.width
        || prev.height != curr.height
        || prev.width < block_size as usize
        || prev.height < block_size as usize
    {
        return Vec::new();
    }
    let bs = block_size.clamp(4, 32) as i32;
    let sr = search_radius.clamp(1, 16);
    let w = prev.width as i32;
    let h = prev.height as i32;
    let mut out = Vec::new();

    let mut by = 0;
    while by + bs <= h {
        let mut bx = 0;
        while bx + bs <= w {
            let mut best_sad = u64::MAX;
            let mut best_dx = 0i32;
            let mut best_dy = 0i32;
            let mut zero_sad = 0u64;

            for dy in -sr..=sr {
                let ny = by + dy;
                if ny < 0 || ny + bs > h {
                    continue;
                }
                for dx in -sr..=sr {
                    let nx = bx + dx;
                    if nx < 0 || nx + bs > w {
                        continue;
                    }
                    let mut sad = 0u64;
                    for py in 0..bs {
                        let pr = ((by + py) * w + bx) as usize;
                        let cr = ((ny + py) * w + nx) as usize;
                        for px in 0..bs {
                            let a = prev.luma[pr + px as usize] as i32;
                            let b = curr.luma[cr + px as usize] as i32;
                            sad += (a - b).unsigned_abs() as u64;
                        }
                    }
                    if dx == 0 && dy == 0 {
                        zero_sad = sad;
                    }
                    if sad < best_sad {
                        best_sad = sad;
                        best_dx = dx;
                        best_dy = dy;
                    }
                }
            }

            let confidence = if zero_sad == 0 {
                1.0
            } else {
                (1.0 - (best_sad as f32 / zero_sad as f32)).clamp(0.0, 1.0)
            };
            out.push(MotionVector {
                x: (bx + bs / 2) as u32,
                y: (by + bs / 2) as u32,
                dx: best_dx as f32,
                dy: best_dy as f32,
                confidence,
            });
            bx += bs;
        }
        by += bs;
    }
    out
}

/// Computes the median translation `(dx, dy)` across a list of motion vectors.
pub fn global_motion_median(vectors: &[MotionVector]) -> (f32, f32) {
    if vectors.is_empty() {
        return (0.0, 0.0);
    }
    let mut dxs: Vec<f32> = vectors.iter().map(|v| v.dx).collect();
    let mut dys: Vec<f32> = vectors.iter().map(|v| v.dy).collect();
    dxs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    dys.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let mid = dxs.len() / 2;
    (dxs[mid], dys[mid])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovers_uniform_translation() {
        let w = 24usize;
        let h = 24usize;
        let mut p = vec![0u8; w * h];
        let mut c = vec![0u8; w * h];
        for y in 4..12 {
            for x in 4..12 {
                p[y * w + x] = 200;
                c[(y + 1) * w + (x + 2)] = 200;
            }
        }
        let prev = GrayFrame {
            width: w,
            height: h,
            luma: &p,
        };
        let curr = GrayFrame {
            width: w,
            height: h,
            luma: &c,
        };
        let flow = estimate_block_flow(&prev, &curr, 8, 4);
        assert!(!flow.is_empty());
        assert!(flow
            .iter()
            .any(|v| (v.dx - 2.0).abs() < 0.1 && (v.dy - 1.0).abs() < 0.1));
    }
}
