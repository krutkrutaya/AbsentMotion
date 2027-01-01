//! System tray configuration and state model.

use crate::menus::Menu;

/// Visibility and status state of the desktop tray icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TrayStatus {
    #[default]
    Idle,
    Rendering,
    Exporting,
}

/// Configuration for the OS system tray icon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayConfig {
    pub tooltip: String,
    pub visible: bool,
    pub status: TrayStatus,
    pub menu: Menu,
}

impl Default for TrayConfig {
    fn default() -> Self {
        Self {
            tooltip: "AbsentMotion".to_string(),
            visible: true,
            status: TrayStatus::Idle,
            menu: Menu::new("Tray"),
        }
    }
}

impl TrayConfig {
    /// Update the status and tooltip text.
    pub fn set_status(&mut self, status: TrayStatus) {
        self.status = status;
        self.tooltip = match status {
            TrayStatus::Idle => "AbsentMotion".to_string(),
            TrayStatus::Rendering => "AbsentMotion — Rendering".to_string(),
            TrayStatus::Exporting => "AbsentMotion — Exporting".to_string(),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tray_status_updates_tooltip() {
        let mut tray = TrayConfig::default();
        assert_eq!(tray.tooltip, "AbsentMotion");
        tray.set_status(TrayStatus::Exporting);
        assert!(tray.tooltip.contains("Exporting"));
    }
}
