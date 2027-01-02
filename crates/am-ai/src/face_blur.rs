//! Privacy face/region anonymization using mosaic pixelation inside bounding boxes.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlurRegion {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// Applies block mosaic anonymization inside each `BlurRegion` on an RGBA8 buffer.
pub fn anonymize_regions_mosaic(
    rgba: &mut [u8],
    img_w: u32,
    img_h: u32,
    regions: &[BlurRegion],
    block_size: u32,
) {
    if img_w == 0 || img_h == 0 || rgba.len() < (img_w as usize * img_h as usize * 4) {
        return;
    }
    let bs = block_size.clamp(4, 64);
    for r in regions {
        let x0 = r.x.min(img_w);
        let y0 = r.y.min(img_h);
        let x1 = r.x.saturating_add(r.width).min(img_w);
        let y1 = r.y.saturating_add(r.height).min(img_h);
        let mut by = y0;
        while by < y1 {
            let ye = (by + bs).min(y1);
            let mut bx = x0;
            while bx < x1 {
                let xe = (bx + bs).min(x1);
                let mut sum = [0u32; 4];
                let mut cnt = 0u32;
                for y in by..ye {
                    for x in bx..xe {
                        let i = ((y * img_w + x) * 4) as usize;
                        for c in 0..4 {
                            sum[c] += rgba[i + c] as u32;
                        }
                        cnt += 1;
                    }
                }
                let avg = [
                    (sum[0] / cnt.max(1)) as u8,
                    (sum[1] / cnt.max(1)) as u8,
                    (sum[2] / cnt.max(1)) as u8,
                    (sum[3] / cnt.max(1)) as u8,
                ];
                for y in by..ye {
                    for x in bx..xe {
                        let i = ((y * img_w + x) * 4) as usize;
                        rgba[i..i + 4].copy_from_slice(&avg);
                    }
                }
                bx += bs;
            }
            by += bs;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mosaic_anonymizes_only_target_region() {
        let mut img = vec![0u8; 16 * 16 * 4];
        img[0..4].copy_from_slice(&[255, 0, 0, 255]);
        anonymize_regions_mosaic(
            &mut img,
            16,
            16,
            &[BlurRegion {
                x: 0,
                y: 0,
                width: 8,
                height: 8,
            }],
            4,
        );
        // Inside 4x4 block gets averaged.
        assert_eq!(img[(1 * 16 + 1) * 4], img[0]);
        // Outside remains zero.
        assert_eq!(img[(12 * 16 + 12) * 4], 0);
    }
}
