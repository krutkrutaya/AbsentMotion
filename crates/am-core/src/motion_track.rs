//! 2D feature motion tracking using bounded sum-of-absolute-differences (SAD) search.
//!
//! Ported conceptually from `shared/kotlin/app/absentmotion/editor/MotionTrack.kt`.

/// Grayscale frame view used for lightweight CPU template matching.
#[derive(Debug, Clone)]
pub struct GrayFrame<'a> {
    pub width: usize,
    pub height: usize,
    pub luma: &'a [u8],
}

impl<'a> GrayFrame<'a> {
    /// Wrap a grayscale buffer if its length matches `width * height`.
    pub fn new(width: usize, height: usize, luma: &'a [u8]) -> Option<Self> {
        let expected = width.checked_mul(height)?;
        (luma.len() >= expected).then_some(Self {
            width,
            height,
            luma: &luma[..expected],
        })
    }

    /// Read pixel luminance at `(x, y)` (returns `0` if out of bounds).
    pub fn get(&self, x: usize, y: usize) -> u8 {
        if x >= self.width || y >= self.height {
            return 0;
        }
        self.luma[y * self.width + x]
    }
}

/// One tracked position sample at `time_ms`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrackSample {
    pub time_ms: i32,
    pub x: f32,
    pub y: f32,
    pub confidence: f32,
}

/// Track a square patch centered at `(cx, cy)` from `prev` to `next` within `search_radius`.
pub fn track_patch_sad(
    prev: &GrayFrame<'_>,
    next: &GrayFrame<'_>,
    cx: isize,
    cy: isize,
    patch_radius: isize,
    search_radius: isize,
) -> (f32, f32, f32) {
    let pr = patch_radius.clamp(1, 32);
    let sr = search_radius.clamp(1, 64);

    let mut best_dx = 0isize;
    let mut best_dy = 0isize;
    let mut best_sad = u64::MAX;
    let mut pixels = 0u64;

    for dy in -sr..=sr {
        for dx in -sr..=sr {
            let mut sad = 0u64;
            let mut count = 0u64;
            for py in -pr..=pr {
                for px in -pr..=pr {
                    let sx = cx + px;
                    let sy = cy + py;
                    let tx = sx + dx;
                    let ty = sy + dy;
                    if sx < 0
                        || sy < 0
                        || tx < 0
                        || ty < 0
                        || sx as usize >= prev.width
                        || sy as usize >= prev.height
                        || tx as usize >= next.width
                        || ty as usize >= next.height
                    {
                        continue;
                    }
                    let a = prev.get(sx as usize, sy as usize) as i32;
                    let b = next.get(tx as usize, ty as usize) as i32;
                    sad += (a - b).unsigned_abs() as u64;
                    count += 1;
                }
            }
            if count > 0 && sad < best_sad {
                best_sad = sad;
                best_dx = dx;
                best_dy = dy;
                pixels = count;
            }
        }
    }

    let confidence = if pixels == 0 {
        0.0
    } else {
        let avg_err = best_sad as f32 / (pixels as f32 * 255.0);
        (1.0 - avg_err).clamp(0.0, 1.0)
    };
    ((cx + best_dx) as f32, (cy + best_dy) as f32, confidence)
}

/// Apply exponential moving-average smoothing to a sequence of [`TrackSample`]s.
pub fn smooth_track(samples: &[TrackSample], alpha: f32) -> Vec<TrackSample> {
    if samples.is_empty() {
        return Vec::new();
    }
    let a = if alpha.is_finite() {
        alpha.clamp(0.01, 1.0)
    } else {
        0.5
    };
    let mut out = Vec::with_capacity(samples.len());
    let mut sx = samples[0].x;
    let mut sy = samples[0].y;
    for &sample in samples {
        sx = sx + a * (sample.x - sx);
        sy = sy + a * (sample.y - sy);
        out.push(TrackSample {
            time_ms: sample.time_ms,
            x: sx,
            y: sy,
            confidence: sample.confidence,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sad_tracker_recovers_translation() {
        let w = 24usize;
        let h = 24usize;
        let mut prev_buf = vec![0u8; w * h];
        let mut next_buf = vec![0u8; w * h];
        // Bright 5x5 dot at (10, 10) in prev, shifted to (13, 12) in next.
        for y in 8..=12 {
            for x in 8..=12 {
                prev_buf[y * w + x] = 255;
                next_buf[(y + 2) * w + (x + 3)] = 255;
            }
        }
        let prev = GrayFrame::new(w, h, &prev_buf).unwrap();
        let next = GrayFrame::new(w, h, &next_buf).unwrap();
        let (nx, ny, conf) = track_patch_sad(&prev, &next, 10, 10, 2, 5);
        assert_eq!((nx, ny), (13.0, 12.0));
        assert!(conf > 0.99);
    }

    #[test]
    fn smooth_track_dampens_spike() {
        let raw = vec![
            TrackSample {
                time_ms: 0,
                x: 0.0,
                y: 0.0,
                confidence: 1.0,
            },
            TrackSample {
                time_ms: 33,
                x: 100.0,
                y: 0.0,
                confidence: 1.0,
            },
        ];
        let sm = smooth_track(&raw, 0.25);
        assert!((sm[1].x - 25.0).abs() < 1e-4);
    }
}
