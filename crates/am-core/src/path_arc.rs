//! Elliptical arc to cubic Bezier conversion and arc-based shape builders.

use crate::path2d::{Path2D, Point2};
use std::f32::consts::{PI, TAU};

/// Convert an SVG elliptical arc `(x1,y1) -> (x2,y2)` into cubic Bezier segments.
#[allow(clippy::too_many_arguments)]
pub fn svg_arc_to_cubics(
    x1: f32,
    y1: f32,
    rx_in: f32,
    ry_in: f32,
    x_axis_rotation_deg: f32,
    large_arc: bool,
    sweep: bool,
    x2: f32,
    y2: f32,
) -> Vec<[Point2; 3]> {
    if (x1 - x2).abs() < 1e-6 && (y1 - y2).abs() < 1e-6 {
        return Vec::new();
    }
    let mut rx = rx_in.abs();
    let mut ry = ry_in.abs();
    if rx < 1e-6 || ry < 1e-6 || !rx.is_finite() || !ry.is_finite() {
        return vec![[
            Point2 { x: x1, y: y1 },
            Point2 { x: x2, y: y2 },
            Point2 { x: x2, y: y2 },
        ]];
    }
    let phi = x_axis_rotation_deg.to_radians();
    let (sin_phi, cos_phi) = phi.sin_cos();

    let dx = (x1 - x2) * 0.5;
    let dy = (y1 - y2) * 0.5;
    let x1p = cos_phi * dx + sin_phi * dy;
    let y1p = -sin_phi * dx + cos_phi * dy;

    let rx_sq = rx * rx;
    let ry_sq = ry * ry;
    let x1p_sq = x1p * x1p;
    let y1p_sq = y1p * y1p;

    let lambda = x1p_sq / rx_sq + y1p_sq / ry_sq;
    if lambda > 1.0 {
        let s = lambda.sqrt();
        rx *= s;
        ry *= s;
    }

    let rx2 = rx * rx;
    let ry2 = ry * ry;
    let num = (rx2 * ry2 - rx2 * y1p_sq - ry2 * x1p_sq).max(0.0);
    let den = (rx2 * y1p_sq + ry2 * x1p_sq).max(1e-12);
    let sign = if large_arc == sweep { -1.0 } else { 1.0 };
    let coef = sign * (num / den).sqrt();
    let cxp = coef * (rx * y1p / ry);
    let cyp = coef * (-ry * x1p / rx);

    let cx = cos_phi * cxp - sin_phi * cyp + (x1 + x2) * 0.5;
    let cy = sin_phi * cxp + cos_phi * cyp + (y1 + y2) * 0.5;

    let ux = (x1p - cxp) / rx;
    let uy = (y1p - cyp) / ry;
    let vx = (-x1p - cxp) / rx;
    let vy = (-y1p - cyp) / ry;

    let theta1 = vec_angle(1.0, 0.0, ux, uy);
    let mut dtheta = vec_angle(ux, uy, vx, vy);
    if !sweep && dtheta > 0.0 {
        dtheta -= TAU;
    } else if sweep && dtheta < 0.0 {
        dtheta += TAU;
    }

    let segs = ((dtheta.abs() / (PI * 0.5)).ceil() as usize).clamp(1, 16);
    let step = dtheta / segs as f32;
    let mut out = Vec::with_capacity(segs);
    for i in 0..segs {
        let a0 = theta1 + i as f32 * step;
        let a1 = a0 + step;
        out.push(unit_arc_cubic(a0, a1, cx, cy, rx, ry, cos_phi, sin_phi));
    }
    out
}

fn vec_angle(ux: f32, uy: f32, vx: f32, vy: f32) -> f32 {
    let dot = ux * vx + uy * vy;
    let det = ux * vy - uy * vx;
    det.atan2(dot)
}

#[allow(clippy::too_many_arguments)]
fn unit_arc_cubic(
    a0: f32,
    a1: f32,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    cos_phi: f32,
    sin_phi: f32,
) -> [Point2; 3] {
    let half = (a1 - a0) * 0.5;
    let k = 4.0 / 3.0 * (half * 0.5).tan();
    let (s0, c0) = a0.sin_cos();
    let (s1, c1) = a1.sin_cos();

    let map = |px: f32, py: f32| Point2 {
        x: cx + cos_phi * px * rx - sin_phi * py * ry,
        y: cy + sin_phi * px * rx + cos_phi * py * ry,
    };
    let c1p = map(c0 - k * s0, s0 + k * c0);
    let c2p = map(c1 + k * s1, s1 - k * c1);
    let end = map(c1, s1);
    [c1p, c2p, end]
}

/// Build a circular pie/sector path centered at `(cx, cy)`.
pub fn build_pie_path(cx: f32, cy: f32, radius: f32, start_deg: f32, sweep_deg: f32) -> Path2D {
    let mut path = Path2D::new();
    let r = radius.max(0.0);
    let sweep = sweep_deg.clamp(-360.0, 360.0);
    if r <= 0.0 || sweep.abs() < 1e-4 {
        return path;
    }
    let a0 = start_deg.to_radians();
    let a1 = (start_deg + sweep).to_radians();
    let segs = ((sweep.abs() / 90.0).ceil() as usize).clamp(1, 4);
    let step = (a1 - a0) / segs as f32;

    path.move_to(cx, cy);
    path.line_to(cx + r * a0.cos(), cy + r * a0.sin());
    for i in 0..segs {
        let sa = a0 + i as f32 * step;
        let ea = sa + step;
        let [c1, c2, end] = unit_arc_cubic(sa, ea, cx, cy, r, r, 1.0, 0.0);
        path.cubic_to(c1.x, c1.y, c2.x, c2.y, end.x, end.y);
    }
    path.close();
    path
}

/// Build a ring/donut arc path between `inner_r` and `outer_r`.
pub fn build_ring_arc_path(
    cx: f32,
    cy: f32,
    inner_r: f32,
    outer_r: f32,
    start_deg: f32,
    sweep_deg: f32,
) -> Path2D {
    let mut path = Path2D::new();
    let r_out = outer_r.max(0.0);
    let r_in = inner_r.clamp(0.0, r_out);
    let sweep = sweep_deg.clamp(-360.0, 360.0);
    if r_out <= 0.0 || sweep.abs() < 1e-4 {
        return path;
    }
    let a0 = start_deg.to_radians();
    let a1 = (start_deg + sweep).to_radians();
    let segs = ((sweep.abs() / 90.0).ceil() as usize).clamp(1, 4);
    let step = (a1 - a0) / segs as f32;

    path.move_to(cx + r_out * a0.cos(), cy + r_out * a0.sin());
    for i in 0..segs {
        let sa = a0 + i as f32 * step;
        let ea = sa + step;
        let [c1, c2, end] = unit_arc_cubic(sa, ea, cx, cy, r_out, r_out, 1.0, 0.0);
        path.cubic_to(c1.x, c1.y, c2.x, c2.y, end.x, end.y);
    }
    path.line_to(cx + r_in * a1.cos(), cy + r_in * a1.sin());
    for i in 0..segs {
        let sa = a1 - i as f32 * step;
        let ea = sa - step;
        let [c1, c2, end] = unit_arc_cubic(sa, ea, cx, cy, r_in, r_in, 1.0, 0.0);
        path.cubic_to(c1.x, c1.y, c2.x, c2.y, end.x, end.y);
    }
    path.close();
    path
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::path2d::PathCmd;

    #[test]
    fn svg_arc_produces_bounded_cubics_ending_at_target() {
        let cubics = svg_arc_to_cubics(0.0, 50.0, 50.0, 50.0, 0.0, false, true, 50.0, 0.0);
        assert!(!cubics.is_empty());
        let end = cubics.last().unwrap()[2];
        assert!((end.x - 50.0).abs() < 1e-3);
        assert!(end.y.abs() < 1e-3);
    }

    #[test]
    fn pie_and_ring_paths_close_cleanly() {
        let pie = build_pie_path(100.0, 100.0, 40.0, 0.0, 90.0);
        assert!(matches!(pie.commands().last(), Some(PathCmd::Close)));
        assert!(pie.commands().len() >= 4);

        let ring = build_ring_arc_path(50.0, 50.0, 20.0, 40.0, -90.0, 180.0);
        assert!(matches!(ring.commands().last(), Some(PathCmd::Close)));
        assert!(ring.commands().len() >= 6);
    }
}
