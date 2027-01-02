//! Deterministic procedural generators: 2D value noise, FBM, gradient ramps,
//! glitch row offsets, and beat marker grids.

pub fn hash2d(ix: i32, iy: i32, seed: u32) -> f32 {
    let mut h = (ix as u32)
        .wrapping_mul(374_761_393)
        .wrapping_add((iy as u32).wrapping_mul(668_265_263))
        .wrapping_add(seed.wrapping_mul(1_442_695_041));
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^= h >> 16;
    (h & 0x00FF_FFFF) as f32 / (0x0100_0000 as f32)
}

pub fn value_noise_2d(x: f32, y: f32, seed: u32) -> f32 {
    if !x.is_finite() || !y.is_finite() {
        return 0.0;
    }
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - ix as f32;
    let fy = y - iy as f32;
    let ux = fx * fx * (3.0 - 2.0 * fx);
    let uy = fy * fy * (3.0 - 2.0 * fy);

    let v00 = hash2d(ix, iy, seed);
    let v10 = hash2d(ix + 1, iy, seed);
    let v01 = hash2d(ix, iy + 1, seed);
    let v11 = hash2d(ix + 1, iy + 1, seed);
    let top = v00 + (v10 - v00) * ux;
    let bot = v01 + (v11 - v01) * ux;
    top + (bot - top) * uy
}

pub fn fbm_2d(x: f32, y: f32, octaves: u8, lacunarity: f32, gain: f32, seed: u32) -> f32 {
    let oct = octaves.clamp(1, 8);
    let lac = if lacunarity.is_finite() {
        lacunarity.clamp(1.1, 4.0)
    } else {
        2.0
    };
    let g = if gain.is_finite() {
        gain.clamp(0.1, 0.9)
    } else {
        0.5
    };
    let mut sum = 0.0f32;
    let mut norm = 0.0f32;
    let mut amp = 1.0f32;
    let mut freq = 1.0f32;
    for i in 0..oct {
        sum += value_noise_2d(x * freq, y * freq, seed.wrapping_add(i as u32 * 97)) * amp;
        norm += amp;
        amp *= g;
        freq *= lac;
    }
    if norm > 1e-6 {
        sum / norm
    } else {
        0.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlitchSlice {
    pub y_start: u32,
    pub height: u32,
    pub x_offset_px: i32,
}

/// Generates horizontal glitch slice offsets for a frame.
pub fn generate_glitch_slices(
    frame_height: u32,
    slice_count: usize,
    max_shift_px: i32,
    seed: u32,
) -> Vec<GlitchSlice> {
    if frame_height == 0 || slice_count == 0 {
        return Vec::new();
    }
    let count = slice_count.min(256);
    let max_shift = max_shift_px.unsigned_abs().min(512) as i32;
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let y_start = (hash2d(i as i32, 1, seed) * frame_height as f32) as u32;
        let max_h = (frame_height / 6).max(4);
        let h = ((hash2d(i as i32, 2, seed) * max_h as f32) as u32).max(2);
        let shift_n = hash2d(i as i32, 3, seed) * 2.0 - 1.0;
        let x_offset_px = (shift_n * max_shift as f32).round() as i32;
        out.push(GlitchSlice {
            y_start: y_start.min(frame_height - 1),
            height: h.min(frame_height - y_start.min(frame_height - 1)),
            x_offset_px,
        });
    }
    out
}

/// Generates beat marker timestamps (in milliseconds) for a fixed BPM.
pub fn generate_beat_grid_ms(
    bpm: f32,
    duration_ms: u64,
    offset_ms: u64,
    subdivisions: u32,
) -> Vec<u64> {
    if !bpm.is_finite() || bpm < 20.0 || bpm > 400.0 || duration_ms == 0 {
        return Vec::new();
    }
    let sub = subdivisions.clamp(1, 16) as f64;
    let step_ms = 60_000.0 / (bpm as f64 * sub);
    let mut out = Vec::new();
    let mut idx = 0usize;
    while out.len() < 16_384 {
        let t = offset_ms.saturating_add((idx as f64 * step_ms).round() as u64);
        if t > duration_ms {
            break;
        }
        out.push(t);
        idx += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fbm_stays_in_unit_range() {
        for i in 0..20 {
            let v = fbm_2d(i as f32 * 0.3, i as f32 * 0.17, 4, 2.0, 0.5, 13);
            assert!((0.0..=1.0).contains(&v));
        }
    }

    #[test]
    fn beat_grid_120_bpm_every_500ms() {
        let beats = generate_beat_grid_ms(120.0, 2000, 0, 1);
        assert_eq!(beats, vec![0, 500, 1000, 1500, 2000]);
    }
}
