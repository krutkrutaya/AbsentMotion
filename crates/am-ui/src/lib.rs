//! `am-ui` — Slint desktop editor UI, theme tokens, drawing, keyframe editor, and browser state.

pub mod color_picker;
pub mod command_palette;
pub mod curve_editor_ui;
pub mod drawing;
pub mod editor_state;
pub mod effect_browser;
pub mod effect_stack_ui;
pub mod export_state;
pub mod gesture_state;
pub mod home_state;
pub mod i18n;
pub mod keyboard_map;
pub mod keyframe_editor;
pub mod layer_tools;
pub mod layer_tree;
pub mod media_bin_ui;
pub mod node_graph;
pub mod preview_viewport;
pub mod property_inspector;
pub mod search_rank;
pub mod split_pane;
pub mod theme;
pub mod theme_io;
pub mod timeline_ruler;
pub mod toast_queue;
pub mod tutorial;

pub use drawing::{BrushStyle, DrawTool, DrawingSession, Stroke, StrokeBounds, StrokePoint};
pub use editor_state::{
    filter_effects, BlendMode, EditorPanel, HomeTab, ScreenTab, TimelineViewState, UndoStack,
};
pub use effect_browser::{BrowserEffect, EffectBrowserState, EffectCategory};
pub use export_state::{ExportDialogState, ExportFormatTab, ResolutionOption};
pub use home_state::{HomeBrowserState, HomeProjectEntry, ProjectSort};
pub use keyframe_editor::{cubic_bezier_y, CurvePreset, EditorKeyframe, KeyframeEditor};
pub use layer_tools::{
    align_layers, distribute_layers, AlignOp, DistributeOp, LayerBox, LayerSelection, MaskMode,
};
pub use theme::{Argb, ThemePalette, ACCENT_PRESETS};

slint::include_modules!();

pub use slint::{ComponentHandle, Image, ModelRc, Rgba8Pixel, SharedPixelBuffer, VecModel};
