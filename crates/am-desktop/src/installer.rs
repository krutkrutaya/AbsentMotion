//! Packaging metadata and artifact naming for desktop installers.

/// Distribution flavor (FOSS without proprietary codecs/AI vs Compat).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildFlavor {
    Foss,
    Compat,
}

impl BuildFlavor {
    /// Short lowercase identifier used in artifact filenames.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Foss => "foss",
            Self::Compat => "compat",
        }
    }
}

/// Target desktop installer format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackageFormat {
    WindowsMsi,
    LinuxAppImage,
    LinuxDeb,
    LinuxRpm,
}

impl PackageFormat {
    /// File extension including the leading dot.
    pub fn extension(self) -> &'static str {
        match self {
            Self::WindowsMsi => ".msi",
            Self::LinuxAppImage => ".AppImage",
            Self::LinuxDeb => ".deb",
            Self::LinuxRpm => ".rpm",
        }
    }
}

/// Specification for one desktop release artifact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageSpec {
    pub app_name: String,
    pub version: String,
    pub flavor: BuildFlavor,
    pub format: PackageFormat,
}

impl PackageSpec {
    /// Construct a new package specification.
    pub fn new(version: impl Into<String>, flavor: BuildFlavor, format: PackageFormat) -> Self {
        Self {
            app_name: "AbsentMotion".to_string(),
            version: version.into(),
            flavor,
            format,
        }
    }

    /// Return the canonical release filename.
    pub fn artifact_filename(&self) -> String {
        format!(
            "{}-{}-{}{}",
            self.app_name,
            self.version,
            self.flavor.as_str(),
            self.format.extension()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_artifact_filenames() {
        let msi = PackageSpec::new("6.1.1-rust", BuildFlavor::Foss, PackageFormat::WindowsMsi);
        assert_eq!(msi.artifact_filename(), "AbsentMotion-6.1.1-rust-foss.msi");

        let appimage = PackageSpec::new(
            "6.1.1-rust",
            BuildFlavor::Compat,
            PackageFormat::LinuxAppImage,
        );
        assert_eq!(
            appimage.artifact_filename(),
            "AbsentMotion-6.1.1-rust-compat.AppImage"
        );
    }
}
