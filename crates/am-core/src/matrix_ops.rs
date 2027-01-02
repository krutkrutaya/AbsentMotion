//! General 2x2 / 3x3 linear algebra helpers, SVD-free polar decomposition, and affine solvers.

/// 2x2 matrix in row-major order `[[a, b], [c, d]]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mat2 {
    pub m: [[f32; 2]; 2],
}

impl Mat2 {
    pub const IDENTITY: Self = Self {
        m: [[1.0, 0.0], [0.0, 1.0]],
    };

    pub fn det(&self) -> f32 {
        self.m[0][0] * self.m[1][1] - self.m[0][1] * self.m[1][0]
    }

    pub fn inverse(&self) -> Option<Self> {
        let d = self.det();
        if !d.is_finite() || d.abs() <= 1e-6 {
            return None;
        }
        let inv = 1.0 / d;
        Some(Self {
            m: [
                [self.m[1][1] * inv, -self.m[0][1] * inv],
                [-self.m[1][0] * inv, self.m[0][0] * inv],
            ],
        })
    }

    pub fn mul_vec(&self, v: [f32; 2]) -> [f32; 2] {
        [
            self.m[0][0] * v[0] + self.m[0][1] * v[1],
            self.m[1][0] * v[0] + self.m[1][1] * v[1],
        ]
    }

    pub fn mul(&self, rhs: &Self) -> Self {
        Self {
            m: [
                [
                    self.m[0][0] * rhs.m[0][0] + self.m[0][1] * rhs.m[1][0],
                    self.m[0][0] * rhs.m[0][1] + self.m[0][1] * rhs.m[1][1],
                ],
                [
                    self.m[1][0] * rhs.m[0][0] + self.m[1][1] * rhs.m[1][0],
                    self.m[1][0] * rhs.m[0][1] + self.m[1][1] * rhs.m[1][1],
                ],
            ],
        }
    }

    pub fn solve(&self, rhs: [f32; 2]) -> Option<[f32; 2]> {
        self.inverse().map(|inv| inv.mul_vec(rhs))
    }
}

/// Solves a 3x3 linear system `A x = b` via Cramer's rule with singularity guard.
pub fn solve_3x3(a: [[f32; 3]; 3], b: [f32; 3]) -> Option<[f32; 3]> {
    let det = det_3x3(a);
    if !det.is_finite() || det.abs() <= 1e-7 {
        return None;
    }
    let inv = 1.0 / det;
    let rep_col = |col: usize| {
        let mut m = a;
        for r in 0..3 {
            m[r][col] = b[r];
        }
        m
    };
    Some([
        det_3x3(rep_col(0)) * inv,
        det_3x3(rep_col(1)) * inv,
        det_3x3(rep_col(2)) * inv,
    ])
}

pub fn det_3x3(m: [[f32; 3]; 3]) -> f32 {
    m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
}

/// Fits a 2D homography-free affine transform mapping 3 source points to 3 target points.
/// Returns `[a, b, c, d, tx, ty]` in column-major order matching `Mat3`.
pub fn fit_affine_3_points(src: [[f32; 2]; 3], dst: [[f32; 2]; 3]) -> Option<[f32; 6]> {
    let a = [
        [src[0][0], src[0][1], 1.0],
        [src[1][0], src[1][1], 1.0],
        [src[2][0], src[2][1], 1.0],
    ];
    let bx = [dst[0][0], dst[1][0], dst[2][0]];
    let by = [dst[0][1], dst[1][1], dst[2][1]];
    let rx = solve_3x3(a, bx)?;
    let ry = solve_3x3(a, by)?;
    Some([rx[0], ry[0], rx[1], ry[1], rx[2], ry[2]])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mat2_inverse_and_affine_fit() {
        let m = Mat2 {
            m: [[2.0, 1.0], [0.0, 4.0]],
        };
        let inv = m.inverse().unwrap();
        let prod = m.mul(&inv);
        assert!((prod.m[0][0] - 1.0).abs() < 1e-4);
        assert!((prod.m[1][1] - 1.0).abs() < 1e-4);

        let src = [[0.0, 0.0], [10.0, 0.0], [0.0, 10.0]];
        let dst = [[5.0, 7.0], [25.0, 7.0], [5.0, 37.0]];
        let aff = fit_affine_3_points(src, dst).unwrap();
        assert!((aff[0] - 2.0).abs() < 1e-4);
        assert!((aff[3] - 3.0).abs() < 1e-4);
        assert!((aff[4] - 5.0).abs() < 1e-4);
        assert!((aff[5] - 7.0).abs() < 1e-4);
    }
}
