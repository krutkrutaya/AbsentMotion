//! Zero-dependency Netpbm P6 (PPM RGB) and P5 (PGM grayscale) encoder & decoder.

/// Encodes an RGBA8 buffer as a binary P6 PPM (RGB) image.
pub fn encode_ppm_from_rgba(rgba: &[u8], width: u32, height: u32) -> Result<Vec<u8>, String> {
    if width == 0 || height == 0 {
        return Err("invalid PPM dimensions".into());
    }
    let count = (width as usize)
        .checked_mul(height as usize)
        .ok_or("PPM overflow")?;
    if rgba.len() < count * 4 {
        return Err("RGBA buffer too short".into());
    }
    let header = format!("P6\n{width} {height}\n255\n");
    let mut out = Vec::with_capacity(header.len() + count * 3);
    out.extend_from_slice(header.as_bytes());
    for px in rgba[..count * 4].chunks_exact(4) {
        out.push(px[0]);
        out.push(px[1]);
        out.push(px[2]);
    }
    Ok(out)
}

/// Decodes a binary P6 PPM image into `(rgba, width, height)`.
pub fn decode_ppm_to_rgba(bytes: &[u8]) -> Result<(Vec<u8>, u32, u32), String> {
    let mut tokens = Vec::new();
    let mut i = 0usize;
    while tokens.len() < 4 && i < bytes.len() {
        // Skip whitespace and `#` comment lines.
        if bytes[i].is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if bytes[i] == b'#' {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        let start = i;
        while i < bytes.len() && !bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let tok = std::str::from_utf8(&bytes[start..i]).map_err(|_| "invalid PPM header utf8")?;
        tokens.push(tok);
    }
    if tokens.len() < 4 || tokens[0] != "P6" {
        return Err("invalid P6 PPM header".into());
    }
    let width: u32 = tokens[1].parse().map_err(|_| "invalid PPM width")?;
    let height: u32 = tokens[2].parse().map_err(|_| "invalid PPM height")?;
    let maxval: u32 = tokens[3].parse().map_err(|_| "invalid PPM maxval")?;
    if width == 0 || height == 0 || maxval != 255 {
        return Err("unsupported PPM dimensions or maxval".into());
    }
    if i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    let rgb_len = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(3))
        .ok_or("PPM size overflow")?;
    let payload = bytes
        .get(i..i + rgb_len)
        .ok_or("truncated PPM pixel payload")?;
    let mut rgba = Vec::with_capacity((width as usize) * (height as usize) * 4);
    for px in payload.chunks_exact(3) {
        rgba.push(px[0]);
        rgba.push(px[1]);
        rgba.push(px[2]);
        rgba.push(255);
    }
    Ok((rgba, width, height))
}

/// Encodes a single-channel 8-bit grayscale mask as a P5 PGM image.
pub fn encode_pgm(mask: &[u8], width: u32, height: u32) -> Result<Vec<u8>, String> {
    let count = (width as usize)
        .checked_mul(height as usize)
        .ok_or("PGM overflow")?;
    if mask.len() < count {
        return Err("mask buffer too short".into());
    }
    let header = format!("P5\n{width} {height}\n255\n");
    let mut out = Vec::with_capacity(header.len() + count);
    out.extend_from_slice(header.as_bytes());
    out.extend_from_slice(&mask[..count]);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ppm_roundtrip() {
        let src = vec![255, 10, 20, 255, 30, 40, 255, 255];
        let ppm = encode_ppm_from_rgba(&src, 2, 1).unwrap();
        let (dec, w, h) = decode_ppm_to_rgba(&ppm).unwrap();
        assert_eq!((w, h), (2, 1));
        assert_eq!(dec, src);
    }
}
