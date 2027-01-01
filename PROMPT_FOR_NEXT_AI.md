# PROMPT FOR NEXT AI — AbsentMotion Complete Rust Rewrite

## YOUR MISSION
Fully rewrite AbsentMotion (Alight Motion alternative) from Kotlin to **100% Rust**. Zero `.kt`/`.java` lines remaining. Build for **Linux, Windows, Android 8+ (foss+compat), iOS 15+ (foss+compat)**. Version: `6.1.1-rust`, `6.1.1-rust-foss`, `6.1.1-rust-compat`.

---

## REPOSITORY STATE
- **Main Rust repo:** `varenyasm/absentmotion-rust` (branch `main`)
- **Upstream Kotlin repo:** `varenyasm/AbsentMotion` (branch `rust-rewrite` for reference)
- **Local path:** `C:\Users\varenya\AbsentMotion-Rust`
- **Current phase:** `am-engine` implementation (70% done)
- **Tests:** 11,317 passing in workspace

---

## FILES TO READ FIRST (in order)
1. `FULL_REWRITE_PLAN.md` — **MASTER PLAN** with all phases, crate structure, build matrix, CI
2. `REWRITE_PLAN.md` — Phase breakdown, crate inventory, timeline
3. `AI_CONTINUATION_PROMPT.md` — This exact context
4. `workflow.md` — Session log (update after each session)
5. `Cargo.toml` (workspace root) — 15 crates, version `6.1.1-rust`
6. `crates/am-core/src/lib.rs` — Core exports
7. `crates/am-render/src/lib.rs` — Renderer exports
8. `crates/am-engine/src/lib.rs` — Engine module structure

---

## CURRENT STATE (as of last session)

### ✅ DONE
- Workspace with 15 crates configured
- `am-core`: Scene XML, keyframes, easing, effects catalog, Alight import/export, audio, colors
- `am-render`: Skia 2D + wgpu/WGSL (22 effect passes), export PNG/GIF/MP4/WAV, LRU video cache
- `am-mcp`: 31 JSON-RPC tools over stdio
- `am-ui` + `am-app`: Slint skeleton, headless/MCP/headless modes
- `am-engine` (70%): `PreviewCache`, `FrameServer`, `RenderLoop`, `Playback`, `ExportQueue` (PNG/GIF/MP4/WAV)
- CI: `.github/workflows/rust-build.yml` passes on Linux + Windows
- Tests: 11,317 passing

### 🔄 IN PROGRESS — `am-engine` compilation fixes needed
Run `cargo check -p am-engine` — fix remaining errors:
1. `cache.rs:122` — `peek()` needs `mut` on lock (line 121: `let mut cache = ...`)
2. `frame_server.rs` — Already fixed (HybridRenderer::new(true), no SkiaRenderOptions)
3. `playback.rs` — Already fixed (Scene::new with XML string)
4. `export.rs` — `clamp` type mismatches fixed (cast `scene.total_time() as i32`)

### ⏳ NEXT MODULES TO IMPLEMENT in `am-engine`
- `asset_pipeline.rs` — Font/effect hot-reload with `am-assets`
- `timeline.rs` — Keyframe timeline utilities for editor
- `render_graph.rs` — Render graph for complex multi-pass scenes

---

## DISK SPACE MANAGEMENT (CRITICAL)
**After EVERY build/test run, execute:**
```bash
# Clean build artifacts
rm -rf target/
rm -rf build/
# Clean cargo registry cache (huge!)
rm -rf ~/.cargo/registry
```
**Free space target:** >15 GB before starting, >10 GB during work.

---

## BUILD & TEST COMMANDS
```bash
# Format check (must pass)
cargo fmt --all --check

# Full workspace check
cargo check --workspace

# Tests (must all pass)
cargo test --workspace

# Single crate
cargo test -p am-engine
cargo test -p am-render
```

---

## GIT WORKFLOW
```bash
# After verified green:
git add -A
git commit -m "crate: description"
git push varenyasm rust-rewrite
git push absentmotion-rust rust-rewrite:main
```

---

## PHASE ORDER (from FULL_REWRITE_PLAN.md)

| Phase | Crates | Target |
|-------|--------|--------|
| 2 | `am-engine` | **CURRENT** — finish compilation, add missing modules |
| 3 | `am-ui` + `am-desktop` + `am-app` | Desktop editor (Slint) |
| 4 | `am-android` | JNI bridge (`cdylib`), thin Kotlin Activity/Service |
| 5 | `am-ios` | ObjC bridge (`staticlib`), Swift shell, Metal renderer |
| 6 | `am-assets`, `am-tools`, `am-fla` | Fonts, tools, FLA import |
| 7 | `am-ai` | ONNX Runtime + 7 pipelines (dynamic load) |
| 8 | `am-apk`, `am-ipa` | Build scripts, signing |
| 9 | Release | `6.1.1-rust` all 8 artifacts |

---

## BUILD MATRIX (4 platforms × 2 variants)

| Platform | Target | Output |
|----------|--------|--------|
| Linux | x86_64 + aarch64 | AppImage, .deb, .rpm, tar.gz |
| Windows | x86_64 + aarch64 | MSI, .exe, .zip |
| Android 8+ | arm64-v8a, armeabi-v7a, x86_64 | APK (foss), APK+AAB (compat) |
| iOS 15+ | aarch64 + sim | .ipa (foss/compat) |

**Variant defs:**
- `foss` — No AI, no HEVC/AAC, no Play Billing, no telemetry
- `compat` — AI included, HEVC/AAC, Play Billing, Crashlytics

---

## CRATE ARCHITECTURE (15 crates)
```
am-core       → Scene, keyframes, easing, effects, Alight, audio, XML
am-render     → Skia + wgpu, 22 WGSL passes, export, video cache
am-engine     → Render loop, cache, frame server, playback, export queue
am-ui         → Slint components (editor, timeline, preview)
am-desktop    → Native: dialogs, menus, tray, shortcuts, installer, updater
am-android    → JNI bridge (cdylib), thin Kotlin shell
am-ios        → ObjC bridge (staticlib), Swift shell, Metal renderer
am-assets     → Font loading, effect catalog hot-reload
am-tools      → Custom tools (WASM), video downloader, community sync
am-ai         → ONNX Runtime (cutout, enhance, denoise, interpolate, remove, captions, matte)
am-fla        → Optional: FLA/After Effects import
am-apk        → Android APK/AAB builder (Gradle + cargo-apk)
am-ipa        → iOS IPA builder (xcodebuild + cargo-bundle)
am-mcp        → JSON-RPC 2.0 server (stdio, WS, TCP)
am-app        → Desktop binary entry (GUI, headless, MCP)
```

---

## CI/CD
`.github/workflows/rust-build.yml` already exists and passes. Add `release.yml` for multi-platform releases (see `FULL_REWRITE_PLAN.md`).

---

## VERIFICATION CHECKLIST (Definition of Done)
```bash
# Zero Kotlin/Java
find . -name "*.kt" -o -name "*.java" | wc -l  # → 0

# All tests pass
cargo test --workspace --all-targets  # → 100% green

# All platforms build (when crates ready)
cargo build --release --target x86_64-unknown-linux-gnu
cargo build --release --target x86_64-pc-windows-msvc
cargo build --release --target aarch64-linux-android
cargo build --release --target aarch64-apple-ios

# Clean after each
rm -rf target/ build/ ~/.cargo/registry
```

---

## START NOW
1. `cd C:\Users\varenya\AbsentMotion-Rust`
2. `cargo check -p am-engine` — fix the `cache.rs` mutable borrow error
3. `cargo test -p am-engine` — verify
4. `cargo test --workspace` — full suite
5. `cargo fmt --all --check`
6. Clean: `rm -rf target build ~/.cargo/registry`
7. Update `workflow.md`
8. Commit & push both repos

---

## ESCALATION
If blocked on architecture (Slint on Android, Metal vs wgpu, code signing), **STOP and ask**. Do not guess.

---

## KEY FILES TO MODIFY NEXT
- `crates/am-engine/src/cache.rs` line 121: `let mut cache = self.cache.lock();`
- `crates/am-engine/src/asset_pipeline.rs` (NEW)
- `crates/am-engine/src/timeline.rs` (NEW)
- `crates/am-engine/src/render_graph.rs` (NEW)

---

**VERSION:** `6.1.1-rust`  
**LICENSE:** GPL-3.0-only  
**TARGET:** Zero Kotlin, 4 platforms, 8 artifacts, all tests green.