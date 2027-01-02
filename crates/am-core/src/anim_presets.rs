//! Built-in one-click animation presets (Fade, Pop, Slide, Bounce, Shake, Pulse, Spin).

use crate::keyframe_curve::{AnimCurve, CurveKey};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimPresetKind {
    FadeIn,
    FadeOut,
    PopIn,
    SlideInLeft,
    SlideInRight,
    SlideInUp,
    SlideInDown,
    BounceIn,
    Pulse,
    Shake,
    Spin360,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AnimPresetTrack {
    pub property: &'static str,
    pub curve: AnimCurve,
}

impl AnimPresetKind {
    pub fn display_name(self) -> &'static str {
        match self {
            Self::FadeIn => "Fade In",
            Self::FadeOut => "Fade Out",
            Self::PopIn => "Pop In",
            Self::SlideInLeft => "Slide In Left",
            Self::SlideInRight => "Slide In Right",
            Self::SlideInUp => "Slide In Up",
            Self::SlideInDown => "Slide In Down",
            Self::BounceIn => "Bounce In",
            Self::Pulse => "Pulse",
            Self::Shake => "Shake",
            Self::Spin360 => "Spin 360",
        }
    }

    /// Generates normalized (`t` in `[0.0, 1.0]`) animation curves for this preset.
    pub fn build_tracks(self) -> Vec<AnimPresetTrack> {
        match self {
            Self::FadeIn => vec![AnimPresetTrack {
                property: "opacity",
                curve: AnimCurve::new(vec![CurveKey::smooth(0.0, 0.0), CurveKey::smooth(1.0, 1.0)]),
            }],
            Self::FadeOut => vec![AnimPresetTrack {
                property: "opacity",
                curve: AnimCurve::new(vec![CurveKey::smooth(0.0, 1.0), CurveKey::smooth(1.0, 0.0)]),
            }],
            Self::PopIn => vec![
                AnimPresetTrack {
                    property: "scale",
                    curve: AnimCurve::new(vec![
                        CurveKey::smooth(0.0, 0.0),
                        CurveKey::smooth(0.7, 1.15),
                        CurveKey::smooth(1.0, 1.0),
                    ]),
                },
                AnimPresetTrack {
                    property: "opacity",
                    curve: AnimCurve::new(vec![
                        CurveKey::linear(0.0, 0.0),
                        CurveKey::linear(0.35, 1.0),
                        CurveKey::linear(1.0, 1.0),
                    ]),
                },
            ],
            Self::SlideInLeft => vec![AnimPresetTrack {
                property: "offset_x",
                curve: AnimCurve::new(vec![
                    CurveKey::smooth(0.0, -320.0),
                    CurveKey::smooth(1.0, 0.0),
                ]),
            }],
            Self::SlideInRight => vec![AnimPresetTrack {
                property: "offset_x",
                curve: AnimCurve::new(vec![
                    CurveKey::smooth(0.0, 320.0),
                    CurveKey::smooth(1.0, 0.0),
                ]),
            }],
            Self::SlideInUp => vec![AnimPresetTrack {
                property: "offset_y",
                curve: AnimCurve::new(vec![
                    CurveKey::smooth(0.0, 240.0),
                    CurveKey::smooth(1.0, 0.0),
                ]),
            }],
            Self::SlideInDown => vec![AnimPresetTrack {
                property: "offset_y",
                curve: AnimCurve::new(vec![
                    CurveKey::smooth(0.0, -240.0),
                    CurveKey::smooth(1.0, 0.0),
                ]),
            }],
            Self::BounceIn => vec![AnimPresetTrack {
                property: "scale",
                curve: AnimCurve::new(vec![
                    CurveKey::smooth(0.0, 0.0),
                    CurveKey::smooth(0.45, 1.2),
                    CurveKey::smooth(0.68, 0.9),
                    CurveKey::smooth(0.84, 1.05),
                    CurveKey::smooth(1.0, 1.0),
                ]),
            }],
            Self::Pulse => vec![AnimPresetTrack {
                property: "scale",
                curve: AnimCurve::new(vec![
                    CurveKey::smooth(0.0, 1.0),
                    CurveKey::smooth(0.5, 1.12),
                    CurveKey::smooth(1.0, 1.0),
                ]),
            }],
            Self::Shake => vec![AnimPresetTrack {
                property: "offset_x",
                curve: AnimCurve::new(vec![
                    CurveKey::linear(0.0, 0.0),
                    CurveKey::linear(0.15, -18.0),
                    CurveKey::linear(0.35, 18.0),
                    CurveKey::linear(0.55, -12.0),
                    CurveKey::linear(0.75, 10.0),
                    CurveKey::linear(1.0, 0.0),
                ]),
            }],
            Self::Spin360 => vec![AnimPresetTrack {
                property: "rotation_deg",
                curve: AnimCurve::new(vec![
                    CurveKey::smooth(0.0, 0.0),
                    CurveKey::smooth(1.0, 360.0),
                ]),
            }],
        }
    }
}

pub const ALL_ANIM_PRESETS: &[AnimPresetKind] = &[
    AnimPresetKind::FadeIn,
    AnimPresetKind::FadeOut,
    AnimPresetKind::PopIn,
    AnimPresetKind::SlideInLeft,
    AnimPresetKind::SlideInRight,
    AnimPresetKind::SlideInUp,
    AnimPresetKind::SlideInDown,
    AnimPresetKind::BounceIn,
    AnimPresetKind::Pulse,
    AnimPresetKind::Shake,
    AnimPresetKind::Spin360,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_presets_produce_non_empty_tracks() {
        for preset in ALL_ANIM_PRESETS {
            let tracks = preset.build_tracks();
            assert!(!tracks.is_empty());
            assert!(tracks[0].curve.evaluate(0.5).is_finite());
        }
    }
}
