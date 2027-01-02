//! `am-ui` — Slint desktop editor UI, theme tokens, and editor view state.

pub mod editor_state;
pub mod theme;

pub use editor_state::{
    filter_effects, BlendMode, EditorPanel, HomeTab, ScreenTab, TimelineViewState, UndoStack,
};
pub use theme::{Argb, ThemePalette, ACCENT_PRESETS};

slint::include_modules!();

pub use slint::{ComponentHandle, Image, ModelRc, Rgba8Pixel, SharedPixelBuffer, VecModel};
