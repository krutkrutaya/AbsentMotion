//! `am-apk` — Android APK/AAB packaging plan, signing command builders, and artifact naming.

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

    /// Android applicationId suffix for side-by-side installs.
    pub fn application_id(self) -> &'static str {
        match self {
            Self::Foss => "com.absentmotion.app",
            Self::Compat => "com.absentmotion.app.compat",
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

/// Signing configuration referencing environment variables for secrets (never hardcoded).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeystoreSigning {
    pub keystore_path: String,
    pub key_alias: String,
    /// Environment variable holding the keystore password (e.g. `ANDROID_KEYSTORE_PASSWORD`).
    pub store_pass_env: String,
    /// Environment variable holding the key password (e.g. `ANDROID_KEY_PASSWORD`).
    pub key_pass_env: String,
}

impl KeystoreSigning {
    pub fn validate(&self) -> Result<(), String> {
        if self.keystore_path.trim().is_empty() {
            return Err("keystore_path must not be empty".to_string());
        }
        if self.key_alias.trim().is_empty() {
            return Err("key_alias must not be empty".to_string());
        }
        if self.store_pass_env.trim().is_empty() || self.key_pass_env.trim().is_empty() {
            return Err("password env var names must not be empty".to_string());
        }
        Ok(())
    }

    /// Build `apksigner sign` argv for signing an aligned `.apk`.
    pub fn apksigner_args(&self, unsigned_apk: &str, signed_apk: &str) -> Vec<String> {
        vec![
            "sign".to_string(),
            "--ks".to_string(),
            self.keystore_path.clone(),
            "--ks-key-alias".to_string(),
            self.key_alias.clone(),
            "--ks-pass".to_string(),
            format!("env:{}", self.store_pass_env),
            "--key-pass".to_string(),
            format!("env:{}", self.key_pass_env),
            "--out".to_string(),
            signed_apk.to_string(),
            unsigned_apk.to_string(),
        ]
    }

    /// Build `jarsigner` argv for signing an Android App Bundle (`.aab`).
    pub fn jarsigner_aab_args(&self, aab_path: &str) -> Vec<String> {
        vec![
            "-keystore".to_string(),
            self.keystore_path.clone(),
            "-storepass:env".to_string(),
            self.store_pass_env.clone(),
            "-keypass:env".to_string(),
            self.key_pass_env.clone(),
            aab_path.to_string(),
            self.key_alias.clone(),
        ]
    }
}

/// Build `zipalign` argv for 4-byte/page alignment before `apksigner`.
pub fn zipalign_args(input_apk: &str, output_apk: &str) -> Vec<String> {
    vec![
        "-f".to_string(),
        "-p".to_string(),
        "4".to_string(),
        input_apk.to_string(),
        output_apk.to_string(),
    ]
}

/// Configuration for building an Android release artifact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApkBuildConfig {
    pub version: String,
    pub version_code: u32,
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
            version_code: 60101,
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
        if self.version_code == 0 {
            return Err("version_code must be > 0".to_string());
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

    /// Destination path under `jniLibs/` for packaging `libam_android.so`.
    pub fn jni_dest_path(&self, abi: AndroidAbi) -> PathBuf {
        PathBuf::from("packaging")
            .join("android")
            .join(self.flavor.as_str())
            .join("jniLibs")
            .join(abi.jni_dir())
            .join("libam_android.so")
    }

    /// Generate a minimal `AndroidManifest.xml` declaring the flavor's SDK bounds and native lib.
    pub fn render_manifest_xml(&self) -> String {
        let app_label = if self.flavor == AndroidFlavor::Compat {
            "AbsentMotion Compat"
        } else {
            "AbsentMotion"
        };
        format!(
            r#"<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android"
    package="{pkg}"
    android:versionCode="{code}"
    android:versionName="{ver}">
    <uses-sdk android:minSdkVersion="{min_sdk}" android:targetSdkVersion="{target_sdk}" />
    <uses-feature android:glEsVersion="0x00030000" android:required="true" />
    <application
        android:label="{label}"
        android:hasCode="false"
        android:extractNativeLibs="true">
        <activity
            android:name="android.app.NativeActivity"
            android:exported="true"
            android:configChanges="orientation|keyboardHidden|screenSize|density">
            <meta-data android:name="android.app.lib_name" android:value="am_android" />
            <intent-filter>
                <action android:name="android.intent.action.MAIN" />
                <category android:name="android.intent.category.LAUNCHER" />
            </intent-filter>
        </activity>
    </application>
</manifest>
"#,
            pkg = self.flavor.application_id(),
            code = self.version_code,
            ver = self.version,
            min_sdk = self.min_sdk,
            target_sdk = self.target_sdk,
            label = app_label,
        )
    }
}

pub mod prelude {
    pub use crate::{zipalign_args, AndroidAbi, AndroidFlavor, ApkBuildConfig, KeystoreSigning};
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
        assert!(compat
            .jni_dest_path(AndroidAbi::Arm64V8a)
            .ends_with("arm64-v8a/libam_android.so"));
    }

    #[test]
    fn signing_and_manifest_generation() {
        let signing = KeystoreSigning {
            keystore_path: "release.jks".into(),
            key_alias: "absent".into(),
            store_pass_env: "ANDROID_KEYSTORE_PASSWORD".into(),
            key_pass_env: "ANDROID_KEY_PASSWORD".into(),
        };
        assert!(signing.validate().is_ok());
        let apk_args = signing.apksigner_args("aligned.apk", "signed.apk");
        assert!(apk_args.contains(&"env:ANDROID_KEYSTORE_PASSWORD".to_string()));
        assert_eq!(zipalign_args("in.apk", "aligned.apk")[0], "-f");

        let aab_args = signing.jarsigner_aab_args("app-compat.aab");
        assert!(aab_args.contains(&"-storepass:env".to_string()));

        let xml = ApkBuildConfig::new("6.1.1-rust", AndroidFlavor::Compat).render_manifest_xml();
        assert!(xml.contains("android:minSdkVersion=\"26\""));
        assert!(xml.contains("com.absentmotion.app.compat"));
        assert!(xml.contains("android.app.lib_name"));
    }
}
