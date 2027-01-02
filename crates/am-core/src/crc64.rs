//! Checksum utilities: CRC-32 (IEEE), CRC-64 (ECMA-182), and Adler-32.

const CRC32_POLY: u32 = 0xEDB8_8320;
const CRC64_ECMA_POLY: u64 = 0xC96C_5795_D787_0F42;
const ADLER_MOD: u32 = 65_521;

/// Compute IEEE 802.3 CRC-32 checksum.
pub fn crc32(data: &[u8]) -> u32 {
    crc32_update(0, data)
}

/// Continue an incremental IEEE CRC-32 checksum.
pub fn crc32_update(prev: u32, data: &[u8]) -> u32 {
    let mut crc = !prev;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (CRC32_POLY & mask);
        }
    }
    !crc
}

/// Compute ECMA-182 CRC-64 checksum.
pub fn crc64_ecma(data: &[u8]) -> u64 {
    crc64_ecma_update(0, data)
}

/// Continue an incremental ECMA-182 CRC-64 checksum.
pub fn crc64_ecma_update(prev: u64, data: &[u8]) -> u64 {
    let mut crc = !prev;
    for &b in data {
        crc ^= b as u64;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (CRC64_ECMA_POLY & mask);
        }
    }
    !crc
}

/// Compute Adler-32 checksum (used by zlib / PNG streams).
pub fn adler32(data: &[u8]) -> u32 {
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &byte in data {
        a = (a + byte as u32) % ADLER_MOD;
        b = (b + a) % ADLER_MOD;
    }
    (b << 16) | a
}

/// Return true if two digests match in constant time relative to their length.
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_standard_test_vectors() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
        let inc = crc32_update(crc32(b"1234"), b"56789");
        assert_eq!(inc, 0xCBF4_3926);
        let h1 = crc64_ecma(b"absentmotion");
        assert_ne!(h1, 0);
        assert_eq!(h1, crc64_ecma_update(crc64_ecma(b"absent"), b"motion"));
        assert!(constant_time_eq(b"abc", b"abc"));
        assert!(!constant_time_eq(b"abc", b"abd"));
    }
}
