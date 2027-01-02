//! Tool manifest validation, capability risk scoring, and deterministic CRC32 integrity digests.

use crate::sandbox::Capability;

/// Standard IEEE 802.3 CRC32 checksum.
pub fn crc32_ieee(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

pub fn format_crc32_hex(data: &[u8]) -> String {
    format!("{:08x}", crc32_ieee(data))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RiskLevel {
    Minimal,
    Moderate,
    Elevated,
}

/// Evaluates permission risk for a tool's requested sandbox capabilities.
pub fn assess_capability_risk(caps: &[Capability]) -> RiskLevel {
    let mut score = 0u32;
    for cap in caps {
        score += match cap {
            Capability::ReadMetadata => 0,
            Capability::ReadFrame => 1,
            Capability::ReadAudio => 1,
            Capability::WriteFrame => 3,
        };
    }
    if score >= 4 {
        RiskLevel::Elevated
    } else if score >= 2 {
        RiskLevel::Moderate
    } else {
        RiskLevel::Minimal
    }
}

/// Parses a `major.minor.patch` version triple safely.
pub fn parse_semver(raw: &str) -> Option<(u32, u32, u32)> {
    let parts: Vec<&str> = raw.trim().split('.').collect();
    if parts.len() != 3 {
        return None;
    }
    Some((
        parts[0].parse().ok()?,
        parts[1].parse().ok()?,
        parts[2].parse().ok()?,
    ))
}

/// Returns true if `installed` satisfies minimum required `required`.
pub fn satisfies_min_version(installed: &str, required: &str) -> bool {
    match (parse_semver(installed), parse_semver(required)) {
        (Some(i), Some(r)) => i >= r,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc32_matches_known_vector() {
        assert_eq!(crc32_ieee(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn risk_and_semver_checks() {
        assert_eq!(
            assess_capability_risk(&[Capability::ReadMetadata]),
            RiskLevel::Minimal
        );
        assert_eq!(
            assess_capability_risk(&[Capability::ReadFrame, Capability::WriteFrame]),
            RiskLevel::Elevated
        );
        assert!(satisfies_min_version("6.2.0", "6.1.1"));
        assert!(!satisfies_min_version("6.0.9", "6.1.1"));
    }
}
