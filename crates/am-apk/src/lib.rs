//! `am-apk` — Android APK/AAB packaging plan, command builders, and artifact naming.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Android distribution flavor matching original `android/build.gradle.kts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AndroidFlavor {
    /// Full-featured build for modern devices (Android 13 / API 33+, `.apk`).
    Foss,
    /// Reduced compatibility build for older devices (Android 8.0 / API 26+, `.aab`).
    Compat,
}

impl AndroidFlavor {
    /// Short lowercase identifier.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Foss => "foss",
            Self::Compat => "compat",
        }
    }

    /// Expected package extension.
    pub fn extension(self) -> &'static str {
        match self {
            Self::Foss => "apk",
            Self::Compat => "aab",
        }
    }

    /// Default minimum Android API level for this flavor.
    pub fn default_min_sdk(self) -> u32 {
        match self {
            Self::Foss => 33,
            Self::Compat => 26,
        }
    }

    /// Whether this flavor uses the reduced compatibility feature set.
    pub fn is_reduced_feature_set(self) -> bool {
        matches!(self, Self::Compat)
    }
}

/// Target Android ABI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AndroidAbi {
    Arm64V8a,
    ArmeabiV7a,
    X86_64,
}

impl AndroidAbi {
    /// Rust target triple for this ABI.
    pub fn rust_target(self) -> &'static str {
        match self {
            Self::Arm64V8a => "aarch64-linux-android",
            Self::ArmeabiV7a => "armv7-linux-androideabi",
            Self::X86_64 => "x86_64-linux-android",
        }
    }

    /// Android `jniLibs/` directory name.
    pub fn jni_dir(self) -> &'static str {
        match self {
            Self::Arm64V8a => "arm64-v8a",
            Self::ArmeabiV7a => "armeabi-v7a",
            Self::X86_64 => "x86_64",
        }
    }
}

/// Configuration for building an Android release artifact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApkBuildConfig {
    pub version: String,
    pub flavor: AndroidFlavor,
    pub abis: Vec<AndroidAbi>,
    pub min_sdk: u32,
    pub target_sdk: u32,
    pub ndk_version: String,
    pub release: bool,
}

impl ApkBuildConfig {
    /// Default configuration matching original AbsentMotion:
    /// - `foss`: full feature set, API 33+ (Android 13+)
    /// - `compat`: reduced feature set, API 26+ (Android 8.0+)
    pub fn new(version: impl Into<String>, flavor: AndroidFlavor) -> Self {
        Self {
            version: version.into(),
            flavor,
            abis: vec![AndroidAbi::Arm64V8a],
            min_sdk: flavor.default_min_sdk(),
            target_sdk: 37,
            ndk_version: "27.1.12297006".to_string(),
            release: true,
        }
    }

    /// Validate SDK versions, version string, and ABI list.
    pub fn validate(&self) -> Result<(), String> {
        if self.version.trim().is_empty() {
            return Err("version must not be empty".to_string());
        }
        if self.abis.is_empty() {
            return Err("at least one Android ABI is required".to_string());
        }
        if self.min_sdk > self.target_sdk {
            return Err("min_sdk must be <= target_sdk".to_string());
        }
        Ok(())
    }

    /// Build `cargo` argv to compile `am-android` for the given ABI.
    pub fn cargo_build_args(&self, abi: AndroidAbi) -> Vec<String> {
        let mut args = vec![
            "build".to_string(),
            "-p".to_string(),
            "am-android".to_string(),
            "--target".to_string(),
            abi.rust_target().to_string(),
        ];
        if self.release {
            args.push("--release".to_string());
        }
        if self.flavor == AndroidFlavor::Compat {
            args.push("--features".to_string());
            args.push("compat".to_string());
        }
        args
    }

    /// Gradle task name matching this flavor and build type.
    pub fn gradle_task(&self) -> &'static str {
        match (self.flavor, self.release) {
            (AndroidFlavor::Foss, true) => "assembleFossRelease",
            (AndroidFlavor::Foss, false) => "assembleFossDebug",
            (AndroidFlavor::Compat, true) => "bundleCompatRelease",
            (AndroidFlavor::Compat, false) => "bundleCompatDebug",
        }
    }

    /// Canonical release artifact filename.
    pub fn artifact_filename(&self) -> String {
        format!(
            "app-{}-{}.{}",
            self.flavor.as_str(),
            self.version,
            self.flavor.extension()
        )
    }

    /// Expected `libam_android.so` output path for `abi`.
    pub fn so_output_path(&self, abi: AndroidAbi) -> PathBuf {
        let profile = if self.release { "release" } else { "debug" };
        PathBuf::from("target")
            .join(abi.rust_target())
            .join(profile)
            .join("libam_android.so")
    }
}

pub mod prelude {
    pub use crate::{AndroidAbi, AndroidFlavor, ApkBuildConfig};
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn android_artifact_and_args() {
        let foss = ApkBuildConfig::new("6.1.1-rust", AndroidFlavor::Foss);
        assert!(foss.validate().is_ok());
        assert_eq!(foss.min_sdk, 33);
        assert!(!foss.flavor.is_reduced_feature_set());
        assert_eq!(foss.artifact_filename(), "app-foss-6.1.1-rust.apk");
        assert_eq!(foss.gradle_task(), "assembleFossRelease");

        let compat = ApkBuildConfig::new("6.1.1-rust", AndroidFlavor::Compat);
        assert_eq!(compat.min_sdk, 26);
        assert!(compat.flavor.is_reduced_feature_set());
        assert_eq!(compat.artifact_filename(), "app-compat-6.1.1-rust.aab");
        assert!(compat
            .cargo_build_args(AndroidAbi::Arm64V8a)
            .contains(&"compat".to_string()));
        assert!(compat
            .so_output_path(AndroidAbi::Arm64V8a)
            .ends_with("libam_android.so"));
    }
}
