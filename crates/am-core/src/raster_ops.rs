//! RGBA8 buffer geometric transforms: flip, rotate 90/180/270, crop, and pad/letterbox.

pub fn flip_horizontal_rgba8(rgba: &mut [u8], width: usize, height: usize) {
    if width < 2 || height == 0 || rgba.len() < width * height * 4 {
        return;
    }
    for y in 0..height {
        let row = y * width * 4;
        for x in 0..width / 2 {
            let a = row + x * 4;
            let b = row + (width - 1 - x) * 4;
            for c in 0..4 {
                rgba.swap(a + c, b + c);
            }
        }
    }
}

pub fn flip_vertical_rgba8(rgba: &mut [u8], width: usize, height: usize) {
    if width == 0 || height < 2 || rgba.len() < width * height * 4 {
        return;
    }
    let row_bytes = width * 4;
    for y in 0..height / 2 {
        let a = y * row_bytes;
        let b = (height - 1 - y) * row_bytes;
        for i in 0..row_bytes {
            rgba.swap(a + i, b + i);
        }
    }
}

pub fn rotate_90_cw_rgba8(src: &[u8], width: usize, height: usize) -> (Vec<u8>, usize, usize) {
    if width == 0 || height == 0 || src.len() < width * height * 4 {
        return (Vec::new(), 0, 0);
    }
    let dst_w = height;
    let dst_h = width;
    let mut dst = vec![0u8; dst_w * dst_h * 4];
    for y in 0..height {
        for x in 0..width {
            let si = (y * width + x) * 4;
            let dx = height - 1 - y;
            let dy = x;
            let di = (dy * dst_w + dx) * 4;
            dst[di..di + 4].copy_from_slice(&src[si..si + 4]);
        }
    }
    (dst, dst_w, dst_h)
}

pub fn crop_rgba8(
    src: &[u8],
    src_w: usize,
    src_h: usize,
    crop_x: usize,
    crop_y: usize,
    crop_w: usize,
    crop_h: usize,
) -> Vec<u8> {
    if src_w == 0 || src_h == 0 || crop_w == 0 || crop_h == 0 || src.len() < src_w * src_h * 4 {
        return Vec::new();
    }
    let mut out = vec![0u8; crop_w * crop_h * 4];
    for dy in 0..crop_h {
        let sy = crop_y.saturating_add(dy);
        if sy >= src_h {
            break;
        }
        let copy_w = src_w.saturating_sub(crop_x).min(crop_w);
        if copy_w == 0 {
            continue;
        }
        let si = (sy * src_w + crop_x) * 4;
        let di = dy * crop_w * 4;
        let bytes = copy_w * 4;
        out[di..di + bytes].copy_from_slice(&src[si..si + bytes]);
    }
    out
}

pub fn premultiply_buffer_rgba8(rgba: &mut [u8]) {
    for px in rgba.chunks_exact_mut(4) {
        let a = px[3] as u32;
        px[0] = ((px[0] as u32 * a + 127) / 255) as u8;
        px[1] = ((px[1] as u32 * a + 127) / 255) as u8;
        px[2] = ((px[2] as u32 * a + 127) / 255) as u8;
    }
}

pub fn unpremultiply_buffer_rgba8(rgba: &mut [u8]) {
    for px in rgba.chunks_exact_mut(4) {
        let a = px[3] as u32;
        if a == 0 {
            px[0] = 0;
            px[1] = 0;
            px[2] = 0;
            continue;
        }
        px[0] = ((px[0] as u32 * 255 + a / 2) / a).min(255) as u8;
        px[1] = ((px[1] as u32 * 255 + a / 2) / a).min(255) as u8;
        px[2] = ((px[2] as u32 * 255 + a / 2) / a).min(255) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotate_90_four_times_returns_identity() {
        let src = vec![1, 0, 0, 255, 2, 0, 0, 255, 3, 0, 0, 255, 4, 0, 0, 255];
        let (r1, w1, h1) = rotate_90_cw_rgba8(&src, 2, 2);
        let (r2, w2, h2) = rotate_90_cw_rgba8(&r1, w1, h1);
        let (r3, w3, h3) = rotate_90_cw_rgba8(&r2, w2, h2);
        let (r4, w4, h4) = rotate_90_cw_rgba8(&r3, w3, h3);
        assert_eq!((w4, h4), (2, 2));
        assert_eq!(r4, src);
    }

    #[test]
    fn crop_extracts_subrect() {
        let src = vec![10, 0, 0, 255, 20, 0, 0, 255, 30, 0, 0, 255, 40, 0, 0, 255];
        let c = crop_rgba8(&src, 2, 2, 1, 1, 1, 1);
        assert_eq!(c, vec![40, 0, 0, 255]);
    }
}
