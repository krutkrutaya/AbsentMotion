//! Desktop menubar and context menu model.

use crate::shortcuts::Shortcut;

/// Identifier for menu actions dispatched to the application shell.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MenuCommandId(pub String);

/// A single entry inside a menu or submenu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuItem {
    Action {
        id: MenuCommandId,
        label: String,
        shortcut: Option<Shortcut>,
        enabled: bool,
        checked: Option<bool>,
    },
    Separator,
    Submenu(Menu),
}

impl MenuItem {
    /// Construct an enabled action item.
    pub fn action(
        id: impl Into<String>,
        label: impl Into<String>,
        shortcut: Option<Shortcut>,
    ) -> Self {
        Self::Action {
            id: MenuCommandId(id.into()),
            label: label.into(),
            shortcut,
            enabled: true,
            checked: None,
        }
    }
}

/// Named top-level menu or submenu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Menu {
    pub title: String,
    pub items: Vec<MenuItem>,
}

impl Menu {
    /// Create a new empty menu.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            items: Vec::new(),
        }
    }

    /// Append an item to the menu.
    #[must_use]
    pub fn push(mut self, item: MenuItem) -> Self {
        self.items.push(item);
        self
    }

    /// Find an action item by command id recursively.
    pub fn find_action(&self, id: &str) -> Option<&MenuItem> {
        for item in &self.items {
            match item {
                MenuItem::Action { id: item_id, .. } if item_id.0 == id => return Some(item),
                MenuItem::Submenu(sub) => {
                    if let Some(found) = sub.find_action(id) {
                        return Some(found);
                    }
                }
                _ => {}
            }
        }
        None
    }
}

/// Complete desktop menu bar.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MenuBar {
    pub menus: Vec<Menu>,
}

impl MenuBar {
    /// Construct the default AbsentMotion desktop menu bar.
    pub fn default_editor() -> Self {
        let file = Menu::new("File")
            .push(MenuItem::action(
                "file.new",
                "New Project",
                Shortcut::parse("Ctrl+N"),
            ))
            .push(MenuItem::action(
                "file.open",
                "Open Project...",
                Shortcut::parse("Ctrl+O"),
            ))
            .push(MenuItem::action(
                "file.save",
                "Save",
                Shortcut::parse("Ctrl+S"),
            ))
            .push(MenuItem::Separator)
            .push(MenuItem::action(
                "file.import_alight",
                "Import Alight Motion...",
                None,
            ))
            .push(MenuItem::action(
                "file.export",
                "Export...",
                Shortcut::parse("Ctrl+E"),
            ))
            .push(MenuItem::Separator)
            .push(MenuItem::action(
                "app.quit",
                "Quit",
                Shortcut::parse("Ctrl+Q"),
            ));

        let edit = Menu::new("Edit")
            .push(MenuItem::action(
                "edit.undo",
                "Undo",
                Shortcut::parse("Ctrl+Z"),
            ))
            .push(MenuItem::action(
                "edit.redo",
                "Redo",
                Shortcut::parse("Ctrl+Shift+Z"),
            ))
            .push(MenuItem::Separator)
            .push(MenuItem::action(
                "layer.add_shape",
                "Add Shape Layer",
                Shortcut::parse("Ctrl+Shift+N"),
            ))
            .push(MenuItem::action(
                "layer.duplicate",
                "Duplicate Layer",
                Shortcut::parse("Ctrl+D"),
            ))
            .push(MenuItem::action(
                "layer.delete",
                "Delete Layer",
                Shortcut::parse("Delete"),
            ));

        let playback = Menu::new("Playback")
            .push(MenuItem::action(
                "playback.toggle",
                "Play / Pause",
                Shortcut::parse("Space"),
            ))
            .push(MenuItem::action(
                "playback.reset",
                "Jump to Start",
                Shortcut::parse("Home"),
            ));

        Self {
            menus: vec![file, edit, playback],
        }
    }

    /// Look up a command across all top-level menus.
    pub fn find_action(&self, id: &str) -> Option<&MenuItem> {
        self.menus.iter().find_map(|m| m.find_action(id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_menubar_contains_core_commands() {
        let bar = MenuBar::default_editor();
        assert_eq!(bar.menus.len(), 3);
        assert!(bar.find_action("file.save").is_some());
        assert!(bar.find_action("playback.toggle").is_some());
        assert!(bar.find_action("nonexistent").is_none());
    }
}
