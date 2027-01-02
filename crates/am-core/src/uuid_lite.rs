//! Lightweight zero-dependency UUID v4 / deterministic ID generator for projects and layers.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UuidLite(pub [u8; 16]);

impl UuidLite {
    /// Generates a deterministic UUID v4-formatted identifier from a 64-bit seed and counter.
    pub fn from_seed(seed: u64, seq: u64) -> Self {
        let a = splitmix64(seed.wrapping_add(seq.wrapping_mul(0x9E37_79B9_7F4A_7C15)));
        let b = splitmix64(a ^ 0xBF58_476D_1CE4_E5B9);
        let mut bytes = [0u8; 16];
        bytes[0..8].copy_from_slice(&a.to_be_bytes());
        bytes[8..16].copy_from_slice(&b.to_be_bytes());
        // RFC 4122 version 4 and variant 1 bits.
        bytes[6] = (bytes[6] & 0x0F) | 0x40;
        bytes[8] = (bytes[8] & 0x3F) | 0x80;
        Self(bytes)
    }

    pub fn to_hyphenated(&self) -> String {
        let b = &self.0;
        format!(
            "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7], b[8], b[9], b[10], b[11], b[12], b[13], b[14], b[15]
        )
    }

    pub fn parse_hyphenated(input: &str) -> Option<Self> {
        let hex: String = input.trim().chars().filter(|c| *c != '-').collect();
        if hex.len() != 32 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let mut out = [0u8; 16];
        for i in 0..16 {
            out[i] = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).ok()?;
        }
        Some(Self(out))
    }

    pub fn short_id(&self) -> String {
        format!(
            "{:02x}{:02x}{:02x}{:02x}",
            self.0[0], self.0[1], self.0[2], self.0[3]
        )
    }
}

/// Fast deterministic FNV-1a 64-bit hash for stable cache keys.
pub fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uuid_roundtrip_and_version_bits() {
        let u1 = UuidLite::from_seed(12345, 0);
        let u2 = UuidLite::from_seed(12345, 1);
        assert_ne!(u1, u2);
        let s = u1.to_hyphenated();
        assert_eq!(s.len(), 36);
        assert_eq!(s.as_bytes()[14], b'4');
        assert_eq!(UuidLite::parse_hyphenated(&s), Some(u1));
    }

    #[test]
    fn fnv1a_is_deterministic() {
        assert_eq!(fnv1a_64(b"absentmotion"), fnv1a_64(b"absentmotion"));
        assert_ne!(fnv1a_64(b"a"), fnv1a_64(b"b"));
    }
}
