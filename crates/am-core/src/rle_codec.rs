//! Simple bounded PackBits-style RLE codec for compressing single-channel masks and snapshots.

/// Encodes `input` into `(count, value)` run pairs.
pub fn rle_encode(input: &[u8]) -> Vec<u8> {
    if input.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(input.len());
    let mut i = 0usize;
    while i < input.len() {
        let val = input[i];
        let mut run = 1usize;
        while i + run < input.len() && input[i + run] == val && run < 255 {
            run += 1;
        }
        out.push(run as u8);
        out.push(val);
        i += run;
    }
    out
}

/// Decodes RLE bytes produced by [`rle_encode`], rejecting outputs larger than `max_output_bytes`.
pub fn rle_decode(encoded: &[u8], max_output_bytes: usize) -> Result<Vec<u8>, String> {
    if encoded.len() % 2 != 0 {
        return Err("truncated RLE stream (odd byte count)".to_string());
    }
    let mut out = Vec::new();
    for pair in encoded.chunks_exact(2) {
        let count = pair[0] as usize;
        let val = pair[1];
        if count == 0 {
            return Err("invalid zero-length RLE run".to_string());
        }
        if out.len().saturating_add(count) > max_output_bytes {
            return Err("RLE decoded output exceeds safety limit".to_string());
        }
        out.resize(out.len() + count, val);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rle_roundtrip_and_limit() {
        let mut data = vec![0u8; 300];
        data.extend_from_slice(&[255u8; 50]);
        let enc = rle_encode(&data);
        assert!(enc.len() < 16);
        let dec = rle_decode(&enc, 1024).unwrap();
        assert_eq!(dec, data);
        assert!(rle_decode(&enc, 100).is_err());
    }
}
