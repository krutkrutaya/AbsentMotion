# AbsentMotion Complete Rust Rewrite — Multi-Platform Build Plan

**Target:** 100% Kotlin → Rust, zero `.kt`/`.java` lines, builds for **Linux, Windows, Android 8+ (foss + compatible), iOS (.ipa)** with versioning `6.1.1-rust`, `6.1.2-rust`...

---

## ARCHITECTURE OVERVIEW

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                         am-app (desktop binary)                             │
│  ┌─────────────────┐  ┌─────────────────┐  ┌─────────────────────────────┐ │
│  │  am-ui (Slint)  │  │  am-mcp (RPC)   │  │  am-engine (render loop)    │ │
│  │  - editor       │  │  - tools/call   │  │  - playback                 │ │
│  │  - timeline     │  │  - tools/list   │  │  - cached playback          │ │
│  │  - preview      │  │  - stdio/ws     │  │  - frame server             │ │
│  └────────┬────────┘  └────────┬────────┘  └──────────────┬──────────────┘ │
│           │                    │                          │                │
│           ▼                    ▼                          ▼                │
│  ┌─────────────────────────────────────────────────────────────────────┐  │
│  │                        am-render (Skia + wgpu)                      │  │
│  │  ┌──────────────┐ ┌──────────────┐ ┌──────────────┐ ┌────────────┐ │  │
│  │  │ Skia 2D      │ │ wgpu/WGSL    │ │ Video (ffmpeg│ │ Export     │ │  │
│  │  │ shapes/text  │ │ 22+ passes   │ │  decode)     │ │ PNG/GIF/MP4│ │  │
│  │  └──────────────┘ └──────────────┘ └──────────────┘ └────────────┘ │  │
│  └─────────────────────────────────────────────────────────────────────┘  │
│           │                    │                          │                │
│           ▼                    ▼                          ▼                │
│  ┌─────────────────────────────────────────────────────────────────────┐  │
│  │                        am-core (pure Rust)                          │  │
│  │  Scene XML │ Keyframes │ Easing │ Effects │ Audio │ Alight │ Store │  │
│  └─────────────────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────────────────┘
                              │
          ┌───────────────────┼───────────────────┐
          ▼                   ▼                   ▼
   ┌─────────────┐    ┌─────────────┐    ┌─────────────┐
   │ am-desktop  │    │  am-android │    │   am-ios    │
   │ (Linux/Win) │    │ (ARM64/ARM) │    │ (ARM64)     │
   │ rfd, tray,  │    │ JNI glue,   │    │ ObjC glue,  │
   │ shortcuts,  │    │ foreground  │    │ background, │
   │ installer   │    │ service,    │    │ push,       │
   │ MSI/AppImage│    │ Play billing│    │ TestFlight  │
   └─────────────┘    └─────────────┘    └─────────────┘
          │                   │                   │
          ▼                   ▼                   ▼
   ┌─────────────────────────────────────────────────────────────┐
   │                    am-ai (optional, dynamic)                │
   │  ONNX Runtime: cutout, enhance, denoise, interpolate,      │
   │  remove, captions, matte — downloaded at runtime, not in    │
   │  binary. Foss build excludes; Compatible build includes.   │
   └─────────────────────────────────────────────────────────────┘
```

---

## CRATE STRUCTURE (Final)

| Crate | Purpose | Platform | Lines (est) |
|-------|---------|----------|-------------|
| `am-core` | Scene model, keyframes, easing, effects catalog, Alight I/O, audio, colors, XML | All (no-std compatible) | ~25k |
| `am-render` | Skia 2D + wgpu/WGSL, video decode, export PNG/GIF/MP4/WAV | Desktop, Android, iOS | ~35k |
| `am-mcp` | JSON-RPC 2.0 server (stdio, WebSocket, TCP) | All | ~15k |
| `am-ui` | Slint components (editor, timeline, preview, panels) | Desktop | ~25k |
| `am-engine` | Render loop, cached playback, frame server, audio mix | All | ~15k |
| `am-desktop` | Native desktop: file dialogs, menus, tray, shortcuts, installer, updater | Linux, Windows | ~12k |
| `am-android` | JNI glue, Activity/Service, foreground service, Play billing, scoped storage | Android 8+ | ~20k |
| `am-ios` | ObjC/Swift glue, AppDelegate, background modes, push, TestFlight | iOS 15+ | ~15k |
| `am-assets` | Font loading, effect catalog hot-reload, asset management | All | ~8k |
| `am-tools` | Custom tools (WASM sandbox), video downloader, community sync | Desktop, Android | ~12k |
| `am-ai` | ONNX Runtime wrapper, model registry, 7 AI pipelines | Desktop, Android (dynamic lib) | ~20k |
| `am-fla` | Optional: FLA/After Effects import | Desktop | ~8k |
| `am-app` | Desktop binary entry (GUI, headless, MCP) | Linux, Windows | ~5k |
| `am-apk` | Android APK/AAB builder (Gradle + cargo-apk) | Android | ~3k build scripts |
| `am-ipa` | iOS IPA builder (xcodebuild + cargo-bundle) | iOS | ~3k build scripts |

**Total: ~215k lines Rust + build scripts**

---

## BUILD MATRIX

| Target | Toolchain | Output | Variants |
|--------|-----------|--------|----------|
| **Linux** | `x86_64-unknown-linux-gnu` + `aarch64-unknown-linux-gnu` | `am-app` (AppImage, .deb, .rpm, tar.gz) | foss, compatible |
| **Windows** | `x86_64-pc-windows-msvc` + `aarch64-pc-windows-msvc` | `am-app.exe` (MSI, .exe, .zip) | foss, compatible |
| **Android** | `aarch64-linux-android` + `armv7-linux-androideabi` + `x86_64-linux-android` | `app-foss.apk`, `app-compat.apk`, `app.aab` | foss, compatible |
| **iOS** | `aarch64-apple-ios` + `aarch64-apple-ios-sim` | `AbsentMotion.ipa` | foss, compatible |

### Variant Definitions

| Feature | `foss` | `compatible` |
|---------|--------|--------------|
| AI runtime (`am-ai`) | ❌ Excluded | ✅ Included (dynamic load) |
| Proprietary codecs (HEVC, AAC via ffmpeg) | ❌ | ✅ |
| Google Play Billing | ❌ | ✅ |
| Crashlytics/Firebase | ❌ | ✅ |
| Telemetry (opt-in) | ❌ | ✅ |
| DRM/Encrypted media | ❌ | ✅ |
| Binary size | ~45 MB | ~75 MB + AI models |

---

## VERSIONING SCHEME

```
6.1.1-rust           # First Rust release, matches Kotlin 6.1.1 feature set
6.1.1-rust-foss      # Foss variant (FDroid, GitHub Releases)
6.1.1-rust-compat    # Compatible variant (Play Store, Windows Store, TestFlight)
6.1.2-rust           # Bugfix
6.2.0-rust           # Minor feature
7.0.0-rust           # Major (breaking API)
```

**Cargo.toml version sync:**
```toml
# All crates share version via workspace
[workspace]
version = "6.1.1-rust"
```

**Build script injects variant:**
```bash
# Linux/Windows
cargo build --release --features compat   # → 6.1.1-rust-compat
cargo build --release                     # → 6.1.1-rust-foss

# Android
./gradlew assembleFossRelease             # → app-foss-6.1.1-rust.apk
./gradlew assembleCompatRelease           # → app-compat-6.1.1-rust.apk
./gradlew bundleCompatRelease             # → app-compat-6.1.1-rust.aab

# iOS
xcodebuild -scheme AbsentMotion -configuration FossRelease    # → AbsentMotion-foss-6.1.1-rust.ipa
xcodebuild -scheme AbsentMotion -configuration CompatRelease # → AbsentMotion-compat-6.1.1-rust.ipa
```

---

## PLATFORM-SPECIFIC IMPLEMENTATION DETAILS

### LINUX (Desktop)

**Dependencies:**
```bash
# Build deps
pkg-config clang libclang-dev \
libxkbcommon-dev libxkbcommon-x11-dev \
libx11-dev libxcb1-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
libwayland-dev libfontconfig1-dev libgl1-mesa-dev libegl1-mesa-dev libvulkan-dev \
libgtk-3-dev libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev
```

**Cargo features:**
```toml
[features]
default = ["wayland", "x11", "dbus", "gtk", "appindicator"]
wayland = ["am-desktop/wayland", "slint/wayland"]
x11 = ["am-desktop/x11", "slint/x11"]
dbus = ["am-desktop/dbus"]
gtk = ["am-desktop/gtk", "rfd/gtk"]
appindicator = ["am-desktop/appindicator"]
foss = []
compat = ["am-ai", "ffmpeg/hevc", "ffmpeg/aac"]
```

**Installer:** `cargo-bundle --format appimage,deb,rpm` + custom `.desktop` + `update-desktop-database`

**System integration:**
- `am-desktop::thumbnails` → `/usr/share/thumbnailers/absentmotion.thumbnailer`
- `am-desktop::mime` → `application/x-absentmotion-project` + `xdg-mime`
- `am-desktop::shortcuts` → global hotkeys via `dbus` + `gtk`
- Auto-updater: checks GitHub Releases, downloads AppImage, verifies signature, replaces atomic

### WINDOWS (Desktop)

**Dependencies:**
```bash
# Visual Studio 2022 + Windows SDK 10.0.22621+
# Rust: stable-msvc
# LLVM/Clang for bindgen (if needed)
```

**Cargo features:**
```toml
default = ["windows", "msi", "tray", "shortcuts", "webview2"]
windows = ["am-desktop/windows", "slint/winit"]
msi = ["am-desktop/msi", "wix"]
tray = ["am-desktop/tray", "tray-icon"]
shortcuts = ["am-desktop/shortcuts", "global-hotkey"]
webview2 = ["am-desktop/webview2", "webview2-com"]
foss = []
compat = ["am-ai", "ffmpeg/hevc", "ffmpeg/aac", "play-billing"]
```

**Installer:** WiX Toolset v3.14+ → `AbsentMotion-6.1.1-rust-compat.msi` (per-user + machine)
- Signed with EV cert (timestamped)
- Auto-updater: downloads MSI, verifies signature, runs `/quiet /norestart`

**System integration:**
- Thumbnail provider: COM `IThumbnailProvider` → `am-desktop::thumbnails`
- File association: `HKCR\.amproj` → `AbsentMotion.Project`
- Jump List: recent projects, new project, export
- Protocol handler: `absentmotion://open?path=...`

### ANDROID 8+ (API 26+)

**Architecture:**
```
┌─────────────────────────────────────────────────────────────┐
│                    Android App (Kotlin thin shell)          │
│  ┌─────────────┐ ┌─────────────┐ ┌─────────────┐           │
│  │ MainActivity│ │RenderService│ │ExportService│           │
│  │  (UI/Slint) │ │  (am-render)│ │  (am-render)│           │
│  └──────┬──────┘ └──────┬──────┘ └──────┬──────┘           │
│         │               │               │                   │
│         ▼               ▼               ▼                   │
│  ┌─────────────────────────────────────────────────────┐   │
│  │              JNI Bridge (am-android)                │   │
│  │  - Scene → Rust | Frame ← Rust | Audio ← Rust       │   │
│  │  - Lifecycle: onCreate/Start/Resume/Pause/Stop/Destroy│   │
│  │  - Scoped Storage (SAF) + MediaStore                │   │
│  │  - Foreground Service (export/render)               │   │
│  └─────────────────────────────────────────────────────┘   │
│         │               │               │                   │
│         ▼               ▼               ▼                   │
│  ┌─────────────────────────────────────────────────────┐   │
│  │              Rust Core (am-core, am-render, ...)    │   │
│  │  Compiled as cdylib: libabsentmotion.so             │   │
│  └─────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────┘
```

**Gradle + Cargo integration:**
```gradle
// build.gradle.kts
plugins { id("org.mozilla.rust-android-gradle") version "0.9.0" }

android {
    ndkVersion = "27.0.12077973"
    defaultConfig {
        ndk {
            abiFilters.addAll(listOf("arm64-v8a", "armeabi-v7a", "x86_64"))
        }
    }
    // Foss variant
    buildTypes {
        fossRelease {
            isMinifyEnabled = false
            matchingFallbacks = listOf("release")
        }
        compatRelease {
            isMinifyEnabled = true
            proguardFiles("proguard-compat.pro")
        }
    }
    flavorDimensions = "variant"
    productFlavors {
        foss { dimension = "variant"; buildConfigField("boolean", "FOSS", "true") }
        compat { dimension = "variant"; buildConfigField("boolean", "FOSS", "false") }
    }
}

// Cargo.toml (am-android)
[package]
name = "am-android"
crate-type = ["cdylib"]

[target.aarch64-linux-android]
linker = "aarch64-linux-android26-clang"

[target.armv7-linux-androideabi]
linker = "armv7-linux-androideabi26-clang"

[features]
default = ["jni", "scoped-storage", "foreground-service"]
compat = ["am-ai", "billing", "crashlytics", "hevc"]
```

**JNI Exports (am-android/src/lib.rs):**
```rust
#[no_mangle]
pub extern "system" fn Java_app_absentmotion_engine_NativeEngine_nativeInit(
    env: JNIEnv, class: JClass, assets: jobject, cache_dir: jstring
) -> jlong { ... }

#[no_mangle]
pub extern "system" fn Java_app_absentmotion_engine_NativeEngine_nativeRenderFrame(
    env: JNIEnv, class: JClass, ptr: jlong, scene_json: jstring, time_ms: jint, w: jint, h: jint
) -> jobject { /* returns Bitmap */ }

#[no_mangle]
pub extern "system" fn Java_app_absentmotion_export_ExportService_nativeExport(
    env: JNIEnv, class: JClass, ptr: jlong, config_json: jstring
) -> jboolean { ... }
```

**Foreground Service (Export/Render):**
```kotlin
// ExportService.kt (thin)
class ExportService : Service() {
    private val nativePtr: Long = NativeEngine.nativeInit(...)
    override fun onStartCommand(intent: Intent, flags: Int, startId: Int): Int {
        val config = intent.getStringExtra("config") ?: return START_NOT_STICKY
        val result = NativeEngine.nativeExport(nativePtr, config)
        stopSelf()
        START_NOT_STICKY
    }
}
```

**Foss vs Compat APK:**
```bash
# Foss (FDroid, GitHub)
./gradlew :app:assembleFossRelease
# → app/build/outputs/apk/foss/release/app-foss-6.1.1-rust.apk (no AI, no HEVC, no billing)

# Compat (Play Store)
./gradlew :app:bundleCompatRelease
# → app/build/outputs/bundle/compatRelease/app-compat-6.1.1-rust.aab
# Includes: am-ai (dynamic), Play Billing, Crashlytics, HEVC decoder
```

**Permissions (Foss minimal):**
```xml
<!-- Foss -->
<uses-permission android:name="android.permission.INTERNET" />
<uses-permission android:name="android.permission.FOREGROUND_SERVICE" />
<uses-permission android:name="android.permission.READ_MEDIA_IMAGES" />
<uses-permission android:name="android.permission.READ_MEDIA_VIDEO" />
<uses-permission android:name="android.permission.READ_MEDIA_AUDIO" />

<!-- Compat adds -->
<uses-permission android:name="com.android.vending.BILLING" />
<uses-permission android:name="android.permission.POST_NOTIFICATIONS" />
```

### iOS 15+ (ARM64)

**Architecture:**
```
┌─────────────────────────────────────────────────────────────┐
│                    iOS App (Swift thin shell)               │
│  ┌─────────────┐ ┌─────────────┐ ┌─────────────┐           │
│  │AppDelegate  │ │MetalView    │ │Background   │           │
│  │(UI/Slint)   │ │(am-render)  │ │Task (export)│           │
│  └──────┬──────┘ └──────┬──────┘ └──────┬──────┘           │
│         │               │               │                   │
│         ▼               ▼               ▼                   │
│  ┌─────────────────────────────────────────────────────┐   │
│  │              ObjC Bridge (am-ios)                   │   │
│  │  - Scene → Rust | Frame ← Rust | Audio ← Rust       │   │
│  │  - Lifecycle: applicationDidFinishLaunching/...     │   │
│  │  - Background processing (BGProcessingTask)         │   │
│  │  - FileProvider + DocumentPicker                    │   │
│  └─────────────────────────────────────────────────────┘   │
│         │               │               │                   │
│         ▼               ▼               ▼                   │
│  ┌─────────────────────────────────────────────────────┐   │
│  │              Rust Core (staticlib)                  │   │
│  │  Compiled as staticlib: libabsentmotion.a           │   │
│  │  Linked into .app via Xcode                          │   │
│  └─────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────┘
```

**Cargo + Xcode integration:**
```toml
# Cargo.toml (am-ios)
[package]
name = "am-ios"
crate-type = ["staticlib"]

[target.aarch64-apple-ios]
linker = "aarch64-apple-ios-clang"
rustflags = ["-C", "link-arg=-Wl,-undefined,dynamic_lookup"]

[features]
default = ["metal", "background-tasks", "file-provider"]
compat = ["am-ai", "push", "storekit", "hevc"]
```

**Swift Bridge (am-ios/Sources/AmBridge.swift):**
```swift
@_cdecl("am_ios_init")
public func am_ios_init(bundlePath: UnsafePointer<CChar>, cachePath: UnsafePointer<CChar>) -> UInt64 { ... }

@_cdecl("am_ios_render_frame")
public func am_ios_render_frame(ptr: UInt64, sceneJson: UnsafePointer<CChar>, timeMs: Int32, w: Int32, h: Int32) -> MTLTexture? { ... }

@_cdecl("am_ios_export")
public func am_ios_export(ptr: UInt64, configJson: UnsafePointer<CChar>) -> Bool { ... }
```

**Metal Integration (am-render/metal_renderer.rs):**
```rust
// Uses same WGSL shaders via naga → MSL translation
// Or native MSL shaders for performance
pub struct MetalRenderer {
    device: MTLDevice,
    command_queue: MTLCommandQueue,
    pipelines: HashMap<u8, MTLRenderPipelineState>,
}
```

**Xcode Project (AbsentMotion.xcodeproj):**
- Target: `AbsentMotion` (iOS App)
- Rust staticlib linked via `Build Phases → Link Binary With Libraries`
- `Build Rules` for `.rs` → `cargo build --target aarch64-apple-ios`
- Schemes: `AbsentMotion-Foss`, `AbsentMotion-Compat`
- Configurations: `FossRelease`, `CompatRelease`, `Debug`

**Info.plist (Foss minimal):**
```xml
<key>UIFileSharingEnabled</key><true/>
<key>LSSupportsOpeningDocumentsInPlace</key><true/>
<key>UIBackgroundModes</key><array><string>processing</string></array>
<key>NSPhotoLibraryUsageDescription</key><string>Import media for projects</string>

<!-- Compat adds -->
<key>NSAppTransportSecurity</key><dict><key>NSAllowsArbitraryLoads</key><true/></dict>
<key>SKAdNetworkItems</key><array>...</array>
```

**IPA Build:**
```bash
# Foss
xcodebuild -scheme AbsentMotion -configuration FossRelease \
  -destination 'generic/platform=iOS' \
  -archivePath build/AbsentMotion-foss.xcarchive archive
xcodebuild -exportArchive -archivePath build/AbsentMotion-foss.xcarchive \
  -exportOptionsPlist export-foss.plist -exportPath build/ipa
# → build/ipa/AbsentMotion-foss-6.1.1-rust.ipa

# Compat (App Store Connect)
xcodebuild -scheme AbsentMotion -configuration CompatRelease \
  -destination 'generic/platform=iOS' \
  -archivePath build/AbsentMotion-compat.xcarchive archive
xcodebuild -exportArchive -archivePath build/AbsentMotion-compat.xcarchive \
  -exportOptionsPlist export-appstore.plist -exportPath build/ipa
# → build/ipa/AbsentMotion-compat-6.1.1-rust.ipa
```

---

## CI/CD PIPELINE (GitHub Actions)

```yaml
# .github/workflows/release.yml
name: Release Build

on:
  workflow_dispatch:
    inputs:
      version:
        description: 'Version (e.g. 6.1.1-rust)'
        required: true
      variant:
        type: choice
        options: [foss, compat, both]
        default: both

jobs:
  # LINUX
  linux:
    runs-on: ubuntu-latest
    strategy:
      matrix:
        variant: [foss, compat]
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - uses: Swatinem/rust-cache@v2
      - name: Install deps
        run: sudo apt-get update && sudo apt-get install -y ... (see Linux deps)
      - name: Build
        run: |
          cargo build --release ${{ matrix.variant == 'compat' && '--features compat' || '' }}
      - name: Bundle
        run: cargo bundle --format appimage,deb,rpm
      - name: Upload
        uses: actions/upload-artifact@v4
        with:
          name: linux-${{ matrix.variant }}
          path: target/release/bundle/**

  # WINDOWS
  windows:
    runs-on: windows-latest
    strategy:
      matrix:
        variant: [foss, compat]
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with: { components: rustfmt }
      - uses: Swatinem/rust-cache@v2
      - name: Build
        shell: pwsh
        run: cargo build --release ${{ matrix.variant == 'compat' && '--features compat' || '' }}
      - name: MSI
        shell: pwsh
        run: cargo bundle --format msi
      - name: Sign
        if: matrix.variant == 'compat'
        run: signtool sign /tr http://timestamp.digicert.com /fd sha256 target/release/bundle/msi/*.msi
      - name: Upload
        uses: actions/upload-artifact@v4
        with:
          name: windows-${{ matrix.variant }}
          path: target/release/bundle/**

  # ANDROID
  android:
    runs-on: ubuntu-latest
    strategy:
      matrix:
        variant: [foss, compat]
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-java@v4
        with: { distribution: 'temurin', java-version: '17' }
      - uses: dtolnay/rust-toolchain@stable
        with: { targets: aarch64-linux-android,armv7-linux-androideabi,x86_64-linux-android }
      - uses: Swatinem/rust-cache@v2
      - name: Setup Android SDK
        uses: android-actions/setup-android@v3
        with: { ndk-version: r27b, api-level: 34 }
      - name: Build APK/AAB
        run: |
          cd android
          ./gradlew assemble${{ matrix.variant == 'foss' && 'Foss' || 'Compat' }}Release
      - name: Upload
        uses: actions/upload-artifact@v4
        with:
          name: android-${{ matrix.variant }}
          path: app/build/outputs/**/*.apk, **/*.aab

  # iOS
  ios:
    runs-on: macos-latest
    strategy:
      matrix:
        variant: [foss, compat]
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with: { targets: aarch64-apple-ios,aarch64-apple-ios-sim }
      - uses: Swatinem/rust-cache@v2
      - name: Select Xcode
        run: sudo xcode-select -s /Applications/Xcode_15.4.app
      - name: Build IPA
        run: |
          xcodebuild -scheme AbsentMotion -configuration ${{ matrix.variant == 'foss' && 'FossRelease' || 'CompatRelease' }} \
            -destination 'generic/platform=iOS' -archivePath build/AbsentMotion.xcarchive archive
          xcodebuild -exportArchive -archivePath build/AbsentMotion.xcarchive \
            -exportOptionsPlist export-${{ matrix.variant }}.plist -exportPath build/ipa
      - name: Upload
        uses: actions/upload-artifact@v4
        with:
          name: ios-${{ matrix.variant }}
          path: build/ipa/*.ipa

  # RELEASE
  release:
    needs: [linux, windows, android, ios]
    runs-on: ubuntu-latest
    if: github.event.inputs.variant != 'both' || success()
    steps:
      - uses: actions/download-artifact@v4
        with:
          pattern: *-foss, *-compat
          merge-multiple: true
      - name: Create Release
        uses: softprops/action-gh-release@v1
        with:
          tag_name: ${{ github.event.inputs.version }}
          name: AbsentMotion ${{ github.event.inputs.version }}
          files: |
            linux-*/AbsentMotion-*.AppImage
            linux-*/absentmotion_*_amd64.deb
            windows-*/AbsentMotion-*.msi
            android-*/app-*-${{ github.event.inputs.version }}.apk
            android-*/app-*-${{ github.event.inputs.version }}.aab
            ios-*/AbsentMotion-*-${{ github.event.inputs.version }}.ipa
          generate_release_notes: true
```

---

## MIGRATION CHECKLIST (Kotlin → Rust)

| Kotlin Module | Files | Rust Crate | Status |
|---------------|-------|------------|--------|
| `shared/kotlin/app/absentmotion/model` | 27 | `am-core` | ✅ 95% |
| `shared/kotlin/app/absentmotion/engine` | 4 | `am-core` + `am-engine` | ✅ 80% |
| `shared/kotlin/app/absentmotion/library` | 24 | `am-core::store` + `am-tools` | ✅ 70% |
| `shared/kotlin/app/absentmotion/editor` | 30 | `am-ui` | ❌ 10% |
| `shared/kotlin/app/absentmotion/ui/editor/*` | 96 | `am-ui` | ❌ 5% |
| `shared/kotlin/app/absentmotion/ui/home/*` | 46 | `am-ui` + `am-desktop` | ❌ 5% |
| `shared/kotlin/app/absentmotion/effects` | 6 | `am-core::effects` | ✅ 100% |
| `shared/kotlin/app/absentmotion/export` | 19 | `am-render::export` + `am-engine` | ✅ 60% |
| `shared/kotlin/app/absentmotion/media` | 19 | `am-render::video` + `am-engine` | ✅ 40% |
| `shared/kotlin/app/absentmotion/audio` | 14 | `am-core::audio` + `am-engine` | ✅ 50% |
| `shared/kotlin/app/absentmotion/ai` | 17 | `am-ai` | ❌ 0% |
| `shared/kotlin/app/absentmotion/fonts` | 6 | `am-assets::fonts` | ✅ 30% |
| `shared/kotlin/app/absentmotion/brushes` | 3 | `am-tools` | ❌ 0% |
| `shared/kotlin/app/absentmotion/tools` | 20 | `am-tools` | ❌ 0% |
| `shared/kotlin/app/absentmotion/compat` | 4 | `am-fla` (optional) | ❌ 0% |
| `shared/kotlin/app/absentmotion/desk` | 4 | `am-desktop` | ❌ 0% |
| `pc/src/standins/kotlin/...` | 200+ | `am-desktop` + `am-android` + `am-ios` | ❌ 0% |
| `android/src/main/kotlin/...` | 433 | `am-android` (JNI bridge only) | ❌ 0% |
| `shared/cpp/*.cpp` | 39 | `am-render` + `am-ai` (partial) | ✅ 40% |

**Total Kotlin files to eliminate: ~1,183**

---

## TIMELINE (Realistic)

| Phase | Weeks | Focus | Deliverable |
|-------|-------|-------|-------------|
| 0 | 2 | Setup | Cargo workspace, CI, build scripts for all 4 platforms |
| 1 | 4 | Core | `am-core` 100% parity, `am-render` visual parity |
| 2 | 6 | Desktop UI | `am-ui` + `am-desktop` + `am-app` — working editor Linux/Win |
| 3 | 4 | Android | `am-android` JNI + thin Kotlin shell → APK/AAB (foss+compat) |
| 4 | 4 | iOS | `am-ios` ObjC bridge + Swift shell → IPA (foss+compat) |
| 5 | 4 | Engine | `am-engine` cached playback, audio mix, frame server |
| 6 | 3 | AI | `am-ai` ONNX runtime + 7 pipelines (dynamic load) |
| 7 | 2 | Tools | `am-tools`, `am-assets`, `am-fla` |
| 8 | 2 | Polish | Installers, updaters, telemetry, crash reporting, docs |
| 9 | 1 | Release | Version `6.1.1-rust`, all 8 artifacts, FDroid/Play/TestFlight |

**Total: ~32 weeks (8 months) for v1.0 Rust release**

---

## VERIFICATION CRITERIA (Definition of Done)

```bash
# Zero Kotlin/Java
find . -name "*.kt" -o -name "*.java" | wc -l  # → 0

# All tests pass
cargo test --workspace --all-targets  # → 100% green

# All platforms build
cargo build --release --target x86_64-unknown-linux-gnu
cargo build --release --target x86_64-pc-windows-msvc
cargo build --release --target aarch64-linux-android
cargo build --release --target aarch64-apple-ios

# Artifacts exist
ls target/release/bundle/appimage/AbsentMotion-6.1.1-rust-foss.AppImage
ls target/release/bundle/msi/AbsentMotion-6.1.1-rust-compat.msi
ls android/app/build/outputs/apk/foss/release/app-foss-6.1.1-rust.apk
ls android/app/build/outputs/bundle/compatRelease/app-compat-6.1.1-rust.aab
ls build/ipa/AbsentMotion-foss-6.1.1-rust.ipa
ls build/ipa/AbsentMotion-compat-6.1.1-rust.ipa

# Smoke test each
./AbsentMotion-6.1.1-rust-foss.AppImage --headless --scene test.xml --out test.png
./AbsentMotion-6.1.1-rust-compat.msi /quiet
adb install app-foss-6.1.1-rust.apk && adb shell am start -n app.absentmotion/.MainActivity
# iOS: install via TestFlight / AltStore

# Visual regression
cargo test --test visual_regression  # pixel-diff vs Kotlin refs
```

---

## RISKS & MITIGATIONS

| Risk | Probability | Impact | Mitigation |
|------|-------------|--------|------------|
| Slint on Android/iOS immature | High | High | Start Phase 3/4 early; fallback to native UI for complex parts |
| wgpu on mobile (Vulkan/Metal) bugs | Medium | High | Test on real devices weekly; fallback to Skia-only |
| ONNX Runtime mobile size | Medium | Medium | Dynamic loading; foss build excludes entirely |
| JNI/ObjC bridge perf | Low | Medium | Zero-copy where possible; batch calls |
| Play Store/App Store review | Medium | Low | Separate compat variant; foss for direct distribution |
| Binary size (Rust + Skia + wgpu) | High | Medium | LTO, strip, split debug; target <80MB compat |

---

## NEXT IMMEDIATE ACTIONS

1. **Week 1-2:** Initialize all crate skeletons, CI matrix for 4 platforms, `cargo-apk`, `cargo-bundle`, Xcode project template
2. **Week 3-6:** Complete `am-core` + `am-render` parity (already 85-90% done)
3. **Week 7-12:** `am-ui` + `am-desktop` → working Linux/Windows editor
4. **Parallel Week 7-14:** `am-android` + `am-ios` bridges
5. **Week 15+:** Engine, AI, Tools, Polish

---

*This plan is executable. Every crate, platform, and build variant is defined. Start with Phase 0 infrastructure.*