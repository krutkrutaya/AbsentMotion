//! Procedural vector path modifiers: roughen/wiggle, zigzag, pucker & bloat, and twist.

use crate::noise_field::gradient_noise_2d;
use crate::path2d::Point2;

/// Displaces polyline vertices using smooth gradient noise along their approximate normals.
pub fn roughen_polyline(points: &[Point2], amount: f32, frequency: f32, seed: u32) -> Vec<Point2> {
    if points.len() < 2 || !amount.is_finite() || amount.abs() <= 1e-4 {
        return points.to_vec();
    }
    let freq = if frequency.is_finite() {
        frequency.clamp(0.001, 10.0)
    } else {
        0.05
    };
    let mut out = Vec::with_capacity(points.len());
    for i in 0..points.len() {
        let p = points[i];
        let prev = if i > 0 { points[i - 1] } else { p };
        let next = if i + 1 < points.len() {
            points[i + 1]
        } else {
            p
        };
        let dir = Point2::new(next.x - prev.x, next.y - prev.y).normalized();
        let n = dir.perp();
        let disp = gradient_noise_2d(p.x * freq, p.y * freq, seed) * amount;
        out.push(Point2::new(p.x + n.x * disp, p.y + n.y * disp));
    }
    out
}

/// Inserts alternating triangular ridges along each segment of a polyline.
pub fn zigzag_polyline(points: &[Point2], amplitude: f32, ridges_per_seg: usize) -> Vec<Point2> {
    if points.len() < 2 || !amplitude.is_finite() || ridges_per_seg == 0 {
        return points.to_vec();
    }
    let ridges = ridges_per_seg.clamp(1, 32);
    let mut out = Vec::with_capacity(points.len() * (ridges + 1));
    out.push(points[0]);
    for pair in points.windows(2) {
        let a = pair[0];
        let b = pair[1];
        let dir = Point2::new(b.x - a.x, b.y - a.y).normalized();
        let n = dir.perp();
        for r in 0..ridges {
            let t_mid = (r as f32 + 0.5) / ridges as f32;
            let sign = if r % 2 == 0 { 1.0 } else { -1.0 };
            let m = a.lerp(b, t_mid);
            out.push(Point2::new(
                m.x + n.x * amplitude * sign,
                m.y + n.y * amplitude * sign,
            ));
            let t_end = (r + 1) as f32 / ridges as f32;
            out.push(a.lerp(b, t_end));
        }
    }
    out
}

/// Applies radial pucker (`amount < 0`) or bloat (`amount > 0`) relative to `center`.
pub fn pucker_bloat(points: &[Point2], center: Point2, amount: f32) -> Vec<Point2> {
    if !amount.is_finite() || amount.abs() <= 1e-4 {
        return points.to_vec();
    }
    let a = amount.clamp(-0.9, 0.9);
    points
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            let dx = p.x - center.x;
            let dy = p.y - center.y;
            let mult = if i % 2 == 0 { 1.0 + a } else { 1.0 - a * 0.5 };
            Point2::new(center.x + dx * mult, center.y + dy * mult)
        })
        .collect()
}

/// Twists vertices around `center` proportionally to distance from the center.
pub fn twist_polyline(
    points: &[Point2],
    center: Point2,
    angle_deg: f32,
    max_radius: f32,
) -> Vec<Point2> {
    if !angle_deg.is_finite() || !max_radius.is_finite() || max_radius <= 1e-4 {
        return points.to_vec();
    }
    let max_rad = angle_deg.to_radians();
    points
        .iter()
        .map(|&p| {
            let dx = p.x - center.x;
            let dy = p.y - center.y;
            let d = (dx * dx + dy * dy).sqrt();
            let factor = (1.0 - (d / max_radius).clamp(0.0, 1.0)).max(0.0);
            let rot = max_rad * factor;
            let (s, c) = rot.sin_cos();
            Point2::new(center.x + dx * c - dy * s, center.y + dx * s + dy * c)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zigzag_and_roughen_preserve_finite_output() {
        let pts = vec![Point2::new(0.0, 0.0), Point2::new(100.0, 0.0)];
        let zz = zigzag_polyline(&pts, 10.0, 3);
        assert_eq!(zz.len(), 7);
        assert!(zz.iter().all(|p| p.is_finite()));
        let rg = roughen_polyline(&pts, 5.0, 0.05, 99);
        assert_eq!(rg.len(), 2);
        let tw = twist_polyline(&pts, Point2::new(50.0, 0.0), 45.0, 100.0);
        assert_eq!(tw.len(), 2);
    }
}
