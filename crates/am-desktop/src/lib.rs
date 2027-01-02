//! `am-desktop` — native desktop integration (dialogs, menus, shortcuts, tray, updater, packaging).

pub mod crash_report;
pub mod diagnostics;
pub mod dialogs;
pub mod file_assoc;
pub mod installer;
pub mod menus;
pub mod packaging_gen;
pub mod recent_files;
pub mod settings_store;
pub mod shortcuts;
pub mod tray;
pub mod updater;
pub mod workspace_layout;

pub use dialogs::{DialogKind, DialogProvider, FileDialogRequest, FileFilter, NullDialogProvider};
pub use installer::{BuildFlavor, PackageFormat, PackageSpec};
pub use menus::{Menu, MenuBar, MenuCommandId, MenuItem};
pub use shortcuts::{Modifiers, Shortcut, ShortcutRegistry};
pub use tray::{TrayConfig, TrayStatus};
pub use updater::{check_for_update, ReleaseAsset, ReleaseInfo, SemVer};

pub mod prelude {
    pub use crate::{
        check_for_update, BuildFlavor, DialogKind, DialogProvider, FileDialogRequest, FileFilter,
        Menu, MenuBar, MenuCommandId, MenuItem, Modifiers, NullDialogProvider, PackageFormat,
        PackageSpec, ReleaseAsset, ReleaseInfo, SemVer, Shortcut, ShortcutRegistry, TrayConfig,
        TrayStatus,
    };
}
