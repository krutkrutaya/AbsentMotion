//! Visual regression metrics (MAE, RMSE, PSNR, differing pixel ratio) for RGBA8 frames.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameDiffMetrics {
    pub mae: f32,
    pub rmse: f32,
    pub psnr_db: f32,
    pub max_delta: u8,
    pub diff_pixel_ratio: f32,
}

impl FrameDiffMetrics {
    pub fn is_visually_close(&self, min_psnr_db: f32) -> bool {
        self.psnr_db >= min_psnr_db
    }
}

/// Compares two RGBA8 frames of equal byte length.
pub fn compare_rgba8_frames(
    a: &[u8],
    b: &[u8],
    tolerance_u8: u8,
) -> Result<FrameDiffMetrics, String> {
    if a.len() != b.len() || a.len() % 4 != 0 {
        return Err(format!("frame size mismatch: {} vs {}", a.len(), b.len()));
    }
    if a.is_empty() {
        return Ok(FrameDiffMetrics {
            mae: 0.0,
            rmse: 0.0,
            psnr_db: 99.0,
            max_delta: 0,
            diff_pixel_ratio: 0.0,
        });
    }
    let pixels = a.len() / 4;
    let mut abs_sum = 0u64;
    let mut sq_sum = 0u64;
    let mut max_delta = 0u8;
    let mut diff_pixels = 0usize;

    for (pa, pb) in a.chunks_exact(4).zip(b.chunks_exact(4)) {
        let mut px_diff = false;
        for c in 0..4 {
            let d = pa[c].abs_diff(pb[c]);
            abs_sum += d as u64;
            sq_sum += (d as u64) * (d as u64);
            if d > max_delta {
                max_delta = d;
            }
            if d > tolerance_u8 {
                px_diff = true;
            }
        }
        if px_diff {
            diff_pixels += 1;
        }
    }

    let channels = a.len() as f64;
    let mae = (abs_sum as f64 / channels) as f32;
    let mse = sq_sum as f64 / channels;
    let rmse = mse.sqrt() as f32;
    let psnr_db = if mse <= 1e-10 {
        99.0
    } else {
        (20.0 * (255.0f64 / mse.sqrt()).log10()) as f32
    };
    Ok(FrameDiffMetrics {
        mae,
        rmse,
        psnr_db,
        max_delta,
        diff_pixel_ratio: diff_pixels as f32 / pixels as f32,
    })
}

/// Generates an amplified RGBA8 heatmap highlighting per-pixel differences between `a` and `b`.
pub fn render_diff_heatmap(a: &[u8], b: &[u8], gain: u8) -> Vec<u8> {
    let mut out = vec![0u8; a.len().min(b.len())];
    let g = gain.max(1) as u16;
    for ((pa, pb), po) in a
        .chunks_exact(4)
        .zip(b.chunks_exact(4))
        .zip(out.chunks_exact_mut(4))
    {
        let dr = pa[0].abs_diff(pb[0]) as u16;
        let dg = pa[1].abs_diff(pb[1]) as u16;
        let db = pa[2].abs_diff(pb[2]) as u16;
        let mag = ((dr.max(dg).max(db)) * g).min(255) as u8;
        po[0] = mag;
        po[1] = mag / 4;
        po[2] = 0;
        po[3] = 255;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_and_different_frames() {
        let a = vec![100, 150, 200, 255, 10, 20, 30, 255];
        let same = compare_rgba8_frames(&a, &a, 0).unwrap();
        assert_eq!(same.psnr_db, 99.0);
        assert_eq!(same.diff_pixel_ratio, 0.0);

        let b = vec![102, 150, 200, 255, 10, 20, 30, 255];
        let diff = compare_rgba8_frames(&a, &b, 1).unwrap();
        assert!(diff.is_visually_close(40.0));
        assert!((diff.diff_pixel_ratio - 0.5).abs() < 1e-4);
        assert_eq!(render_diff_heatmap(&a, &b, 8).len(), a.len());
    }
}
