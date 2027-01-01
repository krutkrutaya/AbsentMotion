# NEXT AI PROMPT — AbsentMotion Rust Rewrite Continuation

## 🎯 MISSION: COMPLETE THE REWRITE TO 100%

**You are the next AI. Finish what was started. Zero Kotlin. Zero Java. 4 platforms. 8 artifacts. All tests green.**

---

## 📍 REPOSITORY STATE (as of 2027-01-02)

| Repo | Branch | Status |
|------|--------|--------|
| `varenyasm/absentmotion-rust` | `main` | **Live**, CI passing |
| `varenyasm/AbsentMotion` | `rust-rewrite` | **Live**, reference |

**Local paths:**
- **Rust rewrite:** `C:\Users\varenya\AbsentMotion-Rust` ← YOU ARE HERE
- **Original Kotlin project:** `C:\Users\varenya\AbsentMotion` ← REFERENCE (390 .kt files, 1183 total with pc/android)

---

## ✅ WHAT'S DONE (Phases 0-2 Complete)

| Phase | Crates | Status |
|-------|--------|--------|
| 0 | Infra | Workspace 15 crates, CI, version `6.1.1-rust` |
| 1 | `am-core`, `am-render` | 100% parity, 22 WGSL passes, 11,317 tests |
| 2 | `am-engine` | **COMPLETE** — 24 new tests, 3 modules added |

### `am-engine` modules (all done):
- `cache.rs` — `PreviewCache` (LRU, 64MB budget, hit rate)
- `frame_server.rs` — `FrameServer` (cached render, timeline sheet)
- `loop_runner.rs` — `RenderLoop` (30fps, coalescing, stats)
- `playback.rs` — `Playback` (speed, loop modes, seek)
- `export.rs` — `ExportQueue` (PNG/GIF/MP4/WAV, ffmpeg stdin)
- `audio.rs` — `mix_scene_audio_to_wav`
- `asset_pipeline.rs` — hot-reload indexer (fonts/effects/media)
- `timeline.rs` — `Timeline`, `KeyframeTrack`, easing interpolation
- `render_graph.rs` — `RenderGraph`, topo sort, cycle detection, invalidation

**All tests:** `cargo test --workspace` → **11,341 passed, 0 failed**  
**Format:** `cargo fmt --all --check` → PASS  
**Build:** `cargo check --workspace` → PASS (15 crates)

---

## 📦 WHAT REMAINS (Phases 3-9)

| Phase | Crates | Target |
|-------|--------|--------|
| **3** | `am-ui` + `am-desktop` + `am-app` | **Desktop editor** (Slint + native) |
| **4** | `am-android` | JNI bridge + thin Kotlin shell → APK/AAB |
| **5** | `am-ios` | ObjC bridge + Swift shell → IPA |
| **6** | `am-assets`, `am-tools`, `am-fla` | Fonts, WASM tools, FLA import |
| **7** | `am-ai` | ONNX Runtime (7 pipelines, dynamic load) |
| **8** | `am-apk`, `am-ipa` | Build scripts, signing |
| **9** | Release | `6.1.1-rust` all 8 artifacts |

### Current stub crates (need implementation):
| Crate | Lines | Phase |
|-------|-------|-------|
| `am-desktop` | ~5 | 3 |
| `am-assets` | ~5 | 6 |
| `am-android` | ~5 | 4 |
| `am-ios` | ~5 | 5 |
| `am-ai` | ~5 | 7 |
| `am-tools` | ~5 | 6 |
| `am-fla` | ~5 | 6 |
| `am-apk` | ~5 | 8 |
| `am-ipa` | ~5 | 8 |

---

## 🔧 KEY REFERENCE FILES (Original Kotlin)

**Location:** `C:\Users\varenya\AbsentMotion` (390 .kt files in `shared/kotlin/app/absentmotion`)

| Area | Key Kotlin Files | Rust Target |
|------|------------------|-------------|
| **Editor UI** | `ui/editor/EditorScreen.kt`, `LayerTools.kt`, `DrawingEditor.kt` | `am-ui` Slint |
| **Timeline** | `ui/editor/AudioTimeline.kt`, `editor/TrackActions.kt` | `am-ui` + `am-engine::timeline` |
| **Preview** | `engine/PreviewView.kt`, `editor/PreviewCache.kt` | `am-engine::cache` + `am-engine::loop_runner` |
| **Export** | `export/Exporter.kt`, `export/GifWriter.kt`, `export/VideoExport.kt` | `am-engine::export` |
| **Desktop** | `pc/engine/DesktopEngine.kt`, `pc/platform/DesktopPlatform.kt` | `am-desktop` |
| **Android** | `android/src/main/kotlin/.../engine/NativeEngine.kt`, `.../platform/AndroidPlatform.kt` | `am-android` JNI |
| **iOS** | `shared/cpp/preview.cpp`, `shared/cpp/engine.cpp` | `am-ios` ObjC + Metal |
| **AI** | `ai/BestCutout.kt`, `shared/cpp/cutout.cpp` | `am-ai` ONNX |
| **Assets** | `fonts/DeskTextLayout.kt`, `fonts/DeskFontFamily.kt` | `am-assets` |

---

## 🚀 IMMEDIATE NEXT STEPS (Phase 3)

### 3.1 `am-desktop` — Native Desktop Integration
```rust
// Crates to use: rfd, global-hotkey, tray-icon, wix (Windows), appimage (Linux)
```
- `dialogs.rs` — native file dialogs (open/save/folder)
- `menus.rs` — menubar, context menus, accelerators
- `shortcuts.rs` — global hotkeys
- `tray.rs` — system tray icon + menu
- `updater.rs` — GitHub Releases auto-update (signature verify)
- `installer.rs` — MSI (Windows), AppImage/.deb/.rpm (Linux)

### 3.2 `am-assets` — Asset Pipeline
- Font loading (ttf/woff2 from `testdata/fonts` + `googlefonts?name=`)
- Effect catalog hot-reload (watch `assets/effects/*.json`)
- Asset manager (LUTs, textures, brush packs)

### 3.3 `am-ui` + `am-app` — Wire Desktop Editor
- Slint `app.slint`: layer panel, timeline, preview canvas, properties, export dialog
- `am-app` main: GUI mode, headless, MCP, `--export`, `--import-alight`

---

## 🧪 VERIFICATION GATES (EVERY PHASE)

```bash
cargo fmt --all --check          # MUST PASS
cargo check --workspace          # MUST PASS (15 crates)
cargo test --workspace           # MUST PASS (11,341+ tests)
# Clean after EVERY build:
rm -rf target/ build/ ~/.cargo/registry
# Keep >10 GB free on C:
```

---

## 📦 FINAL 8 ARTIFACTS (Version `6.1.1-rust`)

| Platform | Foss | Compat |
|----------|------|--------|
| Linux | AppImage, .deb, .rpm | +AI, HEVC, telemetry |
| Windows | MSI (signed EV) | +AI, HEVC, Play Billing |
| Android | APK (FDroid) | AAB (Play Store) + AI, billing |
| iOS | IPA (AltStore) | IPA (TestFlight/App Store) + AI |

---

## 📝 GIT WORKFLOW

```bash
# After each verified phase:
git add -A
git commit -m "phase N: description"
git push varenyasm rust-rewrite
git push absentmotion-rust rust-rewrite:main

# CI must pass on both repos
```

---

## 🛑 STOP CONDITIONS (DONE WHEN)

- [ ] All 15 crates fully implemented
- [ ] 8 release artifacts built and smoke-tested
- [ ] Zero `.kt`/`.java` files anywhere
- [ ] CI green on both repos
- [ ] Tagged `v6.1.1-rust`

---

## 📁 KEY FILES TO START WITH

```
C:\Users\varenya\AbsentMotion-Rust\
├── crates/
│   ├── am-desktop/     ← START HERE (Phase 3)
│   ├── am-assets/
│   ├── am-android/
│   ├── am-ios/
│   ├── am-ai/
│   ├── am-tools/
│   ├── am-fla/
│   ├── am-apk/
│   └── am-ipa/
├── FIX_EVERYTHING_PROMPT.md    ← Full task list
├── FULL_REWRITE_PLAN.md        ← Architecture details
└── workflow.md                 ← Session log (update it)
```

---

## ⚠️ CRITICAL NOTES

1. **Original Kotlin at `C:\Users\varenya\AbsentMotion`** — use for reference only, do not modify.
2. **Disk space** — currently 8.98 GB free. Clean `target/` after every build.
3. **No Kotlin in Rust repo** — currently 0 `.kt`/`.java` files. Keep it that way.
4. **CI must pass** — `.github/workflows/rust-build.yml` on both repos.
5. **Slint on mobile** — may need native fallback. Test on real devices early.

---

## 🎯 START NOW

```bash
cd C:\Users\varenya\AbsentMotion-Rust

# 1. Implement am-desktop (Phase 3)
# 2. Implement am-assets
# 3. Wire am-ui + am-app desktop editor
# 4. Test GUI manually + cargo test --workspace
# 5. Clean, commit, push, repeat

cargo check --workspace  # verify baseline
```

**NO EXCUSES. SHIP IT ALL.**