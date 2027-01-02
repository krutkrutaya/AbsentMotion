//! UI-facing editor state models: panels, screen tabs, undo/redo history, and timeline view.
//!
//! Mirrors the core state structures from `shared/kotlin/app/absentmotion/editor/EditorState.kt`.

/// Active top-level screen inside `AppWindow`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScreenTab {
    Home,
    #[default]
    Editor,
    Export,
}

impl ScreenTab {
    /// Parse a Slint screen selector string.
    pub fn parse(s: &str) -> Self {
        match s {
            "home" => Self::Home,
            "export" => Self::Export,
            _ => Self::Editor,
        }
    }

    /// Lowercase string identifier bound to Slint `active-screen`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Editor => "editor",
            Self::Export => "export",
        }
    }
}

/// Active tab inside the Home screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HomeTab {
    #[default]
    Projects,
    Tools,
    Community,
    Settings,
}

impl HomeTab {
    /// Parse a Slint home tab string.
    pub fn parse(s: &str) -> Self {
        match s {
            "tools" => Self::Tools,
            "community" => Self::Community,
            "settings" => Self::Settings,
            _ => Self::Projects,
        }
    }

    /// Lowercase string identifier bound to Slint `home-tab`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Projects => "projects",
            Self::Tools => "tools",
            Self::Community => "community",
            Self::Settings => "settings",
        }
    }
}

/// Layer blending modes exposed by `BlendingPanel`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BlendMode {
    #[default]
    Normal,
    Multiply,
    Screen,
    Overlay,
    Add,
    Darken,
    Lighten,
}

impl BlendMode {
    /// Parse a blend mode name.
    pub fn parse(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "multiply" => Self::Multiply,
            "screen" => Self::Screen,
            "overlay" => Self::Overlay,
            "add" => Self::Add,
            "darken" => Self::Darken,
            "lighten" => Self::Lighten,
            _ => Self::Normal,
        }
    }

    /// Lowercase XML/Slint identifier.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Multiply => "multiply",
            Self::Screen => "screen",
            Self::Overlay => "overlay",
            Self::Add => "add",
            Self::Darken => "darken",
            Self::Lighten => "lighten",
        }
    }
}

/// All 17 inspector panels matching `EditorPanel` in `EditorState.kt`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EditorPanel {
    #[default]
    Tools,
    Speed,
    MoveTransform,
    ColorFill,
    EditShape,
    EditText,
    BorderShadow,
    Blending,
    Effects,
    Camera,
    Model,
    Crop,
    Edge,
    Light,
    Frame,
    Textures,
    Pose,
}

/// Bounded undo/redo snapshot stack.
#[derive(Debug, Clone)]
pub struct UndoStack<T> {
    undo: Vec<T>,
    redo: Vec<T>,
    capacity: usize,
}

impl<T: Clone> UndoStack<T> {
    /// Create a stack keeping at most `capacity` undo snapshots.
    pub fn new(capacity: usize) -> Self {
        Self {
            undo: Vec::new(),
            redo: Vec::new(),
            capacity: capacity.max(1),
        }
    }

    /// Push a snapshot before mutating state; clears the redo stack.
    pub fn push(&mut self, snapshot: T) {
        if self.undo.len() >= self.capacity {
            self.undo.remove(0);
        }
        self.undo.push(snapshot);
        self.redo.clear();
    }

    /// Whether an undo step is available.
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// Whether a redo step is available.
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Undo one step, saving `current` onto the redo stack.
    pub fn undo(&mut self, current: T) -> Option<T> {
        let prev = self.undo.pop()?;
        self.redo.push(current);
        Some(prev)
    }

    /// Redo one step, saving `current` back onto the undo stack.
    pub fn redo(&mut self, current: T) -> Option<T> {
        let next = self.redo.pop()?;
        self.undo.push(current);
        Some(next)
    }

    /// Clear both stacks (e.g., on opening a new project).
    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }
}

/// Timeline viewport zoom and playhead stepping helpers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimelineViewState {
    pub zoom: f32,
    pub scroll_ms: f32,
}

impl Default for TimelineViewState {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            scroll_ms: 0.0,
        }
    }
}

impl TimelineViewState {
    /// Clamp zoom to `[0.5, 4.0]`.
    pub fn set_zoom(&mut self, zoom: f32) {
        if zoom.is_finite() {
            self.zoom = zoom.clamp(0.5, 4.0);
        }
    }

    /// Compute one frame step in milliseconds for `fps`.
    pub fn frame_step_ms(fps: u32) -> i32 {
        (1000.0 / fps.max(1) as f32).round().max(1.0) as i32
    }
}

/// Filter effect identifiers by a case-insensitive substring query.
pub fn filter_effects<'a>(effects: &'a [String], query: &str) -> Vec<&'a str> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return effects.iter().map(String::as_str).collect();
    }
    effects
        .iter()
        .filter(|id| id.to_ascii_lowercase().contains(&q))
        .map(String::as_str)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screen_tab_roundtrip() {
        assert_eq!(ScreenTab::parse("home"), ScreenTab::Home);
        assert_eq!(ScreenTab::parse("export"), ScreenTab::Export);
        assert_eq!(ScreenTab::parse("other"), ScreenTab::Editor);
        assert_eq!(ScreenTab::Editor.as_str(), "editor");
    }

    #[test]
    fn home_tab_and_blend_mode_roundtrip() {
        assert_eq!(HomeTab::parse("tools"), HomeTab::Tools);
        assert_eq!(HomeTab::parse("community"), HomeTab::Community);
        assert_eq!(HomeTab::parse("settings"), HomeTab::Settings);
        assert_eq!(HomeTab::Projects.as_str(), "projects");

        assert_eq!(BlendMode::parse("MULTIPLY"), BlendMode::Multiply);
        assert_eq!(BlendMode::parse("unknown"), BlendMode::Normal);
        assert_eq!(BlendMode::Overlay.as_str(), "overlay");
    }

    #[test]
    fn undo_redo_stack_respects_capacity() {
        let mut stack = UndoStack::new(2);
        stack.push(1);
        stack.push(2);
        stack.push(3);
        assert!(stack.can_undo());
        assert!(!stack.can_redo());

        let cur = stack.undo(4).unwrap();
        assert_eq!(cur, 3);
        assert!(stack.can_redo());

        let cur = stack.undo(cur).unwrap();
        assert_eq!(cur, 2);
        assert!(!stack.can_undo());

        let redone = stack.redo(cur).unwrap();
        assert_eq!(redone, 3);
    }

    #[test]
    fn filter_effects_matches_case_insensitively() {
        let effects = vec![
            "gaussianblur".to_string(),
            "twirl".to_string(),
            "radialblur".to_string(),
        ];
        assert_eq!(filter_effects(&effects, "").len(), 3);
        assert_eq!(
            filter_effects(&effects, "BLUR"),
            vec!["gaussianblur", "radialblur"]
        );
        assert!(filter_effects(&effects, "missing").is_empty());
    }

    #[test]
    fn timeline_view_clamps_zoom() {
        let mut tv = TimelineViewState::default();
        tv.set_zoom(99.0);
        assert_eq!(tv.zoom, 4.0);
        tv.set_zoom(0.01);
        assert_eq!(tv.zoom, 0.5);
        tv.set_zoom(f32::NAN);
        assert_eq!(tv.zoom, 0.5);
        assert_eq!(TimelineViewState::frame_step_ms(30), 33);
    }
}
