//! 3D camera rig, projection, depth-of-field, frustum culling, and lighting math.
//!
//! Coordinate system: right-handed, `+X` right, `+Y` down (matching screen/Skia/AM XML),
//! `+Z` into the screen away from the viewer. Angles in degrees at the public API boundary.

use crate::math2d::{Mat4, Vec3};

const DEG_TO_RAD: f32 = std::f32::consts::PI / 180.0;
const MIN_NEAR: f32 = 0.01;
const MIN_FOV_DEG: f32 = 1.0;
const MAX_FOV_DEG: f32 = 175.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectionMode {
    Perspective,
    Orthographic,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera3D {
    pub position: Vec3,
    pub target: Vec3,
    pub up: Vec3,
    pub fov_deg: f32,
    pub near: f32,
    pub far: f32,
    pub mode: ProjectionMode,
    pub ortho_height: f32,
    pub zoom: f32,
    pub roll_deg: f32,
}

impl Default for Camera3D {
    fn default() -> Self {
        Self {
            position: Vec3::new(0.0, 0.0, -1000.0),
            target: Vec3::new(0.0, 0.0, 0.0),
            up: Vec3::new(0.0, -1.0, 0.0),
            fov_deg: 50.0,
            near: 1.0,
            far: 10000.0,
            mode: ProjectionMode::Perspective,
            ortho_height: 1080.0,
            zoom: 1.0,
            roll_deg: 0.0,
        }
    }
}

impl Camera3D {
    pub fn new(position: Vec3, target: Vec3, fov_deg: f32) -> Self {
        Self {
            position,
            target,
            fov_deg: clamp_finite(fov_deg, MIN_FOV_DEG, MAX_FOV_DEG, 50.0),
            ..Self::default()
        }
    }

    pub fn forward(&self) -> Vec3 {
        norm_or(self.target.sub(self.position), Vec3::new(0.0, 0.0, 1.0))
    }

    pub fn right(&self) -> Vec3 {
        let fwd = self.forward();
        let up = norm_or(self.up, Vec3::new(0.0, -1.0, 0.0));
        norm_or(fwd.cross(up), Vec3::new(1.0, 0.0, 0.0))
    }

    pub fn effective_up(&self) -> Vec3 {
        let fwd = self.forward();
        let base_right = self.right();
        let base_up = norm_or(base_right.cross(fwd), Vec3::new(0.0, -1.0, 0.0));
        if self.roll_deg.abs() < 1e-4 || !self.roll_deg.is_finite() {
            return base_up;
        }
        let r = self.roll_deg * DEG_TO_RAD;
        let (s, c) = r.sin_cos();
        norm_or(base_up.scale(c).add(base_right.scale(s)), base_up)
    }

    pub fn view_matrix(&self) -> Mat4 {
        let fwd = self.forward();
        let up = self.effective_up();
        let right = norm_or(fwd.cross(up), Vec3::new(1.0, 0.0, 0.0));
        let true_up = right.cross(fwd);

        let tx = -right.dot(self.position);
        let ty = -true_up.dot(self.position);
        let tz = -fwd.dot(self.position);

        Mat4 {
            cols: [
                [right.x, true_up.x, fwd.x, 0.0],
                [right.y, true_up.y, fwd.y, 0.0],
                [right.z, true_up.z, fwd.z, 0.0],
                [tx, ty, tz, 1.0],
            ],
        }
    }

    pub fn projection_matrix(&self, viewport_w: f32, viewport_h: f32) -> Mat4 {
        let w = if viewport_w.is_finite() && viewport_w > 0.0 {
            viewport_w
        } else {
            1920.0
        };
        let h = if viewport_h.is_finite() && viewport_h > 0.0 {
            viewport_h
        } else {
            1080.0
        };
        let aspect = (w / h).clamp(0.01, 100.0);
        let near = clamp_finite(self.near, MIN_NEAR, 1e6, 1.0);
        let far = clamp_finite(self.far, near + 0.1, 1e7, 10000.0);
        let zoom = clamp_finite(self.zoom, 0.01, 100.0, 1.0);

        match self.mode {
            ProjectionMode::Perspective => {
                let fov = clamp_finite(self.fov_deg, MIN_FOV_DEG, MAX_FOV_DEG, 50.0) * DEG_TO_RAD;
                let f = zoom / (fov * 0.5).tan();
                let nf = 1.0 / (far - near);
                Mat4 {
                    cols: [
                        [f / aspect, 0.0, 0.0, 0.0],
                        [0.0, f, 0.0, 0.0],
                        [0.0, 0.0, far * nf, 1.0],
                        [0.0, 0.0, -near * far * nf, 0.0],
                    ],
                }
            }
            ProjectionMode::Orthographic => {
                let half_h = (clamp_finite(self.ortho_height, 1.0, 1e6, 1080.0) * 0.5) / zoom;
                let half_w = half_h * aspect;
                let nf = 1.0 / (far - near);
                Mat4 {
                    cols: [
                        [1.0 / half_w, 0.0, 0.0, 0.0],
                        [0.0, 1.0 / half_h, 0.0, 0.0],
                        [0.0, 0.0, nf, 0.0],
                        [0.0, 0.0, -near * nf, 1.0],
                    ],
                }
            }
        }
    }

    pub fn view_projection(&self, viewport_w: f32, viewport_h: f32) -> Mat4 {
        self.projection_matrix(viewport_w, viewport_h)
            .mul(self.view_matrix())
    }

    /// Projects a world point to viewport pixel coordinates `(x, y, depth_01)`.
    /// Returns `None` if behind the camera or non-finite.
    pub fn project_point(&self, world: Vec3, viewport_w: f32, viewport_h: f32) -> Option<Vec3> {
        if !world.is_finite() || viewport_w <= 0.0 || viewport_h <= 0.0 {
            return None;
        }
        let vp = self.view_projection(viewport_w, viewport_h);
        let clip_w = vp.cols[0][3] * world.x
            + vp.cols[1][3] * world.y
            + vp.cols[2][3] * world.z
            + vp.cols[3][3];
        if !clip_w.is_finite() || clip_w <= 1e-5 {
            return None;
        }
        let ndc = vp.project_point(world)?;
        if !ndc.is_finite() {
            return None;
        }
        let sx = (ndc.x * 0.5 + 0.5) * viewport_w;
        let sy = (0.5 - ndc.y * 0.5) * viewport_h;
        if !sx.is_finite() || !sy.is_finite() {
            return None;
        }
        Some(Vec3::new(sx, sy, ndc.z))
    }

    /// Computes a world-space ray originating at the camera passing through pixel `(sx, sy)`.
    pub fn screen_ray(&self, sx: f32, sy: f32, viewport_w: f32, viewport_h: f32) -> Option<Ray3D> {
        if !sx.is_finite() || !sy.is_finite() || viewport_w <= 0.0 || viewport_h <= 0.0 {
            return None;
        }
        let ndc_x = (sx / viewport_w) * 2.0 - 1.0;
        let ndc_y = 1.0 - (sy / viewport_h) * 2.0;
        let aspect = (viewport_w / viewport_h).clamp(0.01, 100.0);
        let zoom = clamp_finite(self.zoom, 0.01, 100.0, 1.0);
        let fwd = self.forward();
        let up = self.effective_up();
        let right = norm_or(fwd.cross(up), Vec3::new(1.0, 0.0, 0.0));
        let true_up = right.cross(fwd);

        match self.mode {
            ProjectionMode::Perspective => {
                let fov = clamp_finite(self.fov_deg, MIN_FOV_DEG, MAX_FOV_DEG, 50.0) * DEG_TO_RAD;
                let tan_half = (fov * 0.5).tan() / zoom;
                let dir = fwd
                    .add(right.scale(ndc_x * aspect * tan_half))
                    .add(true_up.scale(ndc_y * tan_half))
                    .normalized();
                Some(Ray3D {
                    origin: self.position,
                    direction: dir,
                })
            }
            ProjectionMode::Orthographic => {
                let half_h = (clamp_finite(self.ortho_height, 1.0, 1e6, 1080.0) * 0.5) / zoom;
                let half_w = half_h * aspect;
                let origin = self
                    .position
                    .add(right.scale(ndc_x * half_w))
                    .add(true_up.scale(ndc_y * half_h));
                Some(Ray3D {
                    origin,
                    direction: fwd,
                })
            }
        }
    }

    /// Distance from camera plane along the view forward axis (negative = behind camera).
    pub fn signed_depth(&self, world: Vec3) -> f32 {
        world.sub(self.position).dot(self.forward())
    }

    /// Returns true if a bounding sphere lies at least partially within the view frustum.
    pub fn sphere_in_frustum(
        &self,
        center: Vec3,
        radius: f32,
        viewport_w: f32,
        viewport_h: f32,
    ) -> bool {
        if !center.is_finite() || !radius.is_finite() || radius < 0.0 {
            return false;
        }
        let depth = self.signed_depth(center);
        if depth + radius < self.near || depth - radius > self.far {
            return false;
        }
        let aspect = if viewport_h > 0.0 {
            (viewport_w / viewport_h).clamp(0.01, 100.0)
        } else {
            16.0 / 9.0
        };
        let zoom = clamp_finite(self.zoom, 0.01, 100.0, 1.0);
        let fwd = self.forward();
        let up = self.effective_up();
        let right = norm_or(fwd.cross(up), Vec3::new(1.0, 0.0, 0.0));
        let true_up = right.cross(fwd);
        let rel = center.sub(self.position);
        let x = rel.dot(right).abs();
        let y = rel.dot(true_up).abs();

        match self.mode {
            ProjectionMode::Perspective => {
                let fov = clamp_finite(self.fov_deg, MIN_FOV_DEG, MAX_FOV_DEG, 50.0) * DEG_TO_RAD;
                let tan_y = (fov * 0.5).tan() / zoom;
                let tan_x = tan_y * aspect;
                let half_h = depth.max(self.near) * tan_y + radius * (1.0 + tan_y * tan_y).sqrt();
                let half_w = depth.max(self.near) * tan_x + radius * (1.0 + tan_x * tan_x).sqrt();
                x <= half_w && y <= half_h
            }
            ProjectionMode::Orthographic => {
                let half_h = (clamp_finite(self.ortho_height, 1.0, 1e6, 1080.0) * 0.5) / zoom;
                let half_w = half_h * aspect;
                x <= half_w + radius && y <= half_h + radius
            }
        }
    }

    /// Interpolates camera position, target, FOV, and roll smoothly between two rigs.
    pub fn lerp(self, other: Self, t: f32) -> Self {
        let u = clamp_finite(t, 0.0, 1.0, 0.0);
        Self {
            position: self.position.lerp(other.position, u),
            target: self.target.lerp(other.target, u),
            up: norm_or(self.up.lerp(other.up, u), Vec3::new(0.0, -1.0, 0.0)),
            fov_deg: self.fov_deg + (other.fov_deg - self.fov_deg) * u,
            near: self.near + (other.near - self.near) * u,
            far: self.far + (other.far - self.far) * u,
            mode: if u < 0.5 { self.mode } else { other.mode },
            ortho_height: self.ortho_height + (other.ortho_height - self.ortho_height) * u,
            zoom: self.zoom + (other.zoom - self.zoom) * u,
            roll_deg: self.roll_deg + (other.roll_deg - self.roll_deg) * u,
        }
    }

    /// Orbits the camera around its target by `(yaw_deg, pitch_deg)`.
    pub fn orbit(&mut self, yaw_deg: f32, pitch_deg: f32) {
        let offset = self.position.sub(self.target);
        let radius = offset.length().max(1e-3);
        let dir = offset.scale(1.0 / radius);
        let current_yaw = dir.x.atan2(dir.z);
        let current_pitch = dir.y.clamp(-1.0, 1.0).asin();
        let next_yaw = current_yaw + yaw_deg * DEG_TO_RAD;
        let max_pitch = 89.0 * DEG_TO_RAD;
        let next_pitch = (current_pitch + pitch_deg * DEG_TO_RAD).clamp(-max_pitch, max_pitch);
        let cos_p = next_pitch.cos();
        let next_dir = Vec3::new(
            next_yaw.sin() * cos_p,
            next_pitch.sin(),
            next_yaw.cos() * cos_p,
        );
        self.position = self.target.add(next_dir.scale(radius));
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ray3D {
    pub origin: Vec3,
    pub direction: Vec3,
}

impl Ray3D {
    pub fn point_at(&self, t: f32) -> Vec3 {
        self.origin.add(self.direction.scale(t))
    }

    /// Intersects the ray with a plane defined by `plane_point` and `plane_normal`.
    pub fn intersect_plane(&self, plane_point: Vec3, plane_normal: Vec3) -> Option<(f32, Vec3)> {
        let denom = self.direction.dot(plane_normal);
        if !denom.is_finite() || denom.abs() < 1e-6 {
            return None;
        }
        let t = plane_point.sub(self.origin).dot(plane_normal) / denom;
        if !t.is_finite() || t < 0.0 {
            return None;
        }
        Some((t, self.point_at(t)))
    }

    /// Intersects the ray with a sphere; returns nearest non-negative distance.
    pub fn intersect_sphere(&self, center: Vec3, radius: f32) -> Option<f32> {
        if !radius.is_finite() || radius < 0.0 {
            return None;
        }
        let oc = self.origin.sub(center);
        let a = self.direction.dot(self.direction);
        let b = 2.0 * oc.dot(self.direction);
        let c = oc.dot(oc) - radius * radius;
        let disc = b * b - 4.0 * a * c;
        if !disc.is_finite() || disc < 0.0 || a <= 1e-6 {
            return None;
        }
        let sqrt_d = disc.sqrt();
        let t0 = (-b - sqrt_d) / (2.0 * a);
        if t0 >= 0.0 {
            return Some(t0);
        }
        let t1 = (-b + sqrt_d) / (2.0 * a);
        if t1 >= 0.0 {
            Some(t1)
        } else {
            None
        }
    }
}

/// Thin-lens depth-of-field configuration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DepthOfField {
    pub enabled: bool,
    pub focus_distance: f32,
    pub aperture_fstop: f32,
    pub focal_length_mm: f32,
    pub max_blur_px: f32,
}

impl Default for DepthOfField {
    fn default() -> Self {
        Self {
            enabled: false,
            focus_distance: 1000.0,
            aperture_fstop: 2.8,
            focal_length_mm: 50.0,
            max_blur_px: 32.0,
        }
    }
}

impl DepthOfField {
    /// Computes the Circle-of-Confusion blur radius in pixels for a fragment at `depth`.
    pub fn coc_radius_px(&self, depth: f32) -> f32 {
        if !self.enabled || !depth.is_finite() || depth <= MIN_NEAR {
            return 0.0;
        }
        let focus = clamp_finite(self.focus_distance, MIN_NEAR, 1e6, 1000.0);
        let fstop = clamp_finite(self.aperture_fstop, 0.7, 64.0, 2.8);
        let focal = clamp_finite(self.focal_length_mm, 5.0, 500.0, 50.0);
        let max_blur = clamp_finite(self.max_blur_px, 0.0, 256.0, 32.0);
        let denom = (focus - focal * 0.001).max(0.01);
        let coc = ((depth - focus).abs() / depth) * (focal / (fstop * denom));
        if !coc.is_finite() {
            0.0
        } else {
            (coc * 100.0).min(max_blur)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LightKind {
    Ambient,
    Directional {
        direction: Vec3,
    },
    Point {
        position: Vec3,
        range: f32,
    },
    Spot {
        position: Vec3,
        direction: Vec3,
        inner_angle_deg: f32,
        outer_angle_deg: f32,
        range: f32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Light3D {
    pub kind: LightKind,
    pub color: [f32; 3],
    pub intensity: f32,
    pub casts_shadows: bool,
}

impl Light3D {
    pub fn ambient(color: [f32; 3], intensity: f32) -> Self {
        Self {
            kind: LightKind::Ambient,
            color,
            intensity: clamp_finite(intensity, 0.0, 100.0, 0.2),
            casts_shadows: false,
        }
    }

    pub fn directional(direction: Vec3, color: [f32; 3], intensity: f32) -> Self {
        Self {
            kind: LightKind::Directional {
                direction: norm_or(direction, Vec3::new(0.0, 1.0, 0.5)),
            },
            color,
            intensity: clamp_finite(intensity, 0.0, 100.0, 1.0),
            casts_shadows: true,
        }
    }

    pub fn point(position: Vec3, range: f32, color: [f32; 3], intensity: f32) -> Self {
        Self {
            kind: LightKind::Point {
                position,
                range: clamp_finite(range, 1.0, 1e6, 1000.0),
            },
            color,
            intensity: clamp_finite(intensity, 0.0, 100.0, 1.0),
            casts_shadows: false,
        }
    }

    /// Evaluates Lambert + Blinn-Phong specular contribution at `pos` with unit `normal`.
    pub fn evaluate(
        &self,
        pos: Vec3,
        normal: Vec3,
        view_dir: Vec3,
        shininess: f32,
        specular_strength: f32,
    ) -> [f32; 3] {
        let n = normal.normalized();
        if n.length() <= 1e-5 {
            return [0.0; 3];
        }
        let v = norm_or(view_dir, Vec3::new(0.0, 0.0, -1.0));
        let shine = clamp_finite(shininess, 1.0, 512.0, 32.0);
        let spec_s = clamp_finite(specular_strength, 0.0, 10.0, 0.3);

        let (light_dir, attenuation) = match self.kind {
            LightKind::Ambient => {
                return [
                    self.color[0] * self.intensity,
                    self.color[1] * self.intensity,
                    self.color[2] * self.intensity,
                ];
            }
            LightKind::Directional { direction } => (
                norm_or(direction.scale(-1.0), Vec3::new(0.0, -1.0, 0.0)),
                1.0,
            ),
            LightKind::Point { position, range } => {
                let delta = position.sub(pos);
                let dist = delta.length();
                if dist <= 1e-5 || dist >= range {
                    return [0.0; 3];
                }
                let att = (1.0 - (dist / range)).clamp(0.0, 1.0);
                (delta.scale(1.0 / dist), att * att)
            }
            LightKind::Spot {
                position,
                direction,
                inner_angle_deg,
                outer_angle_deg,
                range,
            } => {
                let delta = position.sub(pos);
                let dist = delta.length();
                if dist <= 1e-5 || dist >= range {
                    return [0.0; 3];
                }
                let l = delta.scale(1.0 / dist);
                let spot_dir = norm_or(direction, Vec3::new(0.0, 0.0, 1.0));
                let cos_theta = l.scale(-1.0).dot(spot_dir);
                let cos_inner = (inner_angle_deg.clamp(0.0, 89.0) * DEG_TO_RAD).cos();
                let cos_outer = (outer_angle_deg.clamp(0.1, 90.0) * DEG_TO_RAD).cos();
                let span = (cos_inner - cos_outer).max(1e-4);
                let cone = ((cos_theta - cos_outer) / span).clamp(0.0, 1.0);
                let dist_att = (1.0 - (dist / range)).clamp(0.0, 1.0);
                (l, cone * cone * dist_att * dist_att)
            }
        };

        let ndl = n.dot(light_dir).max(0.0);
        let half_vec = norm_or(light_dir.add(v), n);
        let spec = if ndl > 0.0 {
            n.dot(half_vec).max(0.0).powf(shine) * spec_s
        } else {
            0.0
        };
        let total = (ndl + spec) * self.intensity * attenuation;
        [
            self.color[0] * total,
            self.color[1] * total,
            self.color[2] * total,
        ]
    }
}

/// Sums RGB contributions from a list of lights, clamped to non-negative finite values.
pub fn shade_surface(
    lights: &[Light3D],
    base_rgb: [f32; 3],
    pos: Vec3,
    normal: Vec3,
    view_dir: Vec3,
    shininess: f32,
    specular_strength: f32,
) -> [f32; 3] {
    let mut acc = [0.0f32; 3];
    for light in lights {
        let c = light.evaluate(pos, normal, view_dir, shininess, specular_strength);
        acc[0] += c[0];
        acc[1] += c[1];
        acc[2] += c[2];
    }
    [
        (base_rgb[0] * acc[0]).clamp(0.0, 1.0),
        (base_rgb[1] * acc[1]).clamp(0.0, 1.0),
        (base_rgb[2] * acc[2]).clamp(0.0, 1.0),
    ]
}

fn norm_or(v: Vec3, fallback: Vec3) -> Vec3 {
    let n = v.normalized();
    if n.length() <= 1e-5 {
        fallback
    } else {
        n
    }
}

fn clamp_finite(v: f32, min: f32, max: f32, fallback: f32) -> f32 {
    if v.is_finite() {
        v.clamp(min, max)
    } else {
        fallback
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_center_and_behind_camera() {
        let cam = Camera3D::default();
        let center = cam.project_point(Vec3::new(0.0, 0.0, 0.0), 1920.0, 1080.0);
        let p = center.expect("point in front should project");
        assert!((p.x - 960.0).abs() < 1.0);
        assert!((p.y - 540.0).abs() < 1.0);
        assert!(cam
            .project_point(Vec3::new(0.0, 0.0, -2000.0), 1920.0, 1080.0)
            .is_none());
    }

    #[test]
    fn ray_plane_and_sphere_intersection() {
        let cam = Camera3D::default();
        let ray = cam.screen_ray(960.0, 540.0, 1920.0, 1080.0).unwrap();
        let (_, hit) = ray
            .intersect_plane(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0))
            .unwrap();
        assert!(hit.x.abs() < 1e-2 && hit.y.abs() < 1e-2 && hit.z.abs() < 1e-2);
        let dist = ray
            .intersect_sphere(Vec3::new(0.0, 0.0, 0.0), 50.0)
            .unwrap();
        assert!((dist - 950.0).abs() < 1.0);
    }

    #[test]
    fn frustum_culling_accepts_center_and_rejects_behind() {
        let cam = Camera3D::default();
        assert!(cam.sphere_in_frustum(Vec3::new(0.0, 0.0, 0.0), 50.0, 1920.0, 1080.0));
        assert!(!cam.sphere_in_frustum(Vec3::new(0.0, 0.0, -2000.0), 50.0, 1920.0, 1080.0));
    }

    #[test]
    fn dof_zero_at_focus_plane_and_grows_away() {
        let dof = DepthOfField {
            enabled: true,
            focus_distance: 1000.0,
            ..DepthOfField::default()
        };
        assert_eq!(dof.coc_radius_px(1000.0), 0.0);
        assert!(dof.coc_radius_px(2500.0) > 0.0);
        assert!(dof.coc_radius_px(2500.0) <= dof.max_blur_px);
    }

    #[test]
    fn shade_surface_combines_ambient_and_point() {
        let lights = [
            Light3D::ambient([1.0, 1.0, 1.0], 0.1),
            Light3D::point(Vec3::new(0.0, 0.0, -100.0), 500.0, [1.0, 0.8, 0.6], 1.5),
        ];
        let out = shade_surface(
            &lights,
            [1.0, 1.0, 1.0],
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 0.0, -1.0),
            32.0,
            0.3,
        );
        assert!(out[0] > 0.1 && out[0] <= 1.0);
        assert!(out[0] >= out[2]);
    }

    #[test]
    fn orbit_preserves_distance_to_target() {
        let mut cam = Camera3D::default();
        let before = cam.position.sub(cam.target).length();
        cam.orbit(45.0, 20.0);
        let after = cam.position.sub(cam.target).length();
        assert!((before - after).abs() < 1e-2);
    }
}
