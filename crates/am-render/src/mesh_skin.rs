//! 2D deformable mesh grid generation, linear-blend skinning (LBS), and triangle helpers.

use am_core::path2d::Point2;

pub const MAX_SKIN_WEIGHTS: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkinVertex {
    pub rest_pos: Point2,
    pub uv: [f32; 2],
    pub bone_indices: [u16; MAX_SKIN_WEIGHTS],
    pub bone_weights: [f32; MAX_SKIN_WEIGHTS],
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BonePose2D {
    pub tx: f32,
    pub ty: f32,
    pub rot_rad: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub pivot: Point2,
}

impl Default for BonePose2D {
    fn default() -> Self {
        Self {
            tx: 0.0,
            ty: 0.0,
            rot_rad: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            pivot: Point2::ZERO,
        }
    }
}

impl BonePose2D {
    pub fn transform_point(&self, p: Point2) -> Point2 {
        let lx = (p.x - self.pivot.x) * self.scale_x;
        let ly = (p.y - self.pivot.y) * self.scale_y;
        let (s, c) = self.rot_rad.sin_cos();
        Point2::new(
            self.pivot.x + lx * c - ly * s + self.tx,
            self.pivot.y + lx * s + ly * c + self.ty,
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Mesh2D {
    pub vertices: Vec<SkinVertex>,
    pub indices: Vec<u32>,
}

impl Mesh2D {
    /// Generates a regular `cols x rows` triangulated quad mesh covering `[0..w] x [0..h]`.
    pub fn grid(width: f32, height: f32, cols: u32, rows: u32) -> Self {
        let cx = cols.clamp(1, 128);
        let cy = rows.clamp(1, 128);
        let stride = cx + 1;
        let mut vertices = Vec::with_capacity(((cx + 1) * (cy + 1)) as usize);
        let mut indices = Vec::with_capacity((cx * cy * 6) as usize);

        for r in 0..=cy {
            let v = r as f32 / cy as f32;
            for c in 0..=cx {
                let u = c as f32 / cx as f32;
                vertices.push(SkinVertex {
                    rest_pos: Point2::new(u * width, v * height),
                    uv: [u, v],
                    bone_indices: [0; MAX_SKIN_WEIGHTS],
                    bone_weights: [1.0, 0.0, 0.0, 0.0],
                });
            }
        }
        for r in 0..cy {
            for c in 0..cx {
                let tl = r * stride + c;
                let tr = tl + 1;
                let bl = tl + stride;
                let br = bl + 1;
                indices.extend_from_slice(&[tl, tr, bl, tr, br, bl]);
            }
        }
        Self { vertices, indices }
    }

    /// Evaluates linear-blend skinning positions for all vertices against `bones`.
    pub fn skin_positions(&self, bones: &[BonePose2D]) -> Vec<Point2> {
        let mut out = Vec::with_capacity(self.vertices.len());
        for v in &self.vertices {
            let mut acc_x = 0.0f32;
            let mut acc_y = 0.0f32;
            let mut w_sum = 0.0f32;
            for i in 0..MAX_SKIN_WEIGHTS {
                let w = v.bone_weights[i];
                if !w.is_finite() || w <= 1e-5 {
                    continue;
                }
                let idx = v.bone_indices[i] as usize;
                let Some(bone) = bones.get(idx) else {
                    continue;
                };
                let tp = bone.transform_point(v.rest_pos);
                acc_x += tp.x * w;
                acc_y += tp.y * w;
                w_sum += w;
            }
            if w_sum > 1e-5 {
                out.push(Point2::new(acc_x / w_sum, acc_y / w_sum));
            } else {
                out.push(v.rest_pos);
            }
        }
        out
    }

    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }
}

/// Computes barycentric coordinates `(u, v, w)` for point `p` inside triangle `(a, b, c)`.
pub fn barycentric(p: Point2, a: Point2, b: Point2, c: Point2) -> Option<[f32; 3]> {
    let v0x = b.x - a.x;
    let v0y = b.y - a.y;
    let v1x = c.x - a.x;
    let v1y = c.y - a.y;
    let v2x = p.x - a.x;
    let v2y = p.y - a.y;
    let denom = v0x * v1y - v1x * v0y;
    if !denom.is_finite() || denom.abs() <= 1e-6 {
        return None;
    }
    let inv = 1.0 / denom;
    let v = (v2x * v1y - v1x * v2y) * inv;
    let w = (v0x * v2y - v2x * v0y) * inv;
    let u = 1.0 - v - w;
    Some([u, v, w])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_and_skinning_translate_cleanly() {
        let mesh = Mesh2D::grid(100.0, 50.0, 4, 2);
        assert_eq!(mesh.triangle_count(), 16);
        let bone = BonePose2D {
            tx: 25.0,
            ty: -10.0,
            ..BonePose2D::default()
        };
        let skinned = mesh.skin_positions(&[bone]);
        assert!((skinned[0].x - 25.0).abs() < 1e-4);
        assert!((skinned[0].y + 10.0).abs() < 1e-4);
    }

    #[test]
    fn barycentric_at_vertices() {
        let a = Point2::new(0.0, 0.0);
        let b = Point2::new(10.0, 0.0);
        let c = Point2::new(0.0, 10.0);
        let bc = barycentric(Point2::new(2.0, 2.0), a, b, c).unwrap();
        assert!((bc[0] + bc[1] + bc[2] - 1.0).abs() < 1e-4);
        assert!(bc[0] > 0.0 && bc[1] > 0.0 && bc[2] > 0.0);
    }
}
