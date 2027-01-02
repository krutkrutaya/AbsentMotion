//! `am-ipa` — iOS IPA archive, signing command builders, plist generators, and artifact naming.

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

    /// Bundle identifier suffix.
    pub fn bundle_id(self) -> &'static str {
        match self {
            Self::Foss => "com.absentmotion.app",
            Self::Compat => "com.absentmotion.app.compat",
        }
    }

    /// ExportOptions.plist `method` field.
    pub fn export_method(self) -> &'static str {
        match self {
            Self::Foss => "ad-hoc",
            Self::Compat => "app-store",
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

/// Signing configuration for iOS archive export.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IosSigningConfig {
    pub team_id: String,
    pub signing_style: String,
    pub provisioning_profile: Option<String>,
}

impl IosSigningConfig {
    pub fn validate(&self) -> Result<(), String> {
        if self.team_id.trim().is_empty() {
            return Err("team_id must not be empty".to_string());
        }
        if self.signing_style != "automatic" && self.signing_style != "manual" {
            return Err("signing_style must be 'automatic' or 'manual'".to_string());
        }
        Ok(())
    }
}

/// Configuration for building an iOS `.ipa` archive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IosBuildConfig {
    pub version: String,
    pub build_number: String,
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
            build_number: "60101".to_string(),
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
        if self.build_number.trim().is_empty() {
            return Err("build_number must not be empty".to_string());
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

    /// Build `xcodebuild -exportArchive` argv.
    pub fn xcodebuild_export_args(
        &self,
        archive_path: &str,
        export_path: &str,
        export_options_plist: &str,
    ) -> Vec<String> {
        vec![
            "-exportArchive".to_string(),
            "-archivePath".to_string(),
            archive_path.to_string(),
            "-exportPath".to_string(),
            export_path.to_string(),
            "-exportOptionsPlist".to_string(),
            export_options_plist.to_string(),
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

    /// Generate `Info.plist` targeting iOS 17.0+.
    pub fn render_info_plist(&self) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDisplayName</key><string>AbsentMotion</string>
  <key>CFBundleIdentifier</key><string>{bundle_id}</string>
  <key>CFBundleShortVersionString</key><string>{ver}</string>
  <key>CFBundleVersion</key><string>{build}</string>
  <key>MinimumOSVersion</key><string>{min_os}</string>
  <key>LSRequiresIPhoneOS</key><true/>
  <key>UIRequiredDeviceCapabilities</key><array><string>arm64</string><string>metal</string></array>
</dict>
</plist>
"#,
            bundle_id = self.flavor.bundle_id(),
            ver = self.version,
            build = self.build_number,
            min_os = self.deployment_target,
        )
    }

    /// Generate `ExportOptions.plist` for `xcodebuild -exportArchive`.
    pub fn render_export_options_plist(&self, signing: &IosSigningConfig) -> String {
        let profile_xml = match &signing.provisioning_profile {
            Some(profile) => format!(
                "  <key>provisioningProfiles</key><dict><key>{}</key><string>{}</string></dict>\n",
                self.flavor.bundle_id(),
                profile
            ),
            None => String::new(),
        };
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>method</key><string>{method}</string>
  <key>signingStyle</key><string>{style}</string>
  <key>teamID</key><string>{team}</string>
  <key>stripSwiftSymbols</key><true/>
{profile}</dict>
</plist>
"#,
            method = self.flavor.export_method(),
            style = signing.signing_style,
            team = signing.team_id,
            profile = profile_xml,
        )
    }
}

pub mod prelude {
    pub use crate::{IosBuildConfig, IosFlavor, IosSigningConfig, IosTarget};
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
        let exp = compat.xcodebuild_export_args("a.xcarchive", "out", "ExportOptions.plist");
        assert!(exp.contains(&"-exportArchive".to_string()));
    }

    #[test]
    fn plist_generators_target_ios_17() {
        let cfg = IosBuildConfig::new("6.1.1-rust", IosFlavor::Foss);
        let info = cfg.render_info_plist();
        assert!(info.contains("<string>17.0</string>"));
        assert!(info.contains("com.absentmotion.app"));

        let signing = IosSigningConfig {
            team_id: "ABCDE12345".into(),
            signing_style: "manual".into(),
            provisioning_profile: Some("AbsentMotion AdHoc".into()),
        };
        assert!(signing.validate().is_ok());
        let opts = cfg.render_export_options_plist(&signing);
        assert!(opts.contains("ABCDE12345"));
        assert!(opts.contains("AbsentMotion AdHoc"));
    }
}
