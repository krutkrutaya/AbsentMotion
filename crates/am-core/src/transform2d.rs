//! 2D layer transform helpers: TRS + skew matrix composition, inversion, and parent chains.

use crate::math2d::Mat3;
use crate::path2d::Point2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform2D {
    pub x: f32,
    pub y: f32,
    pub anchor_x: f32,
    pub anchor_y: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub rotation_deg: f32,
    pub skew_x_deg: f32,
    pub skew_y_deg: f32,
}

impl Default for Transform2D {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            anchor_x: 0.0,
            anchor_y: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            rotation_deg: 0.0,
            skew_x_deg: 0.0,
            skew_y_deg: 0.0,
        }
    }
}

impl Transform2D {
    pub fn to_mat3(&self) -> Mat3 {
        let sx = sanitize(self.scale_x, 1.0);
        let sy = sanitize(self.scale_y, 1.0);
        let rot = sanitize(self.rotation_deg, 0.0).to_radians();
        let skx = sanitize(self.skew_x_deg, 0.0)
            .clamp(-85.0, 85.0)
            .to_radians()
            .tan();
        let sky = sanitize(self.skew_y_deg, 0.0)
            .clamp(-85.0, 85.0)
            .to_radians()
            .tan();

        let (sin_r, cos_r) = rot.sin_cos();

        // Scale -> Skew -> Rotate
        let a00 = sx;
        let a01 = sy * skx;
        let a10 = sx * sky;
        let a11 = sy;

        let m00 = cos_r * a00 - sin_r * a10;
        let m01 = cos_r * a01 - sin_r * a11;
        let m10 = sin_r * a00 + cos_r * a10;
        let m11 = sin_r * a01 + cos_r * a11;

        let ax = sanitize(self.anchor_x, 0.0);
        let ay = sanitize(self.anchor_y, 0.0);
        let tx = sanitize(self.x, 0.0) - (m00 * ax + m01 * ay);
        let ty = sanitize(self.y, 0.0) - (m10 * ax + m11 * ay);

        Mat3 {
            m: [m00, m10, m01, m11, tx, ty],
        }
    }

    pub fn apply(&self, p: Point2) -> Point2 {
        transform_point_mat3(self.to_mat3(), p)
    }

    pub fn lerp(&self, other: &Self, t: f32) -> Self {
        let u = if t.is_finite() {
            t.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let mix = |a: f32, b: f32| a + (b - a) * u;
        Self {
            x: mix(self.x, other.x),
            y: mix(self.y, other.y),
            anchor_x: mix(self.anchor_x, other.anchor_x),
            anchor_y: mix(self.anchor_y, other.anchor_y),
            scale_x: mix(self.scale_x, other.scale_x),
            scale_y: mix(self.scale_y, other.scale_y),
            rotation_deg: mix(self.rotation_deg, other.rotation_deg),
            skew_x_deg: mix(self.skew_x_deg, other.skew_x_deg),
            skew_y_deg: mix(self.skew_y_deg, other.skew_y_deg),
        }
    }
}

/// Composes a slice of transforms from root parent (`[0]`) to child (`[len-1]`).
pub fn compose_parent_chain(chain: &[Transform2D]) -> Mat3 {
    let mut acc = Mat3::IDENTITY;
    for t in chain {
        acc = acc.mul(t.to_mat3());
    }
    acc
}

/// Maps a point from local space through a column-major `Mat3` (`[a, b, c, d, tx, ty]`).
pub fn transform_point_mat3(m: Mat3, p: Point2) -> Point2 {
    let a = m.m;
    Point2::new(
        a[0] * p.x + a[2] * p.y + a[4],
        a[1] * p.x + a[3] * p.y + a[5],
    )
}

fn sanitize(v: f32, fallback: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        fallback
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translate_scale_rotate_chain() {
        let parent = Transform2D {
            x: 100.0,
            y: 50.0,
            scale_x: 2.0,
            scale_y: 2.0,
            ..Transform2D::default()
        };
        let child = Transform2D {
            x: 20.0,
            y: 10.0,
            ..Transform2D::default()
        };
        let world = compose_parent_chain(&[parent, child]);
        let p = transform_point_mat3(world, Point2::ZERO);
        assert!((p.x - 140.0).abs() < 1e-3);
        assert!((p.y - 70.0).abs() < 1e-3);
    }
}
