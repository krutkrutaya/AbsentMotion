//! Curated creative and scientific color ramps sampled in `[0.0, 1.0]`.

use crate::color::lerp_color;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorRampKind {
    Grayscale,
    Sunset,
    Ocean,
    Cyberpunk,
    Thermal,
    NeonMint,
    Fire,
    Forest,
}

impl ColorRampKind {
    pub fn stops(self) -> &'static [(f32, u32)] {
        match self {
            Self::Grayscale => &[(0.0, 0xFF00_0000), (1.0, 0xFFFF_FFFF)],
            Self::Sunset => &[
                (0.0, 0xFF1D_1145),
                (0.4, 0xFF9C_2763),
                (0.75, 0xFFFF_6B4A),
                (1.0, 0xFFFF_D166),
            ],
            Self::Ocean => &[
                (0.0, 0xFF03_045E),
                (0.4, 0xFF00_77B6),
                (0.75, 0xFF00_B4D8),
                (1.0, 0xFFCA_F0F8),
            ],
            Self::Cyberpunk => &[
                (0.0, 0xFF0B_0C10),
                (0.45, 0xFFFF_007F),
                (0.8, 0xFF00_F5FF),
                (1.0, 0xFFFF_FFFF),
            ],
            Self::Thermal => &[
                (0.0, 0xFF00_0020),
                (0.3, 0xFF80_0080),
                (0.6, 0xFFFF_4500),
                (0.85, 0xFFFF_D700),
                (1.0, 0xFFFF_FFFF),
            ],
            Self::NeonMint => &[(0.0, 0xFF0D_1B2A), (0.5, 0xFF00_BFA6), (1.0, 0xFFB8_FFEC)],
            Self::Fire => &[
                (0.0, 0xFF12_0000),
                (0.35, 0xFFA3_0000),
                (0.7, 0xFFFF_7A00),
                (1.0, 0xFFFF_F3B0),
            ],
            Self::Forest => &[
                (0.0, 0xFF08_1C15),
                (0.45, 0xFF2D_6A4F),
                (0.8, 0xFF74_C69D),
                (1.0, 0xFFD8_F3DC),
            ],
        }
    }

    pub fn sample(self, t: f32) -> u32 {
        let stops = self.stops();
        let u = if t.is_finite() {
            t.clamp(0.0, 1.0)
        } else {
            0.0
        };
        if u <= stops[0].0 {
            return stops[0].1;
        }
        let last = stops[stops.len() - 1];
        if u >= last.0 {
            return last.1;
        }
        for pair in stops.windows(2) {
            let (p0, c0) = pair[0];
            let (p1, c1) = pair[1];
            if u >= p0 && u <= p1 {
                let local = ((u - p0) / (p1 - p0).max(1e-5)).clamp(0.0, 1.0);
                return lerp_color(c0, c1, local);
            }
        }
        last.1
    }

    pub fn to_lut_256(self) -> [u32; 256] {
        let mut out = [0u32; 256];
        for (i, slot) in out.iter_mut().enumerate() {
            *slot = self.sample(i as f32 / 255.0);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ramps_hit_endpoints_and_generate_luts() {
        assert_eq!(ColorRampKind::Grayscale.sample(0.0), 0xFF00_0000);
        assert_eq!(ColorRampKind::Grayscale.sample(1.0), 0xFFFF_FFFF);
        let lut = ColorRampKind::Sunset.to_lut_256();
        assert_eq!(lut[0], 0xFF1D_1145);
        assert_eq!(lut[255], 0xFFFF_D166);
    }
}
