//! Film grading presets (temperature, tint, fade, split-tone, vignette) over `FrameBuffer`.

use crate::FrameBuffer;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FilmGrade {
    pub temperature: f32,
    pub tint: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub fade: f32,
    pub shadow_tint: [f32; 3],
    pub highlight_tint: [f32; 3],
    pub vignette: f32,
}

impl Default for FilmGrade {
    fn default() -> Self {
        Self {
            temperature: 0.0,
            tint: 0.0,
            contrast: 1.0,
            saturation: 1.0,
            fade: 0.0,
            shadow_tint: [0.0, 0.0, 0.0],
            highlight_tint: [0.0, 0.0, 0.0],
            vignette: 0.0,
        }
    }
}

impl FilmGrade {
    pub fn teal_orange() -> Self {
        Self {
            temperature: 0.08,
            tint: -0.02,
            contrast: 1.15,
            saturation: 1.1,
            fade: 0.04,
            shadow_tint: [-0.04, 0.03, 0.07],
            highlight_tint: [0.08, 0.03, -0.05],
            vignette: 0.25,
        }
    }

    pub fn monochrome_noir() -> Self {
        Self {
            temperature: 0.0,
            tint: 0.0,
            contrast: 1.35,
            saturation: 0.0,
            fade: 0.05,
            shadow_tint: [0.0, 0.0, 0.02],
            highlight_tint: [0.02, 0.02, 0.0],
            vignette: 0.4,
        }
    }

    pub fn vintage_warm() -> Self {
        Self {
            temperature: 0.14,
            tint: 0.03,
            contrast: 0.92,
            saturation: 0.85,
            fade: 0.12,
            shadow_tint: [0.03, 0.02, -0.02],
            highlight_tint: [0.07, 0.04, -0.04],
            vignette: 0.3,
        }
    }
}

/// Apply film grading in-place to `frame`.
pub fn apply_film_grade(frame: &mut FrameBuffer, g: FilmGrade) {
    let w = frame.width.max(1) as f32;
    let h = frame.height.max(1) as f32;
    for y in 0..frame.height {
        let ny = (y as f32 / h) * 2.0 - 1.0;
        for x in 0..frame.width {
            let nx = (x as f32 / w) * 2.0 - 1.0;
            let p = frame.pixel(x, y);
            let mut r = p[0] as f32 / 255.0;
            let mut gr = p[1] as f32 / 255.0;
            let mut b = p[2] as f32 / 255.0;

            r += g.temperature * 0.2;
            b -= g.temperature * 0.2;
            gr += g.tint * 0.2;

            r = (r - 0.5) * g.contrast + 0.5;
            gr = (gr - 0.5) * g.contrast + 0.5;
            b = (b - 0.5) * g.contrast + 0.5;

            let luma = 0.2126 * r + 0.7152 * gr + 0.0722 * b;
            r = luma + (r - luma) * g.saturation;
            gr = luma + (gr - luma) * g.saturation;
            b = luma + (b - luma) * g.saturation;

            let sh = (1.0 - luma).clamp(0.0, 1.0);
            let hi = luma.clamp(0.0, 1.0);
            r += g.shadow_tint[0] * sh + g.highlight_tint[0] * hi;
            gr += g.shadow_tint[1] * sh + g.highlight_tint[1] * hi;
            b += g.shadow_tint[2] * sh + g.highlight_tint[2] * hi;

            let fade = g.fade.clamp(0.0, 0.5);
            r = r * (1.0 - fade) + fade;
            gr = gr * (1.0 - fade) + fade;
            b = b * (1.0 - fade) + fade;

            if g.vignette > 0.0 {
                let d2 = (nx * nx + ny * ny).min(2.0);
                let vig = (1.0 - d2 * 0.5 * g.vignette.clamp(0.0, 1.0)).clamp(0.0, 1.0);
                r *= vig;
                gr *= vig;
                b *= vig;
            }

            frame.set_pixel(
                x,
                y,
                [
                    (r.clamp(0.0, 1.0) * 255.0).round() as u8,
                    (gr.clamp(0.0, 1.0) * 255.0).round() as u8,
                    (b.clamp(0.0, 1.0) * 255.0).round() as u8,
                    p[3],
                ],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monochrome_grade_desaturates_pixel() {
        let mut fb = FrameBuffer::new(4, 4);
        fb.set_pixel(2, 2, [240, 40, 20, 255]);
        apply_film_grade(&mut fb, FilmGrade::monochrome_noir());
        let p = fb.pixel(2, 2);
        assert!((p[0] as i32 - p[1] as i32).abs() <= 10);
        assert!((p[1] as i32 - p[2] as i32).abs() <= 10);
    }
}
