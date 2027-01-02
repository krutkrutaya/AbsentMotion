//! `am-ipa` — iOS IPA archive command builders and artifact naming.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// iOS distribution flavor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IosFlavor {
    /// AltStore / sideload release without proprietary AI runtime.
    Foss,
    /// TestFlight / App Store release with `compat` features.
    Compat,
}

impl IosFlavor {
    /// Short lowercase identifier.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Foss => "foss",
            Self::Compat => "compat",
        }
    }

    /// Xcode scheme matching this flavor.
    pub fn xcode_scheme(self) -> &'static str {
        match self {
            Self::Foss => "FossRelease",
            Self::Compat => "CompatRelease",
        }
    }
}

/// Target iOS architecture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IosTarget {
    DeviceArm64,
    SimArm64,
}

impl IosTarget {
    /// Rust target triple for this iOS target.
    pub fn rust_target(self) -> &'static str {
        match self {
            Self::DeviceArm64 => "aarch64-apple-ios",
            Self::SimArm64 => "aarch64-apple-ios-sim",
        }
    }
}

/// Configuration for building an iOS `.ipa` archive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IosBuildConfig {
    pub version: String,
    pub flavor: IosFlavor,
    pub target: IosTarget,
    pub deployment_target: String,
    pub release: bool,
}

impl IosBuildConfig {
    /// Default configuration targeting iOS 17.0 on `arm64`.
    pub fn new(version: impl Into<String>, flavor: IosFlavor) -> Self {
        Self {
            version: version.into(),
            flavor,
            target: IosTarget::DeviceArm64,
            deployment_target: "17.0".to_string(),
            release: true,
        }
    }

    /// Validate version and deployment target.
    pub fn validate(&self) -> Result<(), String> {
        if self.version.trim().is_empty() {
            return Err("version must not be empty".to_string());
        }
        if self.deployment_target.trim().is_empty() {
            return Err("deployment_target must not be empty".to_string());
        }
        Ok(())
    }

    /// Build `cargo` argv to compile `am-ios` staticlib.
    pub fn cargo_build_args(&self) -> Vec<String> {
        let mut args = vec![
            "build".to_string(),
            "-p".to_string(),
            "am-ios".to_string(),
            "--target".to_string(),
            self.target.rust_target().to_string(),
        ];
        if self.release {
            args.push("--release".to_string());
        }
        if self.flavor == IosFlavor::Compat {
            args.push("--features".to_string());
            args.push("compat".to_string());
        }
        args
    }

    /// Build `xcodebuild` archive argv.
    pub fn xcodebuild_archive_args(&self, archive_path: &str) -> Vec<String> {
        let config = if self.release { "Release" } else { "Debug" };
        vec![
            "-scheme".to_string(),
            self.flavor.xcode_scheme().to_string(),
            "-configuration".to_string(),
            config.to_string(),
            "-archivePath".to_string(),
            archive_path.to_string(),
            "archive".to_string(),
        ]
    }

    /// Canonical release artifact filename.
    pub fn artifact_filename(&self) -> String {
        format!("AbsentMotion-{}-{}.ipa", self.flavor.as_str(), self.version)
    }

    /// Expected `libam_ios.a` staticlib path.
    pub fn staticlib_path(&self) -> PathBuf {
        let profile = if self.release { "release" } else { "debug" };
        PathBuf::from("target")
            .join(self.target.rust_target())
            .join(profile)
            .join("libam_ios.a")
    }
}

pub mod prelude {
    pub use crate::{IosBuildConfig, IosFlavor, IosTarget};
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ios_artifact_and_args() {
        let foss = IosBuildConfig::new("6.1.1-rust", IosFlavor::Foss);
        assert!(foss.validate().is_ok());
        assert_eq!(foss.deployment_target, "17.0");
        assert_eq!(foss.artifact_filename(), "AbsentMotion-foss-6.1.1-rust.ipa");
        assert!(foss.staticlib_path().ends_with("libam_ios.a"));

        let compat = IosBuildConfig::new("6.1.1-rust", IosFlavor::Compat);
        assert_eq!(
            compat.artifact_filename(),
            "AbsentMotion-compat-6.1.1-rust.ipa"
        );
        let xc = compat.xcodebuild_archive_args("build/AbsentMotion-compat.xcarchive");
        assert!(xc.contains(&"CompatRelease".to_string()));
    }
}
