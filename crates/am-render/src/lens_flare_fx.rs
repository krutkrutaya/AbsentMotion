//! Additive procedural lens flare (core glow, anamorphic streak, and ghost orbs).

use crate::FrameBuffer;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LensFlareParams {
    pub sun_x: f32,
    pub sun_y: f32,
    pub intensity: f32,
    pub radius: f32,
    pub streak_width: f32,
    pub tint: [f32; 3],
    pub ghosts: usize,
}

impl Default for LensFlareParams {
    fn default() -> Self {
        Self {
            sun_x: 0.35,
            sun_y: 0.35,
            intensity: 0.9,
            radius: 0.18,
            streak_width: 0.02,
            tint: [1.0, 0.9, 0.72],
            ghosts: 3,
        }
    }
}

/// Additively render a lens flare onto `frame`.
pub fn apply_lens_flare(frame: &mut FrameBuffer, p: LensFlareParams) {
    if frame.width == 0 || frame.height == 0 || p.intensity <= 0.0 {
        return;
    }
    let w = frame.width as f32;
    let h = frame.height as f32;
    let min_dim = w.min(h).max(1.0);
    let sx = p.sun_x * w;
    let sy = p.sun_y * h;
    let cx = w * 0.5;
    let cy = h * 0.5;
    let core_r = (p.radius.max(0.01) * min_dim).max(1.0);
    let streak_h = (p.streak_width.max(0.002) * h).max(1.0);
    let ghost_count = p.ghosts.min(8);

    let mut ghosts = Vec::with_capacity(ghost_count);
    for i in 1..=ghost_count {
        let t = i as f32 / (ghost_count as f32 + 1.0);
        let gx = sx + (cx - sx) * (1.0 + t * 1.4);
        let gy = sy + (cy - sy) * (1.0 + t * 1.4);
        let gr = core_r * (0.25 + 0.18 * (i % 3) as f32);
        ghosts.push((gx, gy, gr));
    }

    for y in 0..frame.height {
        let py = y as f32;
        for x in 0..frame.width {
            let px = x as f32;
            let dx = px - sx;
            let dy = py - sy;
            let dist = (dx * dx + dy * dy).sqrt();
            let core = (-dist * dist / (core_r * core_r * 0.35)).exp();
            let streak = (-(dy * dy) / (streak_h * streak_h)).exp()
                * (-(dx * dx) / (w * w * 0.18)).exp()
                * 0.55;
            let mut ghost_acc = 0.0f32;
            for &(gx, gy, gr) in &ghosts {
                let gdx = px - gx;
                let gdy = py - gy;
                let gd = (gdx * gdx + gdy * gdy).sqrt() / gr.max(1.0);
                if gd < 1.0 {
                    ghost_acc += (1.0 - gd * gd) * 0.22;
                }
            }
            let total = (core + streak + ghost_acc) * p.intensity;
            if total <= 1e-4 {
                continue;
            }
            let base = frame.pixel(x, y);
            let r = (base[0] as f32 + total * p.tint[0] * 255.0)
                .round()
                .clamp(0.0, 255.0) as u8;
            let g = (base[1] as f32 + total * p.tint[1] * 255.0)
                .round()
                .clamp(0.0, 255.0) as u8;
            let b = (base[2] as f32 + total * p.tint[2] * 255.0)
                .round()
                .clamp(0.0, 255.0) as u8;
            frame.set_pixel(x, y, [r, g, b, base[3]]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flare_brightens_sun_center() {
        let mut fb = FrameBuffer::new(32, 32);
        for y in 0..32 {
            for x in 0..32 {
                fb.set_pixel(x, y, [10, 10, 10, 255]);
            }
        }
        apply_lens_flare(
            &mut fb,
            LensFlareParams {
                sun_x: 0.5,
                sun_y: 0.5,
                ..Default::default()
            },
        );
        assert!(fb.pixel(16, 16)[0] > 180);
        assert!(fb.pixel(0, 0)[0] < fb.pixel(16, 16)[0]);
    }
}
