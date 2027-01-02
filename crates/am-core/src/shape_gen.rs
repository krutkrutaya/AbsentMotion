//! Parametric 2D vector shape polyline generators (rounded rect, polygon, star, spiral, gear, wave).

use crate::path2d::Point2;
use std::f32::consts::{PI, TAU};

/// Generates vertices for a rounded rectangle centered at `(cx, cy)`.
pub fn rounded_rect_points(
    cx: f32,
    cy: f32,
    width: f32,
    height: f32,
    radius: f32,
    corner_segments: usize,
) -> Vec<Point2> {
    let hw = (width * 0.5).max(0.0);
    let hh = (height * 0.5).max(0.0);
    let r = radius.max(0.0).min(hw).min(hh);
    let segs = corner_segments.clamp(1, 32);
    if r <= 1e-4 {
        return vec![
            Point2::new(cx - hw, cy - hh),
            Point2::new(cx + hw, cy - hh),
            Point2::new(cx + hw, cy + hh),
            Point2::new(cx - hw, cy + hh),
        ];
    }
    let corners = [
        (cx + hw - r, cy - hh + r, -PI * 0.5, 0.0),
        (cx + hw - r, cy + hh - r, 0.0, PI * 0.5),
        (cx - hw + r, cy + hh - r, PI * 0.5, PI),
        (cx - hw + r, cy - hh + r, PI, PI * 1.5),
    ];
    let mut pts = Vec::with_capacity(4 * (segs + 1));
    for (ox, oy, a0, a1) in corners {
        for i in 0..=segs {
            let t = i as f32 / segs as f32;
            let a = a0 + (a1 - a0) * t;
            pts.push(Point2::new(ox + a.cos() * r, oy + a.sin() * r));
        }
    }
    pts
}

/// Generates a regular polygon centered at `(cx, cy)` with `sides >= 3`.
pub fn regular_polygon_points(
    cx: f32,
    cy: f32,
    radius: f32,
    sides: usize,
    rot_deg: f32,
) -> Vec<Point2> {
    let n = sides.clamp(3, 256);
    let r = radius.max(0.0);
    let base = rot_deg.to_radians() - PI * 0.5;
    (0..n)
        .map(|i| {
            let a = base + (i as f32 / n as f32) * TAU;
            Point2::new(cx + a.cos() * r, cy + a.sin() * r)
        })
        .collect()
}

/// Generates a star polyline alternating between `outer_r` and `inner_r`.
pub fn star_points(
    cx: f32,
    cy: f32,
    points: usize,
    outer_r: f32,
    inner_r: f32,
    rot_deg: f32,
) -> Vec<Point2> {
    let n = points.clamp(3, 128);
    let total = n * 2;
    let base = rot_deg.to_radians() - PI * 0.5;
    (0..total)
        .map(|i| {
            let r = if i % 2 == 0 {
                outer_r.max(0.0)
            } else {
                inner_r.max(0.0)
            };
            let a = base + (i as f32 / total as f32) * TAU;
            Point2::new(cx + a.cos() * r, cy + a.sin() * r)
        })
        .collect()
}

/// Generates a mechanical gear profile with `teeth` flat-topped teeth.
pub fn gear_points(
    cx: f32,
    cy: f32,
    teeth: usize,
    inner_r: f32,
    outer_r: f32,
    tooth_ratio: f32,
) -> Vec<Point2> {
    let n = teeth.clamp(3, 96);
    let step = TAU / n as f32;
    let tr = tooth_ratio.clamp(0.15, 0.85);
    let mut pts = Vec::with_capacity(n * 4);
    for i in 0..n {
        let base = i as f32 * step;
        let a0 = base;
        let a1 = base + step * (tr * 0.4);
        let a2 = base + step * (tr * 0.6);
        let a3 = base + step * tr;
        pts.push(Point2::new(
            cx + a0.cos() * inner_r,
            cy + a0.sin() * inner_r,
        ));
        pts.push(Point2::new(
            cx + a1.cos() * outer_r,
            cy + a1.sin() * outer_r,
        ));
        pts.push(Point2::new(
            cx + a2.cos() * outer_r,
            cy + a2.sin() * outer_r,
        ));
        pts.push(Point2::new(
            cx + a3.cos() * inner_r,
            cy + a3.sin() * inner_r,
        ));
    }
    pts
}

/// Generates an Archimedean spiral centered at `(cx, cy)`.
pub fn spiral_points(
    cx: f32,
    cy: f32,
    turns: f32,
    start_r: f32,
    end_r: f32,
    samples: usize,
) -> Vec<Point2> {
    let count = samples.clamp(4, 2048);
    let t_max = turns.clamp(0.1, 32.0) * TAU;
    (0..count)
        .map(|i| {
            let u = i as f32 / (count - 1) as f32;
            let a = u * t_max;
            let r = start_r + (end_r - start_r) * u;
            Point2::new(cx + a.cos() * r, cy + a.sin() * r)
        })
        .collect()
}

/// Generates a horizontal sine wave polyline.
pub fn sine_wave_points(
    x0: f32,
    y0: f32,
    width: f32,
    amplitude: f32,
    cycles: f32,
    phase_rad: f32,
    samples: usize,
) -> Vec<Point2> {
    let count = samples.clamp(2, 1024);
    (0..count)
        .map(|i| {
            let u = i as f32 / (count - 1) as f32;
            let x = x0 + width * u;
            let y = y0 + (u * cycles * TAU + phase_rad).sin() * amplitude;
            Point2::new(x, y)
        })
        .collect()
}

/// Generates a superellipse / squircle curve (`n = 2` is ellipse, `n = 4` is classic iOS squircle).
pub fn superellipse_points(
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    n: f32,
    samples: usize,
) -> Vec<Point2> {
    let count = samples.clamp(8, 512);
    let exp = 2.0 / n.clamp(0.25, 16.0);
    (0..count)
        .map(|i| {
            let a = (i as f32 / count as f32) * TAU;
            let ca = a.cos();
            let sa = a.sin();
            let x = cx + ca.abs().powf(exp) * rx * ca.signum();
            let y = cy + sa.abs().powf(exp) * ry * sa.signum();
            Point2::new(x, y)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn polygon_star_and_gear_counts() {
        assert_eq!(regular_polygon_points(0.0, 0.0, 50.0, 6, 0.0).len(), 6);
        assert_eq!(star_points(0.0, 0.0, 5, 50.0, 25.0, 0.0).len(), 10);
        assert_eq!(gear_points(0.0, 0.0, 8, 30.0, 45.0, 0.5).len(), 32);
        assert_eq!(
            rounded_rect_points(0.0, 0.0, 100.0, 60.0, 10.0, 4).len(),
            20
        );
    }
}
