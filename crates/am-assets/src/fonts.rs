//! Font discovery and `googlefonts?name=` specification parsing.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Supported font container formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontFormat {
    Ttf,
    Otf,
    Woff,
    Woff2,
}

impl FontFormat {
    /// Detect font format from a file path extension.
    pub fn from_path(path: &Path) -> Option<Self> {
        match path
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .as_deref()
        {
            Some("ttf") => Some(Self::Ttf),
            Some("otf") => Some(Self::Otf),
            Some("woff") => Some(Self::Woff),
            Some("woff2") => Some(Self::Woff2),
            _ => None,
        }
    }
}

/// Metadata for a discovered font file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FontEntry {
    pub family: String,
    pub path: PathBuf,
    pub format: FontFormat,
}

/// Parse a `googlefonts?name=Roboto+Bold` reference into its family name.
pub fn parse_google_font_ref(spec: &str) -> Option<String> {
    let rest = spec.strip_prefix("googlefonts?")?;
    for pair in rest.split('&') {
        if let Some(value) = pair.strip_prefix("name=") {
            let decoded = value.replace('+', " ").replace("%20", " ");
            let trimmed = decoded.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

/// Normalize a font family name for case-insensitive lookup.
pub fn normalize_family_key(name: &str) -> String {
    name.trim()
        .to_ascii_lowercase()
        .replace(['-', '_'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Local registry of font files scanned from one or more directories.
#[derive(Debug, Default)]
pub struct FontRegistry {
    fonts: BTreeMap<String, FontEntry>,
}

impl FontRegistry {
    /// Create an empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Recursively scan `dir` for `.ttf`, `.otf`, `.woff`, and `.woff2` files.
    pub fn scan_dir(&mut self, dir: &Path) -> usize {
        let Ok(read_dir) = std::fs::read_dir(dir) else {
            return 0;
        };
        let mut added = 0;
        for entry in read_dir.flatten() {
            let path = entry.path();
            if path.is_dir() {
                added += self.scan_dir(&path);
                continue;
            }
            let Some(format) = FontFormat::from_path(&path) else {
                continue;
            };
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            let key = normalize_family_key(stem);
            if key.is_empty() {
                continue;
            }
            self.fonts.insert(
                key,
                FontEntry {
                    family: stem.to_string(),
                    path,
                    format,
                },
            );
            added += 1;
        }
        added
    }

    /// Look up a font by family name or `googlefonts?name=...` reference.
    pub fn resolve(&self, name_or_ref: &str) -> Option<&FontEntry> {
        let family = parse_google_font_ref(name_or_ref).unwrap_or_else(|| name_or_ref.to_string());
        self.fonts.get(&normalize_family_key(&family))
    }

    /// Return the number of registered font files.
    pub fn len(&self) -> usize {
        self.fonts.len()
    }

    /// Whether the registry is empty.
    pub fn is_empty(&self) -> bool {
        self.fonts.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn google_font_ref_parsing() {
        assert_eq!(
            parse_google_font_ref("googlefonts?name=Roboto+Condensed&weight=700"),
            Some("Roboto Condensed".to_string())
        );
        assert_eq!(
            parse_google_font_ref("googlefonts?name=Open%20Sans"),
            Some("Open Sans".to_string())
        );
        assert_eq!(parse_google_font_ref("Roboto"), None);
    }

    #[test]
    fn scan_and_resolve_fonts() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("Inter-Bold.ttf"), b"fake").unwrap();
        std::fs::write(dir.path().join("ignore.txt"), b"nope").unwrap();

        let mut reg = FontRegistry::new();
        assert_eq!(reg.scan_dir(dir.path()), 1);
        assert!(reg.resolve("inter bold").is_some());
        assert!(reg.resolve("googlefonts?name=Inter+Bold").is_some());
        assert!(reg.resolve("MissingFont").is_none());
    }
}
