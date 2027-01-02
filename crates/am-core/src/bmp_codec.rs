//! Zero-dependency 32-bit RGBA BMP encoder and decoder with strict bounds checks.

/// Encodes an RGBA8 buffer (top-down row order) into a 32-bit uncompressed BMP byte vector.
pub fn encode_bmp_rgba(rgba: &[u8], width: u32, height: u32) -> Result<Vec<u8>, String> {
    if width == 0 || height == 0 || width > 16384 || height > 16384 {
        return Err(format!("invalid BMP dimensions {width}x{height}"));
    }
    let pixel_bytes = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(4))
        .ok_or("BMP size overflow")?;
    if rgba.len() < pixel_bytes {
        return Err("RGBA buffer smaller than dimensions".into());
    }
    let file_size = 54usize
        .checked_add(pixel_bytes)
        .ok_or("BMP file size overflow")?;
    let mut out = Vec::with_capacity(file_size);

    // BITMAPFILEHEADER (14 bytes)
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&(file_size as u32).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&54u32.to_le_bytes());

    // BITMAPINFOHEADER (40 bytes) — negative height indicates top-down scanlines.
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(width as i32).to_le_bytes());
    out.extend_from_slice(&(-(height as i32)).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(pixel_bytes as u32).to_le_bytes());
    out.extend_from_slice(&2835u32.to_le_bytes());
    out.extend_from_slice(&2835u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());

    // RGBA -> BGRA
    for px in rgba[..pixel_bytes].chunks_exact(4) {
        out.push(px[2]);
        out.push(px[1]);
        out.push(px[0]);
        out.push(px[3]);
    }
    Ok(out)
}

/// Decodes an uncompressed 32-bit or 24-bit BMP into `(rgba, width, height)`.
pub fn decode_bmp(bytes: &[u8]) -> Result<(Vec<u8>, u32, u32), String> {
    if bytes.len() < 54 || &bytes[0..2] != b"BM" {
        return Err("not a valid BMP header".into());
    }
    let data_offset = u32::from_le_bytes([bytes[10], bytes[11], bytes[12], bytes[13]]) as usize;
    let width_i = i32::from_le_bytes([bytes[18], bytes[19], bytes[20], bytes[21]]);
    let height_i = i32::from_le_bytes([bytes[22], bytes[23], bytes[24], bytes[25]]);
    let bpp = u16::from_le_bytes([bytes[28], bytes[29]]);
    let compression = u32::from_le_bytes([bytes[30], bytes[31], bytes[32], bytes[33]]);

    if width_i <= 0 || height_i == 0 {
        return Err("invalid BMP dimensions".into());
    }
    let top_down = height_i < 0;
    let width = width_i as u32;
    let height = height_i.unsigned_abs();
    if width > 16384 || height > 16384 {
        return Err("BMP dimensions exceed limit".into());
    }
    if compression != 0 || (bpp != 24 && bpp != 32) {
        return Err(format!(
            "unsupported BMP format (bpp={bpp}, comp={compression})"
        ));
    }

    let bpp_bytes = (bpp / 8) as usize;
    let raw_row = (width as usize).saturating_mul(bpp_bytes);
    let stride = (raw_row + 3) & !3;
    let needed = data_offset
        .checked_add(stride.saturating_mul(height as usize))
        .ok_or("BMP size overflow")?;
    if bytes.len() < needed {
        return Err("truncated BMP pixel payload".into());
    }

    let mut out = vec![0u8; (width as usize) * (height as usize) * 4];
    for y in 0..height as usize {
        let src_y = if top_down { y } else { height as usize - 1 - y };
        let row_off = data_offset + src_y * stride;
        for x in 0..width as usize {
            let si = row_off + x * bpp_bytes;
            let di = (y * width as usize + x) * 4;
            out[di] = bytes[si + 2];
            out[di + 1] = bytes[si + 1];
            out[di + 2] = bytes[si];
            out[di + 3] = if bpp == 32 { bytes[si + 3] } else { 255 };
        }
    }
    Ok((out, width, height))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bmp_roundtrip_preserves_rgba() {
        let src = vec![
            255, 0, 0, 255, 0, 255, 0, 128, 0, 0, 255, 255, 255, 255, 255, 0,
        ];
        let bmp = encode_bmp_rgba(&src, 2, 2).unwrap();
        let (dec, w, h) = decode_bmp(&bmp).unwrap();
        assert_eq!((w, h), (2, 2));
        assert_eq!(dec, src);
    }
}
