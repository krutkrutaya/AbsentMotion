//! Built-in procedural transition/UI SFX catalog descriptors.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SfxCategory {
    Whoosh,
    Impact,
    UiClick,
    Riser,
    Glitch,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SfxEntry {
    pub id: &'static str,
    pub label: &'static str,
    pub category: SfxCategory,
    pub duration_ms: u32,
    pub loopable: bool,
}

pub const BUILTIN_SFX: &[SfxEntry] = &[
    SfxEntry {
        id: "whoosh_fast",
        label: "Fast Whoosh",
        category: SfxCategory::Whoosh,
        duration_ms: 280,
        loopable: false,
    },
    SfxEntry {
        id: "whoosh_deep",
        label: "Deep Cinematic Whoosh",
        category: SfxCategory::Whoosh,
        duration_ms: 650,
        loopable: false,
    },
    SfxEntry {
        id: "impact_sub",
        label: "Sub Bass Drop",
        category: SfxCategory::Impact,
        duration_ms: 900,
        loopable: false,
    },
    SfxEntry {
        id: "impact_hit",
        label: "Punch Hit",
        category: SfxCategory::Impact,
        duration_ms: 350,
        loopable: false,
    },
    SfxEntry {
        id: "ui_pop",
        label: "Soft Pop",
        category: SfxCategory::UiClick,
        duration_ms: 90,
        loopable: false,
    },
    SfxEntry {
        id: "ui_tick",
        label: "Crisp Tick",
        category: SfxCategory::UiClick,
        duration_ms: 45,
        loopable: false,
    },
    SfxEntry {
        id: "riser_2s",
        label: "2s Tension Riser",
        category: SfxCategory::Riser,
        duration_ms: 2000,
        loopable: false,
    },
    SfxEntry {
        id: "glitch_burst",
        label: "Digital Glitch Burst",
        category: SfxCategory::Glitch,
        duration_ms: 220,
        loopable: false,
    },
];

pub fn find_sfx(id: &str) -> Option<&'static SfxEntry> {
    BUILTIN_SFX.iter().find(|s| s.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_builtin_sfx() {
        assert_eq!(find_sfx("ui_pop").unwrap().duration_ms, 90);
        assert!(BUILTIN_SFX.len() >= 8);
    }
}
