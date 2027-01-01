//! Native file dialog specifications and filter helpers.

use std::path::{Path, PathBuf};

/// File extension filter for open/save dialogs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileFilter {
    pub name: String,
    pub extensions: Vec<String>,
}

impl FileFilter {
    /// Create a new filter with lowercase extensions (without leading dots).
    pub fn new(name: impl Into<String>, extensions: &[&str]) -> Self {
        Self {
            name: name.into(),
            extensions: extensions
                .iter()
                .map(|e| e.trim_start_matches('.').to_ascii_lowercase())
                .collect(),
        }
    }

    /// Check whether `path` matches one of this filter's extensions.
    pub fn matches(&self, path: &Path) -> bool {
        let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
            return false;
        };
        let ext = ext.to_ascii_lowercase();
        self.extensions.iter().any(|allowed| allowed == &ext)
    }

    /// Standard filter for AbsentMotion and Alight Motion project files.
    pub fn project_files() -> Self {
        Self::new("AbsentMotion Projects", &["xml", "amproj", "zip"])
    }

    /// Standard filter for image assets.
    pub fn images() -> Self {
        Self::new("Images", &["png", "jpg", "jpeg", "webp", "svg"])
    }

    /// Standard filter for video/audio media assets.
    pub fn media() -> Self {
        Self::new("Media", &["mp4", "mov", "mkv", "wav", "mp3", "ogg"])
    }
}

/// Kind of dialog requested by the editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogKind {
    OpenFile,
    OpenFiles,
    SaveFile,
    PickFolder,
}

/// Platform-independent file dialog request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileDialogRequest {
    pub kind: DialogKind,
    pub title: String,
    pub start_dir: Option<PathBuf>,
    pub default_name: Option<String>,
    pub filters: Vec<FileFilter>,
}

impl FileDialogRequest {
    /// Build an open-single-file request.
    pub fn open_file(title: impl Into<String>) -> Self {
        Self {
            kind: DialogKind::OpenFile,
            title: title.into(),
            start_dir: None,
            default_name: None,
            filters: Vec::new(),
        }
    }

    /// Build a save-file request.
    pub fn save_file(title: impl Into<String>, default_name: impl Into<String>) -> Self {
        Self {
            kind: DialogKind::SaveFile,
            title: title.into(),
            start_dir: None,
            default_name: Some(default_name.into()),
            filters: Vec::new(),
        }
    }

    /// Build a folder picker request.
    pub fn pick_folder(title: impl Into<String>) -> Self {
        Self {
            kind: DialogKind::PickFolder,
            title: title.into(),
            start_dir: None,
            default_name: None,
            filters: Vec::new(),
        }
    }

    /// Attach a starting directory.
    #[must_use]
    pub fn with_start_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.start_dir = Some(dir.into());
        self
    }

    /// Attach a file extension filter.
    #[must_use]
    pub fn with_filter(mut self, filter: FileFilter) -> Self {
        self.filters.push(filter);
        self
    }
}

/// Backend trait for displaying native OS file dialogs.
pub trait DialogProvider {
    /// Show the requested dialog and return selected paths (empty if cancelled).
    fn show(&self, request: &FileDialogRequest) -> Vec<PathBuf>;
}

/// Headless fallback provider that always behaves as if the user cancelled.
#[derive(Debug, Default)]
pub struct NullDialogProvider;

impl DialogProvider for NullDialogProvider {
    fn show(&self, _request: &FileDialogRequest) -> Vec<PathBuf> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_matching_is_case_insensitive() {
        let f = FileFilter::project_files();
        assert!(f.matches(Path::new("scene.XML")));
        assert!(f.matches(Path::new("demo.amproj")));
        assert!(!f.matches(Path::new("notes.txt")));
    }

    #[test]
    fn request_builder_sets_fields() {
        let req = FileDialogRequest::save_file("Export", "out.mp4")
            .with_start_dir("/tmp")
            .with_filter(FileFilter::media());
        assert_eq!(req.kind, DialogKind::SaveFile);
        assert_eq!(req.default_name.as_deref(), Some("out.mp4"));
        assert_eq!(req.filters.len(), 1);
    }
}
