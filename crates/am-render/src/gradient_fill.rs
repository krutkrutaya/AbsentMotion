//! Procedural linear, radial, and sweep gradient rasterizer for `FrameBuffer`.

use crate::FrameBuffer;
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GradStop {
    pub pos: f32,
    pub rgba: [u8; 4],
}

pub fn sample_stops(stops: &[GradStop], t_in: f32) -> [u8; 4] {
    if stops.is_empty() {
        return [0, 0, 0, 255];
    }
    let t = if t_in.is_finite() {
        t_in.clamp(0.0, 1.0)
    } else {
        0.0
    };
    if t <= stops[0].pos {
        return stops[0].rgba;
    }
    if t >= stops[stops.len() - 1].pos {
        return stops[stops.len() - 1].rgba;
    }
    for pair in stops.windows(2) {
        let a = pair[0];
        let b = pair[1];
        if t >= a.pos && t <= b.pos {
            let span = (b.pos - a.pos).max(1e-6);
            let u = ((t - a.pos) / span).clamp(0.0, 1.0);
            return [
                (a.rgba[0] as f32 + (b.rgba[0] as f32 - a.rgba[0] as f32) * u).round() as u8,
                (a.rgba[1] as f32 + (b.rgba[1] as f32 - a.rgba[1] as f32) * u).round() as u8,
                (a.rgba[2] as f32 + (b.rgba[2] as f32 - a.rgba[2] as f32) * u).round() as u8,
                (a.rgba[3] as f32 + (b.rgba[3] as f32 - a.rgba[3] as f32) * u).round() as u8,
            ];
        }
    }
    stops[stops.len() - 1].rgba
}

pub fn fill_linear_gradient(
    frame: &mut FrameBuffer,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    stops: &[GradStop],
) {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let len_sq = (dx * dx + dy * dy).max(1e-6);
    for y in 0..frame.height {
        for x in 0..frame.width {
            let t = ((x as f32 - x0) * dx + (y as f32 - y0) * dy) / len_sq;
            frame.set_pixel(x, y, sample_stops(stops, t));
        }
    }
}

pub fn fill_radial_gradient(
    frame: &mut FrameBuffer,
    cx: f32,
    cy: f32,
    radius: f32,
    stops: &[GradStop],
) {
    let r = radius.max(1e-6);
    for y in 0..frame.height {
        for x in 0..frame.width {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let t = (dx * dx + dy * dy).sqrt() / r;
            frame.set_pixel(x, y, sample_stops(stops, t));
        }
    }
}

pub fn fill_sweep_gradient(
    frame: &mut FrameBuffer,
    cx: f32,
    cy: f32,
    start_deg: f32,
    stops: &[GradStop],
) {
    let offset = start_deg.to_radians();
    for y in 0..frame.height {
        for x in 0..frame.width {
            let ang = (y as f32 - cy).atan2(x as f32 - cx) - offset;
            let t = ang.rem_euclid(TAU) / TAU;
            frame.set_pixel(x, y, sample_stops(stops, t));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linear_and_radial_gradients_interpolate_endpoints() {
        let stops = [
            GradStop {
                pos: 0.0,
                rgba: [255, 0, 0, 255],
            },
            GradStop {
                pos: 1.0,
                rgba: [0, 0, 255, 255],
            },
        ];
        let mut fb = FrameBuffer::new(11, 1);
        fill_linear_gradient(&mut fb, 0.0, 0.0, 10.0, 0.0, &stops);
        assert_eq!(fb.pixel(0, 0), [255, 0, 0, 255]);
        assert_eq!(fb.pixel(10, 0), [0, 0, 255, 255]);
        let mid = fb.pixel(5, 0);
        assert!((mid[0] as i32 - 128).abs() <= 2);

        let mut rad = FrameBuffer::new(9, 9);
        fill_radial_gradient(&mut rad, 4.0, 4.0, 4.0, &stops);
        assert_eq!(rad.pixel(4, 4), [255, 0, 0, 255]);
        assert_eq!(rad.pixel(8, 4), [0, 0, 255, 255]);
    }
}
