//! Procedural noise fields: 2D gradient noise, ridged multifractal, Worley cellular, and curl flow.

pub fn hash_u32(mut x: u32) -> u32 {
    x = (x ^ (x >> 16)).wrapping_mul(0x7feb_352d);
    x = (x ^ (x >> 15)).wrapping_mul(0x846c_a68b);
    x ^ (x >> 16)
}

fn grad2(ix: i32, iy: i32, seed: u32) -> [f32; 2] {
    let h = hash_u32(
        (ix as u32)
            .wrapping_mul(0x9E37_79B1)
            .wrapping_add((iy as u32).wrapping_mul(0x85EB_CA6B))
            .wrapping_add(seed),
    );
    let angle = (h & 0xFFFF) as f32 / 65536.0 * std::f32::consts::TAU;
    [angle.cos(), angle.sin()]
}

fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// 2D Perlin-style gradient noise returning approximately `[-1.0, 1.0]`.
pub fn gradient_noise_2d(x: f32, y: f32, seed: u32) -> f32 {
    if !x.is_finite() || !y.is_finite() {
        return 0.0;
    }
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - ix as f32;
    let fy = y - iy as f32;
    let ux = fade(fx);
    let uy = fade(fy);

    let g00 = grad2(ix, iy, seed);
    let g10 = grad2(ix + 1, iy, seed);
    let g01 = grad2(ix, iy + 1, seed);
    let g11 = grad2(ix + 1, iy + 1, seed);

    let d00 = g00[0] * fx + g00[1] * fy;
    let d10 = g10[0] * (fx - 1.0) + g10[1] * fy;
    let d01 = g01[0] * fx + g01[1] * (fy - 1.0);
    let d11 = g11[0] * (fx - 1.0) + g11[1] * (fy - 1.0);

    let top = d00 + (d10 - d00) * ux;
    let bot = d01 + (d11 - d01) * ux;
    (top + (bot - top) * uy).clamp(-1.0, 1.0)
}

/// Ridged multifractal noise returning values in `[0.0, 1.0]`.
pub fn ridged_fbm_2d(x: f32, y: f32, octaves: u8, seed: u32) -> f32 {
    let oct = octaves.clamp(1, 8);
    let mut sum = 0.0f32;
    let mut norm = 0.0f32;
    let mut amp = 1.0f32;
    let mut freq = 1.0f32;
    for i in 0..oct {
        let n = gradient_noise_2d(x * freq, y * freq, seed.wrapping_add(i as u32 * 31));
        let ridge = 1.0 - n.abs();
        sum += ridge * ridge * amp;
        norm += amp;
        amp *= 0.5;
        freq *= 2.05;
    }
    if norm > 1e-6 {
        (sum / norm).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Divergence-free 2D curl flow vector for turbulent particle displacement.
pub fn curl_noise_2d(x: f32, y: f32, seed: u32) -> [f32; 2] {
    let eps = 0.01f32;
    let dy =
        (gradient_noise_2d(x, y + eps, seed) - gradient_noise_2d(x, y - eps, seed)) / (2.0 * eps);
    let dx =
        (gradient_noise_2d(x + eps, y, seed) - gradient_noise_2d(x - eps, y, seed)) / (2.0 * eps);
    [dy, -dx]
}

/// 2D Worley (cellular) nearest-feature-point distance in `[0.0, ~1.4]`.
pub fn worley_2d(x: f32, y: f32, seed: u32) -> f32 {
    if !x.is_finite() || !y.is_finite() {
        return 0.0;
    }
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let mut best_sq = f32::INFINITY;
    for dy in -1..=1 {
        for dx in -1..=1 {
            let cx = ix.wrapping_add(dx);
            let cy = iy.wrapping_add(dy);
            let h = hash_u32(
                (cx as u32)
                    .wrapping_mul(374_761_393)
                    .wrapping_add((cy as u32).wrapping_mul(668_265_263))
                    .wrapping_add(seed),
            );
            let ox = (h & 0xFFFF) as f32 / 65536.0;
            let oy = ((h >> 16) & 0xFFFF) as f32 / 65536.0;
            let px = cx as f32 + ox - x;
            let py = cy as f32 + oy - y;
            let d2 = px * px + py * py;
            if d2 < best_sq {
                best_sq = d2;
            }
        }
    }
    best_sq.sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_fields_stay_bounded_and_finite() {
        for i in 0..10 {
            let x = i as f32 * 0.37;
            let y = i as f32 * 0.61;
            let g = gradient_noise_2d(x, y, 1);
            assert!((-1.0..=1.0).contains(&g));
            let r = ridged_fbm_2d(x, y, 4, 2);
            assert!((0.0..=1.0).contains(&r));
            let w = worley_2d(x, y, 3);
            assert!(w >= 0.0 && w < 2.0);
            let c = curl_noise_2d(x, y, 4);
            assert!(c[0].is_finite() && c[1].is_finite());
        }
    }
}
