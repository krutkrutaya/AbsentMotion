# NEXT AI PROMPT #2 — Continue AbsentMotion Rust Rewrite (Phase 3.3 → 9)

## 🎯 MISSION
**Continue the rewrite from where it stopped. 7 stub crates remain. Ship all 8 artifacts.**

---

## 📍 CURRENT STATE (2027-01-02, just verified)

**Rust repo:** `C:\Users\varenya\AbsentMotion-Rust` (committed `fa19bf2`, pushed to `absentmotion-rust` main)  
**Original Kotlin:** `C:\Users\varenya\AbsentMotion` (reference, 390 .kt files — do not modify)  
**Disk:** 11.47 GB free (target/ cleaned). **Clean after EVERY build.**  
**Baseline tests:** 11,354 passed / 0 failed across workspace.

> ⚠️ **HARD RULES — DO THESE EVERY SINGLE TIME:**
> 1. **`rm -rf target/ build/ ~/.cargo/registry` after EVERY build/test run.** Disk drops fast — keep >10 GB free. Never leave `target/` behind.
> 2. **COMMIT AND PUSH after every verified green step.** Never leave uncommitted work.
> 3. **PUSH ORDER (strict):**
>    ```bash
>    # Step A: commit
>    git add -A
>    git commit -m "phase N: description"
>
>    # Step B: push to absentmotion-rust (main) FIRST
>    git push absentmotion-rust rust-rewrite:main
>
>    # Step C: wait for CI green on absentmotion-rust main
>    gh run list --repo varenyasm/absentmotion-rust --limit 1
>    # (must show: status=completed, conclusion=success)
>
>    # Step D: ONLY AFTER CI GREEN — push to AbsentMotion rust-rewrite
>    git push varenyasm rust-rewrite
>    ```
> 4. **Never push to `varenyasm/AbsentMotion` rust-rewrite while CI on `absentmotion-rust` main is red or pending.**

**Push targets recap:**
- `absentmotion-rust` remote → `https://github.com/varenyasm/absentmotion-rust.git` (branch `main`) — push always
- `varenyasm` remote → `https://github.com/varenyasm/AbsentMotion.git` (branch `rust-rewrite`) — push **only after green CI**

### ✅ DONE (committed `fa19bf2`)

| Crate | Files | Lines | Tests | Status |
|-------|-------|-------|-------|--------|
| `am-engine` | 10 | 2,616 | 24 | ✅ COMPLETE |
| `am-desktop` | 7 | 780 | 9 | ✅ COMPLETE |
| `am-assets` | 4 | 361 | 4 | ✅ COMPLETE |
| `am-core`, `am-render`, `am-mcp`, `am-ui`, `am-app` | — | — | 11,317 | ✅ from before |

### ⏳ STUBS (1 file each, ~6 lines — IMPLEMENT NOW)

| Crate | Phase | What to build |
|-------|-------|---------------|
| `am-android` | 4 | JNI bridge (`cdylib`), thin Kotlin shell in `android/` |
| `am-ios` | 5 | ObjC bridge (`staticlib`), Swift shell in `ios/`, Metal renderer |
| `am-tools` | 6 | WASM sandbox (wasmtime), video downloader, community sync |
| `am-fla` | 6 | FLA/After Effects import |
| `am-ai` | 7 | ONNX Runtime, 7 pipelines (cutout/enhance/denoise/interpolate/remove/captions/matte) |
| `am-apk` | 8 | Gradle + cargo-apk wrapper, signing |
| `am-ipa` | 8 | xcodebuild + cargo-bundle wrapper, signing |

---

## 🚀 STEP 0: VERIFY CLEAN

Already committed (`af85804`) and pushed to both repos (CI green on `absentmotion-rust` main for `fa19bf2`).

```bash
cd C:\Users\varenya\AbsentMotion-Rust
git status --short        # must be clean
rm -rf target/ build/ ~/.cargo/registry   # ensure disk free
```

---

## 📋 PHASE 3.3 — Wire am-app (Desktop Editor CLI + GUI)

**Goal:** `am-app` becomes a working desktop binary that uses `am-engine` + `am-desktop` + `am-assets`.

### CLI modes (in `crates/am-app/src/main.rs`):
```rust
// Usage:
//   am-app                          → GUI (Slint) — default
//   am-app --headless scene.xml     → render preview frames to stdout/pipe
//   am-app --mcp                    → JSON-RPC stdio server (delegate to am-mcp)
//   am-app --export in.xml out.mp4  → export video
//   am-app --import-alight in.xml   → convert Alight Motion project
```

### Implementation:
1. Parse args with `clap` (already in deps? check `Cargo.toml`)
2. `--headless`: load scene via `am_core::Scene::parse`, render N frames via `am_engine::FrameServer`, pipe PNG to stdout
3. `--export`: use `am_engine::ExportQueue` with ffmpeg stdin (WAV/PNG seq)
4. `--import-alight`: use `am_core::alight::import`
5. GUI: launch Slint app from `am-ui` (already has `app.slint`)

### Wire am-desktop:
- Dialogs: `am_desktop::dialogs::FileDialogRequest` for open/save
- Menus: `am_desktop::menus::MenuBar::default_editor()`
- Shortcuts: `am_desktop::shortcuts::ShortcutRegistry`
- Tray: `am_desktop::tray::TrayConfig`
- Updater: `am_desktop::updater::check_for_update`

### Wire am-assets:
- `am_assets::manager::AssetManager` — index fonts/LUTs/textures
- `am_assets::effects::EffectCatalogWatcher` — hot-reload effects
- `am_assets::fonts::FontRegistry` — font loading

### Test:
```bash
cargo test -p am-app
cargo run -p am-app -- --headless testdata/scene.xml --frames 10
```

---

## 📋 PHASE 4 — am-android

### Structure:
```
crates/am-android/
├── Cargo.toml          # crate-type = ["cdylib"]
├── src/
│   ├── lib.rs          # JNI exports
│   ├── jni/
│   │   ├── mod.rs
│   │   ├── engine.rs   # nativeInit, nativeRenderFrame, nativeExport
│   │   └── bridge.rs   # Java↔Rust type conversion
├── android/            # Thin Kotlin shell
│   ├── build.gradle
│   └── src/main/kotlin/app/absentmotion/
│       ├── MainActivity.kt
│       ├── engine/NativeEngine.kt   # JNI declarations
│       ├── render/RenderService.kt
│       └── export/ExportService.kt
└── build.rs            # cargo-apk integration
```

### JNI exports (lib.rs):
```rust
#[no_mangle]
pub extern "system" fn Java_app_absentmotion_engine_NativeEngine_nativeInit(
    env: JNIEnv, class: JClass, width: jint, height: jint, fps: jint,
) -> jlong { ... }

#[no_mangle]
pub extern "system" fn Java_app_absentmotion_engine_NativeEngine_nativeRenderFrame(
    env: JNIEnv, class: JClass, handle: jlong, time_ms: jlong, out_surface: jobject,
) { ... }

#[no_mangle]
pub extern "system" fn Java_app_absentmotion_export_ExportService_nativeExport(
    env: JNIEnv, class: JClass, scene_xml: jstring, out_path: jstring, format: jstring,
) -> jboolean { ... }
```

### Build:
```bash
cargo build -p am-android --target aarch64-linux-android --release
# Output: target/aarch64-linux-android/release/libam_android.so
# Copy to android/app/src/main/jniLibs/arm64-v8a/
```

### Reference Kotlin: `C:\Users\varenya\AbsentMotion/android/src/main/kotlin/app/absentmotion/engine/NativeEngine.kt`

---

## 📋 PHASE 5 — am-ios

### Structure:
```
crates/am-ios/
├── Cargo.toml          # crate-type = ["staticlib"]
├── src/
│   ├── lib.rs          # ObjC exports
│   ├── objc/
│   │   ├── bridge.m    # am_ios_init, am_ios_render_frame, am_ios_export
│   │   └── metal.rs    # Metal renderer (naga WGSL→MSL)
├── ios/
│   ├── AbsentMotion.xcodeproj
│   └── AbsentMotion/
│       ├── AppDelegate.swift
│       ├── MetalView.swift
│       └── DocumentPicker.swift
```

### Reference: `C:\Users\varenya\AbsentMotion/shared/cpp/preview.cpp`, `engine.cpp`

---

## 📋 PHASE 6 — am-tools, am-fla

### am-tools:
- WASM sandbox via `wasmtime` — custom tools (filters, generators)
- Video downloader (yt-dlp wrapper)
- Community sync (GitHub-based preset sharing)

### am-fla:
- Parse `.fla` (ZIP with XML) → convert to `am_core::Scene`
- After Effects `.aep` import (JSON export from AE)

---

## 📋 PHASE 7 — am-ai (ONNX Runtime)

### Only in `compat` build (feature-gated):
```toml
[features]
compat = ["ort", "ndarray"]
```

### Pipelines:
| Pipeline | Model | Input | Output |
|----------|-------|-------|--------|
| Cutout | RVM (Robust Video Matting) | video frame | alpha matte |
| Enhance | Real-ESRGAN | low-res frame | 4x upscale |
| Denoise | DPDFN | noisy frame | clean frame |
| Interpolate | RIFE | 2 frames | middle frame |
| Remove | LaMa | frame + mask | inpainted frame |
| Captions | faster-whisper | audio | SRT subtitles |
| Matte | VideoBackground | frame | background replacement |

### Model registry: `build/mcp/models/`, SHA-256 verify, GPU auto-detect (CUDA/DirectML/CPU).

---

## 📋 PHASE 8 — am-apk, am-ipa (Build Scripts)

### am-apk:
```bash
# Uses: cargo-apk, gradle, NDK r27b, API 34
cargo apk build --release --variant foss
# Output: android/app/build/outputs/apk/foss/release/app-foss-release.apk
```

### am-ipa:
```bash
# Uses: xcodebuild, cargo-bundle, codesign
xcodebuild -scheme FossRelease -configuration Release archive
# Output: build/AbsentMotion-foss.xcarchive → .ipa
```

---

## 📋 PHASE 9 — Release

### 8 artifacts (version `6.1.1-rust`):
| Platform | Foss | Compat |
|----------|------|--------|
| Linux | AppImage + .deb + .rpm | +AI, HEVC |
| Windows | MSI (EV signed) | +AI, HEVC, billing |
| Android | APK (FDroid) | AAB (Play Store) |
| iOS | IPA (AltStore) | IPA (App Store) |

### CI: `.github/workflows/release.yml` — matrix build all 8.

---

## 🧪 VERIFICATION (EVERY PHASE)

```bash
cargo fmt --all --check
cargo check --workspace
cargo test --workspace          # target: 11,354+ tests, 0 failed
rm -rf target/ build/ ~/.cargo/registry   # ALWAYS clean
# Keep >10 GB free
```

---

## 📝 GIT WORKFLOW

```bash
git add -A
git commit -m "phase N: description"

# 1) ALWAYS push to absentmotion-rust main first
git push absentmotion-rust rust-rewrite:main

# 2) Wait for CI green on absentmotion-rust main
gh run list --repo varenyasm/absentmotion-rust --limit 1
#    → status=completed, conclusion=success

# 3) ONLY AFTER GREEN CI → push to AbsentMotion rust-rewrite
git push varenyasm rust-rewrite
```

**Rules:**
- Never push to `varenyasm/AbsentMotion` `rust-rewrite` before `absentmotion-rust` main CI is **green**.
- Never leave uncommitted work — commit every verified step.
- Always clean `target/ build/ ~/.cargo/registry` after builds.

Update `workflow.md` after each session.

---

## 🛑 DONE WHEN

- [ ] All 15 crates implemented (not stubs)
- [ ] 8 release artifacts built
- [ ] Zero `.kt`/`.java` in Rust repo
- [ ] CI green both repos
- [ ] Tagged `v6.1.1-rust`

---

## 🎯 START

```bash
cd C:\Users\varenya\AbsentMotion-Rust
# Step 0: commit current work
# Step 1: implement am-app CLI (Phase 3.3)
# Step 2: am-android (Phase 4)
# ... through Phase 9
```

**SHIP IT ALL. NO EXCUSES.**