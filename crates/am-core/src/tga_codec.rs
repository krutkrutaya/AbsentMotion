//! Zero-dependency uncompressed 32-bit RGBA Targa (`.tga`) encoder & decoder.

/// Encodes an RGBA8 buffer as an uncompressed 32-bit top-left-origin TGA image.
pub fn encode_tga_rgba(rgba: &[u8], width: u16, height: u16) -> Result<Vec<u8>, String> {
    if width == 0 || height == 0 {
        return Err("invalid TGA dimensions".into());
    }
    let count = (width as usize)
        .checked_mul(height as usize)
        .ok_or("TGA overflow")?;
    let expected = count.checked_mul(4).ok_or("TGA byte overflow")?;
    if rgba.len() < expected {
        return Err("RGBA buffer too short for TGA".into());
    }
    let mut out = Vec::with_capacity(18 + expected);
    // 18-byte TGA header
    out.push(0); // id length
    out.push(0); // color map type
    out.push(2); // uncompressed true-color
    out.extend_from_slice(&[0u8; 5]); // color map spec
    out.extend_from_slice(&0u16.to_le_bytes()); // x origin
    out.extend_from_slice(&0u16.to_le_bytes()); // y origin
    out.extend_from_slice(&width.to_le_bytes());
    out.extend_from_slice(&height.to_le_bytes());
    out.push(32); // bpp
    out.push(0x28); // top-left origin + 8 alpha bits

    // RGBA -> BGRA
    for px in rgba[..expected].chunks_exact(4) {
        out.push(px[2]);
        out.push(px[1]);
        out.push(px[0]);
        out.push(px[3]);
    }
    Ok(out)
}

/// Decodes an uncompressed 24-bit or 32-bit true-color TGA into `(rgba, width, height)`.
pub fn decode_tga(bytes: &[u8]) -> Result<(Vec<u8>, u16, u16), String> {
    if bytes.len() < 18 {
        return Err("truncated TGA header".into());
    }
    let id_len = bytes[0] as usize;
    let img_type = bytes[2];
    if img_type != 2 {
        return Err(format!("unsupported TGA image type {img_type}"));
    }
    let width = u16::from_le_bytes([bytes[12], bytes[13]]);
    let height = u16::from_le_bytes([bytes[14], bytes[15]]);
    let bpp = bytes[16];
    let desc = bytes[17];
    if width == 0 || height == 0 || (bpp != 24 && bpp != 32) {
        return Err("invalid TGA dimensions or bpp".into());
    }
    let top_down = (desc & 0x20) != 0;
    let bpp_bytes = (bpp / 8) as usize;
    let data_start = 18usize.checked_add(id_len).ok_or("TGA offset overflow")?;
    let pixel_count = (width as usize)
        .checked_mul(height as usize)
        .ok_or("TGA pixel overflow")?;
    let data_len = pixel_count
        .checked_mul(bpp_bytes)
        .ok_or("TGA payload overflow")?;
    let payload = bytes
        .get(data_start..data_start.checked_add(data_len).ok_or("TGA end overflow")?)
        .ok_or("truncated TGA pixel data")?;

    let mut out = vec![0u8; pixel_count * 4];
    for y in 0..height as usize {
        let src_y = if top_down { y } else { height as usize - 1 - y };
        for x in 0..width as usize {
            let si = (src_y * width as usize + x) * bpp_bytes;
            let di = (y * width as usize + x) * 4;
            out[di] = payload[si + 2];
            out[di + 1] = payload[si + 1];
            out[di + 2] = payload[si];
            out[di + 3] = if bpp == 32 { payload[si + 3] } else { 255 };
        }
    }
    Ok((out, width, height))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tga_roundtrip() {
        let src = vec![200, 100, 50, 255, 10, 20, 30, 128];
        let tga = encode_tga_rgba(&src, 2, 1).unwrap();
        let (dec, w, h) = decode_tga(&tga).unwrap();
        assert_eq!((w, h), (2, 1));
        assert_eq!(dec, src);
    }
}
