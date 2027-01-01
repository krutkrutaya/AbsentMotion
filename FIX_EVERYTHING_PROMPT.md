# FIX EVERYTHING PROMPT — ABSOLUTE MISSION

## 🎯 OBJECTIVE
**Fix ALL compilation errors NOW. Then execute the ENTIRE rewrite plan to 100% completion. Zero tolerance. Zero excuses. Ship it all.**

---

## 📍 CURRENT STATE (as of this second)

**Location:** `C:\Users\varenya\AbsentMotion-Rust`  
**Branch:** `rust-rewrite` (local) → pushes to `varenyasm/AbsentMotion` (branch `rust-rewrite`) AND `varenyasm/absentmotion-rust` (branch `main`)  
**Disk:** Cleaned. 12.3 GB free.  
**Test baseline:** 11,317 tests passing (before these errors).

---

## 🔥 COMPILATION ERRORS TO FIX RIGHT NOW

### ERROR 1: `crates/am-engine/src/frame_server.rs:112`
```rust
cache.put(key.clone(), (*frame).clone());
```
**Problem:** `PreviewCache` has no `put()` method.  
**Fix:** Add `pub fn insert(&self, key: PreviewKey, frame: FrameBuffer)` to `PreviewCache` in `cache.rs`, or use existing `get_or_render` pattern.  
**Location:** `crates/am-engine/src/cache.rs` — add method.

### ERROR 2: `crates/am-engine/src/playback.rs:221`
```rust
let scene = Arc::new(Scene::new(
    "<scene width=\"1920\" height=\"1080\" totalTime=\"10000\" fps=\"30\"></scene>",
    0,
    30,
));
```
**Problem:** `Scene::new` requires 6 args: `title, width, height, fps, total_time, bg_color`.  
**Fix:** Call correctly:
```rust
Scene::new("Default", 1920, 1080, 30, 10000, 0xFF000000)
```
Or use XML parse: `Scene::parse(xml_str).unwrap()`.

---

## 📋 FULL TODO LIST — DO EVERYTHING IN ORDER

### PHASE 0: FIX COMPILATION (DO FIRST)
```bash
cd C:\Users\varenya\AbsentMotion-Rust
cargo check -p am-engine
# Fix each error until: exit code 0
```

**Files to fix:**
1. `crates/am-engine/src/cache.rs` — add `insert()` method to `PreviewCache`
2. `crates/am-engine/src/frame_server.rs` — use `insert()` not `put()`
3. `crates/am-engine/src/playback.rs` — fix `Scene::new` call in `Default` impl
4. `crates/am-engine/src/export.rs` — remove unused `TryRecvError` import
5. `crates/am-engine/src/loop_runner.rs` — remove unused `HybridRenderer` import

### PHASE 1: VERIFY ENGINE
```bash
cargo test -p am-engine
cargo test --workspace
# MUST: 11,317+ tests passing, 0 failed
```

### PHASE 2: AM-ENGINE MISSING MODULES
Create these files in `crates/am-engine/src/`:
- `asset_pipeline.rs` — font/effect hot-reload, integrates with `am-assets`
- `timeline.rs` — keyframe timeline utilities for editor
- `render_graph.rs` — render graph for complex multi-pass scenes

### PHASE 3: AM-UI + AM-DESKTOP + AM-APP (DESKTOP EDITOR)
**Target:** Working Slint editor on Linux/Windows.

**am-ui crate:**
- `app.slint` — main window, layer panel, timeline, preview canvas, properties panel
- `lib.rs` — Slint component exports, Rust↔Slint callbacks

**am-desktop crate:**
- `dialogs.rs` — native file dialogs (rfd)
- `menus.rs` — menubar, context menus, accelerators
- `shortcuts.rs` — global hotkeys (global-hotkey crate)
- `tray.rs` — system tray (tray-icon)
- `updater.rs` — auto-updater (GitHub Releases, signature verify)
- `installer.rs` — MSI (Windows), AppImage/.deb/.rpm (Linux)

**am-app crate:**
- Wire everything: `am-ui` + `am-engine` + `am-desktop` + `am-mcp`
- CLI: `--headless`, `--mcp`, `--export`, `--import-alight`

### PHASE 4: AM-ANDROID (JNI BRIDGE)
**Structure:**
```
crates/am-android/
├── src/lib.rs          # JNI exports (cdylib)
├── jni/
│   ├── engine.rs       # nativeInit, nativeRenderFrame, nativeExport
│   └── bridge.rs       # JNI type conversions
└── android/            # Thin Kotlin shell (MainActivity, RenderService, ExportService)
```

**Key exports:**
```rust
#[no_mangle]
pub extern "system" fn Java_app_absentmotion_engine_NativeEngine_nativeInit(...)
#[no_mangle]
pub extern "system" fn Java_app_absentmotion_engine_NativeEngine_nativeRenderFrame(...)
#[no_mangle]
pub extern "system" fn Java_app_absentmotion_export_ExportService_nativeExport(...)
```

**Gradle:** `cargo-apk` plugin, `rust-android-gradle`, NDK r27b, API 34.

### PHASE 5: AM-IOS (OBJC BRIDGE)
**Structure:**
```
crates/am-ios/
├── src/lib.rs          # ObjC exports (staticlib)
├── objc/
│   ├── bridge.m        # am_ios_init, am_ios_render_frame, am_ios_export
│   └── metal.rs        # Metal renderer (naga WGSL→MSL)
└── ios/                # Swift shell (AppDelegate, MetalView, DocumentPicker)
```

**Xcode:** `AbsentMotion.xcodeproj`, schemes `FossRelease`/`CompatRelease`.

### PHASE 6: AM-ASSETS, AM-TOOLS, AM-FLA
- `am-assets`: font loading (ttf/woff2), effect catalog hot-reload, asset manager
- `am-tools`: WASM sandbox (wasmtime), video downloader (yt-dlp), community sync
- `am-fla`: optional FLA/After Effects import

### PHASE 7: AM-AI (ONNX RUNTIME)
**Crates:** `am-ai` with dynamic loading (not in foss build).
**Pipelines:** cutout (RVM), enhance (Real-ESRGAN), denoise (DPDFN), interpolate (RIFE), remove (LaMa), captions (faster-whisper), matte (VideoBackground).
**Model registry:** downloads to `build/mcp/models/`, SHA-256 verify, GPU auto-detect (CUDA/DirectML/CPU).

### PHASE 8: AM-APK + AM-IPA (BUILD SCRIPTS)
- `am-apk`: Gradle wrapper, `cargo-apk`, signing (Play Store + FDroid)
- `am-ipa`: `xcodebuild` wrapper, `cargo-bundle`, TestFlight/App Store

### PHASE 9: RELEASE & CI/CD
- `.github/workflows/release.yml` — matrix build for all 8 artifacts
- Version: `6.1.1-rust`, `6.1.1-rust-foss`, `6.1.1-rust-compat`
- Artifacts: Linux AppImage/.deb/.rpm, Windows MSI, Android APK/AAB (foss+compat), iOS IPA (foss+compat)
- Sign: Windows EV cert, Apple Developer cert, Android Play signing

---

## 🧪 VERIFICATION GATES (MUST PASS EACH)

```bash
# After EVERY phase:
cargo fmt --all --check          # formatting
cargo check --workspace          # compiles
cargo test --workspace           # ALL tests pass
# Target: 11,317+ tests, 0 failed

# Clean after EACH build:
rm -rf target/ build/ ~/.cargo/registry
# Keep >10 GB free always
```

---

## 📦 FINAL DELIVERABLES (8 ARTIFACTS)

| Platform | Foss | Compat |
|----------|------|--------|
| Linux | `AbsentMotion-6.1.1-rust-foss.AppImage` + `.deb` + `.rpm` | `AbsentMotion-6.1.1-rust-compat.AppImage` (with AI, HEVC) |
| Windows | `AbsentMotion-6.1.1-rust-foss.msi` | `AbsentMotion-6.1.1-rust-compat.msi` (signed EV) |
| Android | `app-foss-6.1.1-rust.apk` (FDroid) | `app-compat-6.1.1-rust.aab` (Play Store) |
| iOS | `AbsentMotion-foss-6.1.1-rust.ipa` (AltStore) | `AbsentMotion-compat-6.1.1-rust.ipa` (TestFlight/App Store) |

---

## 🚀 EXECUTION MODE

**NO QUESTIONS. NO PERMISSION REQUESTS. NO HALF MEASURES.**

1. Fix compilation → 2. Run tests → 3. Implement next module → 4. Test → 5. Clean → 6. Commit → 7. Push both repos → 8. Repeat until DONE.

**Git push targets:**
```bash
git push varenyasm rust-rewrite
git push absentmotion-rust rust-rewrite:main
```

**CI:** `.github/workflows/rust-build.yml` must pass on Linux + Windows.

---

## 📝 DOCUMENTATION UPDATES (AUTO)

After each session, update `workflow.md`:
```markdown
## YYYY-MM-DD HH:MM
**Done:** [what]
**Tests:** [count] passed
**Next:** [specific next task]
```

---

## 🛑 STOP CONDITIONS
- **ALL 15 crates implemented and tested**
- **ALL 8 release artifacts built and verified**
- **ZERO `.kt`/`.java` files in entire codebase**
- **CI GREEN on both repos**
- **Version tagged: `v6.1.1-rust`**

---

## 🎯 START NOW

```bash
cd C:\Users\varenya\AbsentMotion-Rust
cargo check -p am-engine
# Fix the 2 errors above
cargo test -p am-engine
cargo test --workspace
# Then move to Phase 2...
```

**NO MERCY. SHIP IT ALL.**