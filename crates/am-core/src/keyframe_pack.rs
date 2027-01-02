//! Compact binary serializer for numeric keyframe tracks (deterministic little-endian).

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CompactKey {
    pub time_ms: i32,
    pub value: f32,
    pub easing_id: u8,
}

const MAGIC: &[u8; 4] = b"AMKF";
const VERSION: u8 = 1;

pub fn encode_keyframes(keys: &[CompactKey]) -> Vec<u8> {
    let count = keys.len().min(u32::MAX as usize);
    let mut out = Vec::with_capacity(9 + count * 9);
    out.extend_from_slice(MAGIC);
    out.push(VERSION);
    out.extend_from_slice(&(count as u32).to_le_bytes());
    for k in keys.iter().take(count) {
        out.extend_from_slice(&k.time_ms.to_le_bytes());
        out.extend_from_slice(&k.value.to_le_bytes());
        out.push(k.easing_id);
    }
    out
}

pub fn decode_keyframes(bytes: &[u8]) -> Result<Vec<CompactKey>, String> {
    if bytes.len() < 9 {
        return Err("buffer shorter than keyframe header".into());
    }
    if &bytes[0..4] != MAGIC {
        return Err("invalid AMKF magic header".into());
    }
    if bytes[4] != VERSION {
        return Err(format!("unsupported AMKF version {}", bytes[4]));
    }
    let count = u32::from_le_bytes([bytes[5], bytes[6], bytes[7], bytes[8]]) as usize;
    if count > 100_000 {
        return Err(format!("implausible keyframe count {count}"));
    }
    let expected = 9usize
        .checked_add(count.saturating_mul(9))
        .ok_or("keyframe buffer overflow")?;
    if bytes.len() < expected {
        return Err("truncated AMKF payload".into());
    }
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let off = 9 + i * 9;
        let time_ms =
            i32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]]);
        let value = f32::from_le_bytes([
            bytes[off + 4],
            bytes[off + 5],
            bytes[off + 6],
            bytes[off + 7],
        ]);
        let easing_id = bytes[off + 8];
        if !value.is_finite() {
            return Err(format!("non-finite keyframe value at index {i}"));
        }
        out.push(CompactKey {
            time_ms,
            value,
            easing_id,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_and_decodes_keyframe_tracks() {
        let keys = vec![
            CompactKey {
                time_ms: 0,
                value: 0.0,
                easing_id: 0,
            },
            CompactKey {
                time_ms: 500,
                value: 120.5,
                easing_id: 2,
            },
            CompactKey {
                time_ms: 1000,
                value: -45.0,
                easing_id: 1,
            },
        ];
        let enc = encode_keyframes(&keys);
        assert_eq!(decode_keyframes(&enc).unwrap(), keys);
        assert!(decode_keyframes(b"BAD!").is_err());
    }
}
