//! `am-ui` — Slint desktop editor UI, theme tokens, drawing, keyframe editor, and browser state.

pub mod drawing;
pub mod editor_state;
pub mod effect_browser;
pub mod keyframe_editor;
pub mod theme;

pub use drawing::{BrushStyle, DrawTool, DrawingSession, Stroke, StrokeBounds, StrokePoint};
pub use editor_state::{
    filter_effects, BlendMode, EditorPanel, HomeTab, ScreenTab, TimelineViewState, UndoStack,
};
pub use effect_browser::{BrowserEffect, EffectBrowserState, EffectCategory};
pub use keyframe_editor::{cubic_bezier_y, CurvePreset, EditorKeyframe, KeyframeEditor};
pub use theme::{Argb, ThemePalette, ACCENT_PRESETS};

slint::include_modules!();

pub use slint::{ComponentHandle, Image, ModelRc, Rgba8Pixel, SharedPixelBuffer, VecModel};
