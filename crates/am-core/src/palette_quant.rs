//! Median-cut RGB color palette quantization for GIF and indexed export formats.

/// Builds up to `max_colors` representative RGB entries from an RGBA8 buffer.
pub fn quantize_median_cut(rgba: &[u8], max_colors: usize) -> Vec<[u8; 3]> {
    let cap = max_colors.clamp(2, 256);
    let mut pixels: Vec<[u8; 3]> = rgba
        .chunks_exact(4)
        .filter(|px| px[3] > 16)
        .map(|px| [px[0], px[1], px[2]])
        .collect();
    if pixels.is_empty() {
        return vec![[0, 0, 0]];
    }
    // Stride-sample very large buffers to keep quantization bounded and fast.
    if pixels.len() > 16_384 {
        let step = pixels.len() / 16_384;
        pixels = pixels.into_iter().step_by(step.max(1)).collect();
    }

    let mut boxes = vec![pixels];
    while boxes.len() < cap {
        // Pick the box with the widest channel span and at least 2 pixels.
        let split_idx = boxes
            .iter()
            .enumerate()
            .filter(|(_, b)| b.len() >= 2)
            .map(|(i, b)| (i, widest_channel(b).1))
            .max_by_key(|(_, span)| *span)
            .filter(|(_, span)| *span > 0)
            .map(|(i, _)| i);

        let Some(idx) = split_idx else {
            break;
        };
        let mut target = boxes.swap_remove(idx);
        let (ch, _) = widest_channel(&target);
        target.sort_by_key(|px| px[ch]);
        let mid = target.len() / 2;
        let right = target.split_off(mid);
        boxes.push(target);
        boxes.push(right);
    }

    boxes.into_iter().map(|b| average_rgb(&b)).collect()
}

/// Returns the index of the nearest palette entry in squared RGB Euclidean distance.
pub fn nearest_palette_index(palette: &[[u8; 3]], rgb: [u8; 3]) -> usize {
    let mut best_idx = 0usize;
    let mut best_dist = u32::MAX;
    for (i, p) in palette.iter().enumerate() {
        let dr = p[0] as i32 - rgb[0] as i32;
        let dg = p[1] as i32 - rgb[1] as i32;
        let db = p[2] as i32 - rgb[2] as i32;
        let d = (dr * dr + dg * dg + db * db) as u32;
        if d < best_dist {
            best_dist = d;
            best_idx = i;
            if d == 0 {
                break;
            }
        }
    }
    best_idx
}

fn widest_channel(pixels: &[[u8; 3]]) -> (usize, u8) {
    let mut lo = [255u8; 3];
    let mut hi = [0u8; 3];
    for p in pixels {
        for c in 0..3 {
            lo[c] = lo[c].min(p[c]);
            hi[c] = hi[c].max(p[c]);
        }
    }
    let spans = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
    let mut best_ch = 0;
    if spans[1] > spans[best_ch] {
        best_ch = 1;
    }
    if spans[2] > spans[best_ch] {
        best_ch = 2;
    }
    (best_ch, spans[best_ch])
}

fn average_rgb(pixels: &[[u8; 3]]) -> [u8; 3] {
    if pixels.is_empty() {
        return [0, 0, 0];
    }
    let mut sum = [0u64; 3];
    for p in pixels {
        sum[0] += p[0] as u64;
        sum[1] += p[1] as u64;
        sum[2] += p[2] as u64;
    }
    let n = pixels.len() as u64;
    [(sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quantizes_two_dominant_colors() {
        let mut img = Vec::new();
        for _ in 0..16 {
            img.extend_from_slice(&[255, 0, 0, 255]);
        }
        for _ in 0..16 {
            img.extend_from_slice(&[0, 0, 255, 255]);
        }
        let pal = quantize_median_cut(&img, 2);
        assert_eq!(pal.len(), 2);
        let idx = nearest_palette_index(&pal, [250, 5, 5]);
        assert!(pal[idx][0] > 200);
    }
}
