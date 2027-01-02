//! 2D/3D linear algebra primitives: `Vec3`, `Mat3`, `Mat4`, `Quat`, and TRS composition.

/// 3D vector used for layer positions, camera targets, and normals.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);
    pub const UNIT_X: Self = Self::new(1.0, 0.0, 0.0);
    pub const UNIT_Y: Self = Self::new(0.0, 1.0, 0.0);
    pub const UNIT_Z: Self = Self::new(0.0, 0.0, 1.0);

    #[inline]
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    #[inline]
    pub fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }

    #[inline]
    pub fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }

    #[inline]
    pub fn scale(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }

    #[inline]
    pub fn dot(self, o: Self) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    #[inline]
    pub fn cross(self, o: Self) -> Self {
        Self::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    #[inline]
    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }

    #[inline]
    pub fn normalized(self) -> Self {
        let len = self.length();
        if len <= 1e-6 || !len.is_finite() {
            Self::ZERO
        } else {
            self.scale(1.0 / len)
        }
    }

    #[inline]
    pub fn lerp(self, o: Self, t: f32) -> Self {
        Self::new(
            self.x + (o.x - self.x) * t,
            self.y + (o.y - self.y) * t,
            self.z + (o.z - self.z) * t,
        )
    }

    #[inline]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }
}

/// Unit quaternion `(x, y, z, w)` for 3D layer and camera rotations.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quat {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Default for Quat {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Quat {
    pub const IDENTITY: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 1.0,
    };

    /// Construct from an axis vector and angle in radians.
    pub fn from_axis_angle(axis: Vec3, angle_rad: f32) -> Self {
        let a = axis.normalized();
        let half = angle_rad * 0.5;
        let (s, c) = half.sin_cos();
        Self {
            x: a.x * s,
            y: a.y * s,
            z: a.z * s,
            w: c,
        }
    }

    /// Construct from Euler angles `(pitch_x, yaw_y, roll_z)` in radians (XYZ order).
    pub fn from_euler_xyz(rx: f32, ry: f32, rz: f32) -> Self {
        let qx = Self::from_axis_angle(Vec3::UNIT_X, rx);
        let qy = Self::from_axis_angle(Vec3::UNIT_Y, ry);
        let qz = Self::from_axis_angle(Vec3::UNIT_Z, rz);
        qz.mul(qy).mul(qx).normalized()
    }

    /// Multiply two quaternions (`self` applied after `other`).
    pub fn mul(self, o: Self) -> Self {
        Self {
            x: self.w * o.x + self.x * o.w + self.y * o.z - self.z * o.y,
            y: self.w * o.y - self.x * o.z + self.y * o.w + self.z * o.x,
            z: self.w * o.z + self.x * o.y - self.y * o.x + self.z * o.w,
            w: self.w * o.w - self.x * o.x - self.y * o.y - self.z * o.z,
        }
    }

    /// Normalize to unit length (returns identity on degenerate inputs).
    pub fn normalized(self) -> Self {
        let len = (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt();
        if len <= 1e-6 || !len.is_finite() {
            Self::IDENTITY
        } else {
            Self {
                x: self.x / len,
                y: self.y / len,
                z: self.z / len,
                w: self.w / len,
            }
        }
    }

    /// Spherical linear interpolation between two unit quaternions.
    pub fn slerp(self, mut other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let mut dot = self.x * other.x + self.y * other.y + self.z * other.z + self.w * other.w;
        if dot < 0.0 {
            dot = -dot;
            other = Self {
                x: -other.x,
                y: -other.y,
                z: -other.z,
                w: -other.w,
            };
        }
        if dot > 0.9995 {
            return Self {
                x: self.x + (other.x - self.x) * t,
                y: self.y + (other.y - self.y) * t,
                z: self.z + (other.z - self.z) * t,
                w: self.w + (other.w - self.w) * t,
            }
            .normalized();
        }
        let theta = dot.clamp(-1.0, 1.0).acos();
        let sin_theta = theta.sin().max(1e-6);
        let w0 = ((1.0 - t) * theta).sin() / sin_theta;
        let w1 = (t * theta).sin() / sin_theta;
        Self {
            x: self.x * w0 + other.x * w1,
            y: self.y * w0 + other.y * w1,
            z: self.z * w0 + other.z * w1,
            w: self.w * w0 + other.w * w1,
        }
        .normalized()
    }

    /// Rotate a 3D vector by this unit quaternion.
    pub fn rotate(self, v: Vec3) -> Vec3 {
        let qv = Vec3::new(self.x, self.y, self.z);
        let t = qv.cross(v).scale(2.0);
        v.add(t.scale(self.w)).add(qv.cross(t))
    }
}

/// 2D affine matrix `[a, b, c, d, tx, ty]` in column-major convention.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mat3 {
    pub m: [f32; 6],
}

impl Default for Mat3 {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Mat3 {
    pub const IDENTITY: Self = Self {
        m: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
    };

    pub fn translate(tx: f32, ty: f32) -> Self {
        Self {
            m: [1.0, 0.0, 0.0, 1.0, tx, ty],
        }
    }

    pub fn scale(sx: f32, sy: f32) -> Self {
        Self {
            m: [sx, 0.0, 0.0, sy, 0.0, 0.0],
        }
    }

    pub fn rotate(angle_rad: f32) -> Self {
        let (s, c) = angle_rad.sin_cos();
        Self {
            m: [c, s, -s, c, 0.0, 0.0],
        }
    }

    pub fn skew(kx_rad: f32, ky_rad: f32) -> Self {
        Self {
            m: [1.0, ky_rad.tan(), kx_rad.tan(), 1.0, 0.0, 0.0],
        }
    }

    /// Compose `self * rhs`.
    pub fn mul(self, rhs: Self) -> Self {
        let a = self.m;
        let b = rhs.m;
        Self {
            m: [
                a[0] * b[0] + a[2] * b[1],
                a[1] * b[0] + a[3] * b[1],
                a[0] * b[2] + a[2] * b[3],
                a[1] * b[2] + a[3] * b[3],
                a[0] * b[4] + a[2] * b[5] + a[4],
                a[1] * b[4] + a[3] * b[5] + a[5],
            ],
        }
    }

    /// Determinant of the linear 2x2 submatrix.
    pub fn determinant(self) -> f32 {
        self.m[0] * self.m[3] - self.m[1] * self.m[2]
    }

    /// Invert this affine matrix if non-singular.
    pub fn inverse(self) -> Option<Self> {
        let det = self.determinant();
        if det.abs() <= 1e-8 || !det.is_finite() {
            return None;
        }
        let inv = 1.0 / det;
        let a = self.m;
        let m0 = a[3] * inv;
        let m1 = -a[1] * inv;
        let m2 = -a[2] * inv;
        let m3 = a[0] * inv;
        let m4 = -(m0 * a[4] + m2 * a[5]);
        let m5 = -(m1 * a[4] + m3 * a[5]);
        Some(Self {
            m: [m0, m1, m2, m3, m4, m5],
        })
    }

    /// Transform a 2D point `(x, y)`.
    pub fn transform_point(self, x: f32, y: f32) -> (f32, f32) {
        (
            self.m[0] * x + self.m[2] * y + self.m[4],
            self.m[1] * x + self.m[3] * y + self.m[5],
        )
    }

    /// Build a standard layer TRS matrix around pivot `(px, py)`.
    pub fn from_trs(tx: f32, ty: f32, rot_deg: f32, sx: f32, sy: f32, px: f32, py: f32) -> Self {
        Self::translate(tx, ty)
            .mul(Self::rotate(rot_deg.to_radians()))
            .mul(Self::scale(sx, sy))
            .mul(Self::translate(-px, -py))
    }
}

/// Column-major 4x4 matrix for 3D camera projection and layer transforms.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mat4 {
    pub cols: [[f32; 4]; 4],
}

impl Default for Mat4 {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Mat4 {
    pub const IDENTITY: Self = Self {
        cols: [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ],
    };

    /// Right-handed perspective projection matrix (depth `[0, 1]`).
    pub fn perspective(fov_y_rad: f32, aspect: f32, near: f32, far: f32) -> Self {
        let fov = fov_y_rad.clamp(0.05, 3.0);
        let asp = aspect.max(1e-4);
        let n = near.max(1e-4);
        let f = far.max(n + 1e-3);
        let tan_half = (fov * 0.5).tan().max(1e-6);
        let inv_range = 1.0 / (n - f);
        Self {
            cols: [
                [1.0 / (asp * tan_half), 0.0, 0.0, 0.0],
                [0.0, 1.0 / tan_half, 0.0, 0.0],
                [0.0, 0.0, f * inv_range, -1.0],
                [0.0, 0.0, f * n * inv_range, 0.0],
            ],
        }
    }

    /// Right-handed look-at view matrix.
    pub fn look_at(eye: Vec3, target: Vec3, up: Vec3) -> Self {
        let f = target.sub(eye).normalized();
        let s = f.cross(up).normalized();
        let u = s.cross(f);
        Self {
            cols: [
                [s.x, u.x, -f.x, 0.0],
                [s.y, u.y, -f.y, 0.0],
                [s.z, u.z, -f.z, 0.0],
                [-s.dot(eye), -u.dot(eye), f.dot(eye), 1.0],
            ],
        }
    }

    /// Compose `self * rhs`.
    pub fn mul(self, rhs: Self) -> Self {
        let mut out = [[0.0f32; 4]; 4];
        for c in 0..4 {
            for r in 0..4 {
                out[c][r] = self.cols[0][r] * rhs.cols[c][0]
                    + self.cols[1][r] * rhs.cols[c][1]
                    + self.cols[2][r] * rhs.cols[c][2]
                    + self.cols[3][r] * rhs.cols[c][3];
            }
        }
        Self { cols: out }
    }

    /// Project a 3D point into homogeneous clip space and perform perspective divide.
    pub fn project_point(self, p: Vec3) -> Option<Vec3> {
        let x =
            self.cols[0][0] * p.x + self.cols[1][0] * p.y + self.cols[2][0] * p.z + self.cols[3][0];
        let y =
            self.cols[0][1] * p.x + self.cols[1][1] * p.y + self.cols[2][1] * p.z + self.cols[3][1];
        let z =
            self.cols[0][2] * p.x + self.cols[1][2] * p.y + self.cols[2][2] * p.z + self.cols[3][2];
        let w =
            self.cols[0][3] * p.x + self.cols[1][3] * p.y + self.cols[2][3] * p.z + self.cols[3][3];
        if w.abs() <= 1e-6 || !w.is_finite() {
            return None;
        }
        Some(Vec3::new(x / w, y / w, z / w))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mat3_inverse_and_trs() {
        let m = Mat3::from_trs(100.0, 50.0, 90.0, 2.0, 3.0, 10.0, 20.0);
        let inv = m.inverse().unwrap();
        let (x, y) = m.transform_point(15.0, 25.0);
        let (rx, ry) = inv.transform_point(x, y);
        assert!((rx - 15.0).abs() < 1e-3);
        assert!((ry - 25.0).abs() < 1e-3);
        assert!(Mat3::scale(0.0, 1.0).inverse().is_none());
    }

    #[test]
    fn quat_slerp_and_rotate() {
        let q = Quat::from_axis_angle(Vec3::UNIT_Z, std::f32::consts::FRAC_PI_2);
        let v = q.rotate(Vec3::UNIT_X);
        assert!(v.x.abs() < 1e-4);
        assert!((v.y - 1.0).abs() < 1e-4);
        let mid = Quat::IDENTITY.slerp(q, 0.5);
        assert!((mid.rotate(Vec3::UNIT_X).x - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-3);
    }

    #[test]
    fn mat4_perspective_projects_center() {
        let vp = Mat4::perspective(1.0, 16.0 / 9.0, 0.1, 100.0).mul(Mat4::look_at(
            Vec3::new(0.0, 0.0, 5.0),
            Vec3::ZERO,
            Vec3::UNIT_Y,
        ));
        let ndc = vp.project_point(Vec3::ZERO).unwrap();
        assert!(ndc.x.abs() < 1e-4);
        assert!(ndc.y.abs() < 1e-4);
        assert!((0.0..=1.0).contains(&ndc.z));
    }
}
