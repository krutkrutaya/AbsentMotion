//! Curated 3-band EQ presets for voice, music, bass boost, and telephone effects.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EqPreset {
    pub id: &'static str,
    pub label: &'static str,
    pub low_db: f32,
    pub mid_db: f32,
    pub high_db: f32,
}

pub const EQ_PRESETS: &[EqPreset] = &[
    EqPreset {
        id: "flat",
        label: "Flat",
        low_db: 0.0,
        mid_db: 0.0,
        high_db: 0.0,
    },
    EqPreset {
        id: "bass_boost",
        label: "Bass Boost",
        low_db: 6.5,
        mid_db: -1.0,
        high_db: 0.5,
    },
    EqPreset {
        id: "vocal_clarity",
        label: "Vocal Clarity",
        low_db: -3.0,
        mid_db: 4.5,
        high_db: 2.5,
    },
    EqPreset {
        id: "bright_air",
        label: "Bright Air",
        low_db: -1.0,
        mid_db: 0.0,
        high_db: 5.5,
    },
    EqPreset {
        id: "warm_cinema",
        label: "Warm Cinema",
        low_db: 3.5,
        mid_db: 1.0,
        high_db: -2.5,
    },
    EqPreset {
        id: "telephone",
        label: "Telephone",
        low_db: -18.0,
        mid_db: 6.0,
        high_db: -18.0,
    },
    EqPreset {
        id: "muffled_underwater",
        label: "Muffled / Underwater",
        low_db: 4.0,
        mid_db: -6.0,
        high_db: -20.0,
    },
    EqPreset {
        id: "podcast",
        label: "Podcast",
        low_db: -2.0,
        mid_db: 3.0,
        high_db: 1.5,
    },
];

pub fn find_eq_preset(id: &str) -> Option<&'static EqPreset> {
    EQ_PRESETS.iter().find(|p| p.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_eq_presets() {
        assert_eq!(find_eq_preset("flat").unwrap().low_db, 0.0);
        assert!(find_eq_preset("bass_boost").unwrap().low_db > 5.0);
    }
}
