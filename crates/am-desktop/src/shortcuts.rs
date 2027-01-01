//! Keyboard shortcut parsing, formatting, and conflict-checked registry.

use std::collections::BTreeMap;
use std::fmt;

/// Modifier keys bitset for a keyboard shortcut.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Modifiers {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub meta: bool,
}

/// Platform-independent keyboard shortcut binding.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Shortcut {
    pub modifiers: Modifiers,
    pub key: String,
}

impl Shortcut {
    /// Parse an accelerator string such as `"Ctrl+Shift+Z"` or `"Space"`.
    pub fn parse(spec: &str) -> Option<Self> {
        let mut modifiers = Modifiers::default();
        let mut key = None;

        for part in spec.split('+').map(str::trim).filter(|p| !p.is_empty()) {
            match part.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => modifiers.ctrl = true,
                "alt" | "option" => modifiers.alt = true,
                "shift" => modifiers.shift = true,
                "meta" | "cmd" | "super" => modifiers.meta = true,
                other => {
                    key = Some(other.to_ascii_uppercase());
                }
            }
        }

        Some(Self {
            modifiers,
            key: key?,
        })
    }
}

impl fmt::Display for Shortcut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut parts = Vec::new();
        if self.modifiers.ctrl {
            parts.push("Ctrl");
        }
        if self.modifiers.alt {
            parts.push("Alt");
        }
        if self.modifiers.shift {
            parts.push("Shift");
        }
        if self.modifiers.meta {
            parts.push("Meta");
        }
        parts.push(self.key.as_str());
        write!(f, "{}", parts.join("+"))
    }
}

/// Maps shortcuts to command identifiers with duplicate detection.
#[derive(Debug, Clone, Default)]
pub struct ShortcutRegistry {
    bindings: BTreeMap<Shortcut, String>,
}

impl ShortcutRegistry {
    /// Create an empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Bind `shortcut` to `command_id`.
    ///
    /// Returns the previous command id if this shortcut was already bound.
    pub fn register(
        &mut self,
        shortcut: Shortcut,
        command_id: impl Into<String>,
    ) -> Option<String> {
        self.bindings.insert(shortcut, command_id.into())
    }

    /// Resolve a shortcut to its bound command id.
    pub fn lookup(&self, shortcut: &Shortcut) -> Option<&str> {
        self.bindings.get(shortcut).map(String::as_str)
    }

    /// Return the default editor shortcut bindings.
    pub fn default_editor() -> Self {
        let mut reg = Self::new();
        for (spec, cmd) in [
            ("Ctrl+N", "file.new"),
            ("Ctrl+O", "file.open"),
            ("Ctrl+S", "file.save"),
            ("Ctrl+E", "file.export"),
            ("Ctrl+Q", "app.quit"),
            ("Ctrl+Z", "edit.undo"),
            ("Ctrl+Shift+Z", "edit.redo"),
            ("Ctrl+D", "layer.duplicate"),
            ("Delete", "layer.delete"),
            ("Space", "playback.toggle"),
            ("Home", "playback.reset"),
        ] {
            if let Some(s) = Shortcut::parse(spec) {
                reg.register(s, cmd);
            }
        }
        reg
    }

    /// Number of registered shortcuts.
    pub fn len(&self) -> usize {
        self.bindings.len()
    }

    /// Whether no shortcuts are registered.
    pub fn is_empty(&self) -> bool {
        self.bindings.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_format_shortcut() {
        let s = Shortcut::parse("ctrl+shift+z").unwrap();
        assert_eq!(s.to_string(), "Ctrl+Shift+Z");
        assert!(Shortcut::parse("Ctrl+").is_none());
    }

    #[test]
    fn registry_detects_override() {
        let mut reg = ShortcutRegistry::default_editor();
        let save = Shortcut::parse("Ctrl+S").unwrap();
        assert_eq!(reg.lookup(&save), Some("file.save"));
        assert_eq!(
            reg.register(save, "custom.save").as_deref(),
            Some("file.save")
        );
    }
}
