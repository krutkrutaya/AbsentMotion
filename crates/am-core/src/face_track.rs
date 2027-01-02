//! Facial landmark tracking helpers: One-Euro smoothing filter, head pose estimation,
//! blink/mouth openness ratios, and 2D mesh warp displacement.

use crate::path2d::{Point2, Rect2};

/// One-Euro adaptive low-pass filter (Casiez et al.) for jitter-free landmark tracking.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OneEuroFilter {
    pub min_cutoff: f32,
    pub beta: f32,
    pub d_cutoff: f32,
    prev_x: Option<f32>,
    prev_dx: f32,
    prev_t: Option<f32>,
}

impl Default for OneEuroFilter {
    fn default() -> Self {
        Self {
            min_cutoff: 1.2,
            beta: 0.02,
            d_cutoff: 1.0,
            prev_x: None,
            prev_dx: 0.0,
            prev_t: None,
        }
    }
}

impl OneEuroFilter {
    pub fn reset(&mut self) {
        self.prev_x = None;
        self.prev_dx = 0.0;
        self.prev_t = None;
    }

    pub fn filter(&mut self, value: f32, timestamp_sec: f32) -> f32 {
        if !value.is_finite() || !timestamp_sec.is_finite() {
            return self.prev_x.unwrap_or(0.0);
        }
        let (Some(prev_x), Some(prev_t)) = (self.prev_x, self.prev_t) else {
            self.prev_x = Some(value);
            self.prev_t = Some(timestamp_sec);
            return value;
        };
        let dt = (timestamp_sec - prev_t).max(1e-4);
        let dx = (value - prev_x) / dt;
        let a_d = alpha(dt, self.d_cutoff.max(0.01));
        let edx = a_d * dx + (1.0 - a_d) * self.prev_dx;
        let cutoff = self.min_cutoff.max(0.01) + self.beta.max(0.0) * edx.abs();
        let a = alpha(dt, cutoff);
        let out = a * value + (1.0 - a) * prev_x;
        self.prev_x = Some(out);
        self.prev_dx = edx;
        self.prev_t = Some(timestamp_sec);
        out
    }
}

fn alpha(dt: f32, cutoff: f32) -> f32 {
    let tau = 1.0 / (2.0 * std::f32::consts::PI * cutoff);
    1.0 / (1.0 + tau / dt)
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct HeadPose {
    pub yaw_deg: f32,
    pub pitch_deg: f32,
    pub roll_deg: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FaceAnchors {
    pub left_eye: Point2,
    pub right_eye: Point2,
    pub nose_tip: Point2,
    pub mouth_left: Point2,
    pub mouth_right: Point2,
    pub chin: Point2,
}

impl FaceAnchors {
    /// Estimates approximate head yaw, pitch, and roll in degrees from 2D anchors.
    pub fn estimate_pose(&self) -> HeadPose {
        let eye_dx = self.right_eye.x - self.left_eye.x;
        let eye_dy = self.right_eye.y - self.left_eye.y;
        let roll_deg = eye_dy.atan2(eye_dx).to_degrees();

        let eye_mid_x = (self.left_eye.x + self.right_eye.x) * 0.5;
        let eye_mid_y = (self.left_eye.y + self.right_eye.y) * 0.5;
        let eye_dist = (eye_dx * eye_dx + eye_dy * eye_dy).sqrt().max(1.0);

        let yaw_norm = ((self.nose_tip.x - eye_mid_x) / (eye_dist * 0.5)).clamp(-1.0, 1.0);
        let yaw_deg = yaw_norm.asin().to_degrees();

        let face_h = (self.chin.y - eye_mid_y).abs().max(1.0);
        let nose_ratio = ((self.nose_tip.y - eye_mid_y) / face_h).clamp(0.0, 1.0);
        let pitch_deg = (nose_ratio - 0.45) * 90.0;

        HeadPose {
            yaw_deg: sanitize_deg(yaw_deg),
            pitch_deg: sanitize_deg(pitch_deg),
            roll_deg: sanitize_deg(roll_deg),
        }
    }

    pub fn bounding_box(&self) -> Rect2 {
        let pts = [
            self.left_eye,
            self.right_eye,
            self.nose_tip,
            self.mouth_left,
            self.mouth_right,
            self.chin,
        ];
        let mut min_x = pts[0].x;
        let mut max_x = pts[0].x;
        let mut min_y = pts[0].y;
        let mut max_y = pts[0].y;
        for p in pts.iter().skip(1) {
            min_x = min_x.min(p.x);
            max_x = max_x.max(p.x);
            min_y = min_y.min(p.y);
            max_y = max_y.max(p.y);
        }
        Rect2 {
            min_x,
            min_y,
            max_x,
            max_y,
        }
    }
}

/// Computes Eye Aspect Ratio (EAR) from 6 ordered contour points around one eye.
pub fn eye_aspect_ratio(pts: &[Point2; 6]) -> f32 {
    let v1 = dist(pts[1], pts[5]);
    let v2 = dist(pts[2], pts[4]);
    let h = dist(pts[0], pts[3]);
    if h <= 1e-5 {
        return 0.0;
    }
    ((v1 + v2) / (2.0 * h)).clamp(0.0, 2.0)
}

/// Computes Mouth Aspect Ratio (MAR) from upper/lower inner lip and corner points.
pub fn mouth_aspect_ratio(top: Point2, bottom: Point2, left: Point2, right: Point2) -> f32 {
    let w = dist(left, right);
    if w <= 1e-5 {
        return 0.0;
    }
    (dist(top, bottom) / w).clamp(0.0, 2.0)
}

/// Smooths a sequence of 2D landmark tracks with independent X/Y One-Euro filters.
pub fn smooth_landmark_track(
    samples: &[(f32, Point2)],
    min_cutoff: f32,
    beta: f32,
) -> Vec<(f32, Point2)> {
    let mut fx = OneEuroFilter {
        min_cutoff,
        beta,
        ..OneEuroFilter::default()
    };
    let mut fy = OneEuroFilter {
        min_cutoff,
        beta,
        ..OneEuroFilter::default()
    };
    samples
        .iter()
        .map(|&(t, p)| {
            (
                t,
                Point2 {
                    x: fx.filter(p.x, t),
                    y: fy.filter(p.y, t),
                },
            )
        })
        .collect()
}

/// Applies radial bulge/pinch warp to a 2D point around `center` within `radius`.
pub fn warp_point_radial(p: Point2, center: Point2, radius: f32, strength: f32) -> Point2 {
    if !radius.is_finite() || radius <= 1e-4 || !strength.is_finite() {
        return p;
    }
    let dx = p.x - center.x;
    let dy = p.y - center.y;
    let d = (dx * dx + dy * dy).sqrt();
    if d >= radius || d <= 1e-5 {
        return p;
    }
    let norm = d / radius;
    let factor = 1.0 - strength.clamp(-0.9, 0.9) * (1.0 - norm * norm);
    Point2 {
        x: center.x + dx * factor,
        y: center.y + dy * factor,
    }
}

fn dist(a: Point2, b: Point2) -> f32 {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    (dx * dx + dy * dy).sqrt()
}

fn sanitize_deg(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(-180.0, 180.0)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pose_estimation_neutral_face_near_zero() {
        let anchors = FaceAnchors {
            left_eye: Point2 { x: 40.0, y: 40.0 },
            right_eye: Point2 { x: 80.0, y: 40.0 },
            nose_tip: Point2 { x: 60.0, y: 67.0 },
            mouth_left: Point2 { x: 46.0, y: 80.0 },
            mouth_right: Point2 { x: 74.0, y: 80.0 },
            chin: Point2 { x: 60.0, y: 100.0 },
        };
        let pose = anchors.estimate_pose();
        assert!(pose.yaw_deg.abs() < 1.0);
        assert!(pose.roll_deg.abs() < 1.0);
        assert!(pose.pitch_deg.abs() < 5.0);
    }

    #[test]
    fn one_euro_reduces_high_freq_jitter() {
        let mut f = OneEuroFilter::default();
        let mut outs = Vec::new();
        for i in 0..20 {
            let jitter = if i % 2 == 0 { 10.0 } else { -10.0 };
            outs.push(f.filter(100.0 + jitter, i as f32 * 0.033));
        }
        let max_dev = outs
            .iter()
            .skip(4)
            .map(|v| (v - 100.0).abs())
            .fold(0.0f32, f32::max);
        assert!(max_dev < 10.0);
    }
}
