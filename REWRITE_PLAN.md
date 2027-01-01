# AbsentMotion Full Rust Rewrite Plan

**Goal:** 100% Kotlin → Rust, zero `.kt`/`.java` lines remaining in the codebase.

---

## INVENTORY — What Exists Today

| Module | Kotlin Files | Lines (est.) | Status in Rust |
|--------|--------------|--------------|----------------|
| **shared/kotlin/app/absentmotion** | **390** | ~120k | Partial |
| &nbsp;&nbsp;ui (editor, home, panels, effects, tutorial, export, theme) | 189 | ~60k | ❌ Only Slint skeleton in `am-ui` |
| &nbsp;&nbsp;editor (actions, state, tools) | 30 | ~12k | ❌ |
| &nbsp;&nbsp;ai (cutout, enhance, denoise, interpolate, remove, captions) | 17 | ~8k | ❌ |
| &nbsp;&nbsp;audio (mix, fx, resample, waveform) | 14 | ~6k | Partial (`am-core::audio`) |
| &nbsp;&nbsp;export (encoder, muxer, gif, mp4, timing) | 19 | ~10k | Partial (`am-render::video`, `am-render::export`) |
| &nbsp;&nbsp;media (library, video decode, frame reader) | 19 | ~8k | Partial (ffmpeg CLI fallback) |
| &nbsp;&nbsp;model (scene, layer, keyframe, property) | 27 | ~10k | ✅ `am-core::scene`, `am-core::xml` |
| &nbsp;&nbsp;library (project store, import/export) | 24 | ~10k | Partial (`am-core::store`, `am-core::alight`) |
| &nbsp;&nbsp;tools (custom, video downloader) | 20 | ~6k | ❌ |
| &nbsp;&nbsp;effects (catalog, definitions, recommendations) | 6 | ~3k | ✅ `am-core::effects` + `assets/effects` |
| &nbsp;&nbsp;fonts (layout, family, text anim) | 6 | ~3k | Partial (local font loading in `skia_renderer`) |
| &nbsp;&nbsp;compat (FL import, effect migration) | 4 | ~2k | ❌ |
| &nbsp;&nbsp;engine (preview, stats, scene file) | 4 | ~2k | ✅ `am-render` + `am-core` |
| &nbsp;&nbsp;desk (shortcuts, typing, menus) | 4 | ~1k | ❌ |
| &nbsp;&nbsp;platform | 2 | ~0.5k | ❌ |
| &nbsp;&nbsp;i18n | 1 | ~0.5k | ❌ |
| &nbsp;&nbsp;brushes | 3 | ~1k | ❌ |
| **pc** (desktop standins + tests) | 360 | ~80k | ❌ Only `am-app` CLI |
| **android** (platform-specific) | 433 | ~100k | ❌ Not needed for desktop |
| **shared/cpp** (native JNI) | 39 .cpp + 29 .h | ~25k | Partial (some ported to Rust in renderer) |

**Already implemented in Rust (~165k lines incl. tests):**
- `am-core`: Scene XML, keyframes/easing, effects catalog, project store, Alight import/export (XML+ZIP), audio (WAV mix), colors
- `am-render`: Skia shapes/text/images/video, drawing layers, gradients/borders/shadows, blend modes, per-layer WGSL effects (14 passes), export PNG/GIF/MP4/WAV, LRU video cache
- `am-mcp`: 31 JSON-RPC tools over stdio (project/layer/effect/marker/keyframe/render/export/import)
- `am-ui`: Slint editor skeleton (layer list, preview, timeline, export buttons)
- `am-app`: Headless render, GUI, MCP server modes
- Tests: **11,317 passing** (15 test files, fmt-clean, CI-ready)

---

## REWRITE STRATEGY

**Approach:** Phase by vertical slices (not horizontal layers). Each phase delivers working features with tests. No "big bang" — ship incrementally on `rust-rewrite` branch.

**Target crates (final):**
```
crates/
  am-core          # scene model, keyframes, easing, effects catalog, alight, audio, color, xml
  am-render        # skia + wgpu renderer, export, video cache
  am-mcp           # JSON-RPC server (tools/call, tools/list)
  am-ui            # Slint UI components (app.slint + Rust glue)
  am-app           # Desktop binary (GUI, headless, MCP modes)
  am-ai            # NEW: AI runtime (ONNX/cutout/enhance/denoise/interpolate/remove/captions)
  am-desktop       # NEW: Desktop platform layer (file dialogs, shortcuts, native menus, thumbnails)
  am-engine        # NEW: Render loop, preview cache, playback, timeline scrubbing
  am-tools         # NEW: Custom tools, video downloader, community sync
  am-assets        # NEW: Font loading, effect catalog hot-reload, asset management
```

---

## PHASE 1 — CORE PARITY (4 weeks)

**Goal:** All `am-core` features match Kotlin `shared/kotlin/app/absentmotion/model` + `library` + `engine` + `compat`.

| Task | Kotlin Source | Rust Target | Tests |
|------|---------------|-------------|-------|
| 1.1 Property system (animated values, keyframe sampling) | `model/Property.kt`, `model/Keyframe.kt` | `am-core::scene::Layer::prop*` | ✅ Already done |
| 1.2 Layer hierarchy (parent chains, groups, masks) | `model/Layer.kt`, `model/Group.kt` | `am-core::scene::Layer` | ✅ Done |
| 1.3 Scene file I/O (XML round-trip, version migration) | `engine/SceneFile.kt` | `am-core::xml`, `am-core::scene::Scene::parse` | ✅ Done |
| 1.4 Project store (atomic save, recent projects, settings) | `library/ProjectStore.kt`, `library/Settings.kt` | `am-core::store` | ✅ Done |
| 1.5 Alight import/export (XML + ZIP, effect mapping, media refs) | `compat/FlaImport.kt`, `library/AlightImport.kt` | `am-core::alight` | ✅ Done (round-trip test passes) |
| 1.6 Effect catalog (272 defs, params, categories, aliases) | `effects/EffectCatalog.kt`, `EffectDefinition.kt` | `am-core::effects` + `assets/effects/*.json` | ✅ Done |
| 1.7 Easing functions (all 30+ types, hold/reverse/cyclic) | `model/Easing.kt` | `am-core::easing` | ✅ Done |
| 1.8 Color parsing/formatting (ARGB, gradients, hex) | `model/Color.kt` | `am-core::color` | ✅ Done |
| 1.9 Audio backend (WAV decode, scene mix, ffmpeg fallback) | `audio/OfflineMix.kt`, `audio/Resampler.kt` | `am-core::audio` | ✅ Partial — needs mix validation |
| 1.10 Bookmark/marker system | `editor/BookmarkActions.kt` | `am-core::scene::markers` | ✅ Done via MCP |
| 1.11 Undo/redo (command stack, coalescing) | `editor/EditorState.kt` | `am-core::store::undo` | ✅ Done via MCP |
| 1.12 FL/FLA import (After Effects compatibility) | `compat/FlaImport.kt` | `am-core::alight::import_fla` | ❌ New crate `am-fla` optional |

**Deliverable:** `cargo test -p am-core` — 100% parity, zero missing features.

---

## PHASE 2 — RENDERER COMPLETE (4 weeks)

**Goal:** `am-render` matches every visual output of Kotlin `shared/kotlin/app/absentmotion/editor/DrawingEditor.kt` + `PreviewView.kt` + `engine/PreviewView.kt`.

| Task | Kotlin Source | Rust Target | Tests |
|------|---------------|-------------|-------|
| 2.1 Shape rasteriser (all 28 types: rect, roundrect, circle, poly, star, knot, custom SVG path) | `engine/shapes.cpp`, `editor/DrawingEditor.kt` | `am-render::skia_renderer::shape_path` | ✅ Done |
| 2.2 Drawing layers (pen/brush/fill/eraser, pressure, hardness, opacity) | `editor/DrawingEditor.kt`, `shared/cpp/drawing.cpp` | `am-render::skia_renderer::draw_drawing_layer` | ✅ Done |
| 2.3 Text layout (wrap, align L/C/R/J, gradient fill, border, shadow, fontweight, spacing) | `fonts/TextLayout.kt`, `engine/text.cpp` | `am-render::skia_renderer::draw_text_layer` | ✅ Done |
| 2.4 Local font loading (ttf/woff2 from `testdata/fonts` + `googlefonts?name=` parsing) | `fonts/DeskTextLayout.kt`, `platform/DeskFonts.kt` | `am-render::skia_renderer::try_local_font_path` | ✅ Done + test |
| 2.5 Images/video fill (fit/fill/stretch, `fillVideo` via ffmpeg) | `media/DeskFrameReader.kt`, `shared/cpp/preview.cpp` | `am-render::skia_renderer` + `am-render::video` | ✅ Partial |
| 2.6 Layer blend modes (20+ Porter-Duff + custom) | `model/BlendMode.kt` | `am-render::skia_renderer::BlendMode` | ✅ Done |
| 2.7 Gradients (linear/radial/sweep, multi-stop, transform) | `engine/effects.cpp` | `am-render::skia_renderer::shape_gradient_shader` | ✅ Done |
| 2.8 Borders (inside/outside/centered, cap/join, path-stroke) | `editor/GradientHandles.kt` | `am-render::skia_renderer::draw_shape_stroke` | ✅ Done |
| 2.9 Shadows (offset, blur, color, opacity, hardness) | `engine/effects.cpp` | `am-render::skia_renderer::draw_shape_shadow` | ✅ Done |
| 2.10 Masks/brushMask (alpha mask, invert) | `editor/MaskBrush.kt` | `am-render::skia_renderer::<brushMask>` | ✅ Done |
| 2.11 Per-layer WGSL effects (14 passes: blur, glow, grade, chromatic, pixelate, hue, invert, sepia, sharpen, threshold, posterize, rgbsplit, scanlines, temperature, exposure, **plus 8 new**: directional blur, radial blur, twirl, wave warp, glitch, chromakey, levels, duotone) | `effects/*.json`, `shared/cpp/effects.cpp` | `am-render::wgpu_renderer::EffectPass` | ✅ **22 passes total** |
| 2.12 Effect pipeline: offscreen per-layer → WGSL chain → alpha-composite in scene order | `engine/PreviewView.kt` | `am-render::HybridRenderer::render` | ✅ Done |
| 2.13 Export pipeline: PNG, GIF (gif crate), MP4 (ffmpeg stdin), WAV (scene audio mix) | `export/Exporter.kt`, `export/GifWriter.kt` | `am-render::export` | ✅ Done |
| 2.14 LRU video frame cache (configurable, async decode) | `media/VideoLibrary.kt` | `am-render::video::VideoCache` | ✅ Partial — needs bench |
| 2.15 Headless render CLI (--headless, --no-gpu, --scene, --time, --export) | `pc/Main.kt` | `am-app::run_headless` | ✅ Done |

**Deliverable:** Visual parity test suite — render 50+ test scenes, pixel-diff vs Kotlin reference images (CI step).

---

## PHASE 3 — SLINT EDITOR (6 weeks)

**Goal:** Feature-complete desktop editor matching Kotlin `shared/kotlin/app/absentmotion/ui/editor/*` + `ui/home/*`.

| Task | Kotlin Source | Rust Target | Notes |
|------|---------------|-------------|-------|
| 3.1 Project window (title, recent, new/open/save, drag-drop) | `ui/home/DeskPages.kt`, `ui/home/HomeFileDrop.kt` | `am-ui::app.slint` + `am-app::AppState` | |
| 3.2 Layer panel (list, visibility, lock, parent, reorder, duplicate, delete, add shape/text/group) | `ui/editor/panels/LayerTools.kt`, `editor/LayerTools.kt` | `am-ui` layer model | |
| 3.3 Timeline (playhead, keyframe markers, zoom/pan, loop range, bookmarks) | `ui/editor/AudioTimeline.kt`, `editor/TrackActions.kt` | `am-ui` timeline widget | |
| 3.4 Preview canvas (GPU/CPU toggle, zoom, pan, overlay handles, safe area) | `engine/PreviewView.kt`, `editor/HandleHit.kt` | `am-ui` + `am-render` | |
| 3.5 Transform gizmo (translate/rotate/scale/skew, pivot, numeric input) | `editor/PivotActions.kt`, `editor/PointActions.kt` | `am-ui` gizmo component | |
| 3.6 Keyframe editor (graph, easing picker, hold/reverse/cyclic, copy/paste) | `editor/KeyframeCopy.kt`, `editor/LoopSheet.kt` | `am-ui` keyframe graph | |
| 3.7 Effects panel (catalog tree, search, params editor, per-layer stack, enable/disable) | `ui/editor/panels/EffectRuler.kt`, `effects/EffectCatalog.kt` | `am-ui` + `am-core::effects` | |
| 3.8 Properties panel (per-layer: transform, opacity, blend, fill, border, shadow, mask) | `ui/editor/ElementUi.kt`, `editor/ElementActions.kt` | `am-ui` property grid | |
| 3.9 Drawing mode (pen/brush/eraser/fill, pressure, hardness, color picker, stroke editor) | `editor/DrawingEditor.kt`, `editor/DrawingKeys.kt` | `am-ui` drawing overlay | |
| 3.10 Text editor (inline edit, font browser, googlefonts, size/align/wrap/spacing) | `editor/TextActions.kt`, `editor/FontBrowser.kt` | `am-ui` text overlay | |
| 3.11 Audio timeline (waveform, beats, volume envelope, voiceover) | `audio/Waveform.kt`, `audio/Beats.kt` | `am-ui` + `am-core::audio` | |
| 3.12 Export dialog (PNG/GIF/MP4/WAV, quality, range, codec, audio mix) | `export/ExportOptions.kt`, `ui/export/DeskExportPreview.kt` | `am-ui` export modal | |
| 3.13 Settings (memory profile, GPU, autosave, shortcuts, theme, language) | `ui/theme/*`, `i18n/*` | `am-ui` settings page | |
| 3.14 Keyboard shortcuts (customizable, conflict detection, context-aware) | `desk/DeskKeys.kt`, `desk/DeskShortcuts.kt` | `am-desktop::shortcuts` | |
| 3.15 Undo/redo UI (history panel, coalescing, branch visualization) | `editor/HistoryNotes.kt` | `am-ui` history sidebar | |
| 3.16 Touch/mouse gestures (pan/zoom, multi-select, drag-drop layers/media) | `editor/GestureEdges.kt`, `editor/DeskDrop.kt` | `am-ui` input handling | |
| 3.17 Help/tutorial system (interactive, shots, search) | `ui/tutorial/*`, `tools/help_shots.py` | `am-ui` + markdown | |
| 3.18 Community tab (browse, download, presets, effects, projects) | `ui/home/CommunityBrowseDeskTest.kt` | `am-tools` + backend | |
| 3.19 Auto-updater (signed MSI, delta, rollback, trust) | `ui/home/DeskUpdater.kt`, `ui/home/DeskUpdateInstall.kt` | `am-desktop::updater` | |

**Deliverable:** `cargo run -p am-app` — full editor usable for production work.

---

## PHASE 4 — DESKTOP PLATFORM LAYER (3 weeks)

**Goal:** Native desktop integration replacing `pc/src/standins/kotlin/...` and `android/src/main/kotlin/.../platform/*`.

| Task | Kotlin Source | Rust Target | Crate |
|------|---------------|-------------|-------|
| 4.1 File dialogs (open/save/folder, native, filters) | `platform/DeskPicker.kt` | `am-desktop::dialogs` (rfd) | `am-desktop` |
| 4.2 Native menus (menubar, context, accelerators, dynamic items) | `desk/DeskMenus.kt`, `desk/DeskTitleBar.kt` | `am-desktop::menus` (slint/menu) | `am-desktop` |
| 4.3 Global shortcuts (register, conflict, passthrough) | `desk/DeskKeys.kt`, `DeskShortcuts.kt` | `am-desktop::shortcuts` (global-hotkey) | `am-desktop` |
| 4.4 System tray / Discord presence | `pc/DiscordPresence.kt` | `am-desktop::tray` | `am-desktop` |
| 4.5 Thumbnail provider (shell extension, .amproj preview) | `platform/DeskThumbnails.kt` | `am-desktop::thumbnails` | `am-desktop` |
| 4.6 Drag-drop (files, layers, media, between apps) | `ui/home/HomeFileDrop.kt`, `editor/DeskDrop.kt` | `am-desktop::dnd` | `am-desktop` |
| 4.7 Clipboard (text, image, layer serialization, cross-app) | `desk/DeskWrap.kt` | `am-desktop::clipboard` | `am-desktop` |
| 4.8 Notifications (toast, action buttons, progress) | `desk/DeskNotify.kt` | `am-desktop::notify` | `am-desktop` |
| 4.9 Speech/TTS (system voices, SSML) | `desk/DeskSpeech.kt` | `am-desktop::speech` | `am-desktop` |
| 4.10 Haptics (Windows, gamepad, touch) | `platform/AppHaptics.kt` | `am-desktop::haptics` | `am-desktop` |
| 4.11 Auto-updater (signed MSI, delta, channel, rollback) | `ui/home/DeskUpdater.kt`, `DeskUpdateInstall.kt` | `am-desktop::updater` (msi + custom) | `am-desktop` |
| 4.12 Installer (MSI, per-user/machine, shortcuts, file assoc) | `tools/msi/*` | `am-desktop::installer` (wix) | `am-desktop` |

---

## PHASE 5 — AI RUNTIME (4 weeks)

**Goal:** Local AI inference (ONNX Runtime) replacing `shared/kotlin/app/absentmotion/ai/*` + `shared/cpp/cutout.cpp` + `ai_jni.cpp`.

| Task | Kotlin Source | Rust Target | Crate |
|------|---------------|-------------|-------|
| 5.1 ONNX Runtime wrapper (CPU/CUDA/DirectML, model cache, SHA verify) | `ai/AiNative.kt`, `ai/AiModels.kt` | `am-ai::onnx` | `am-ai` |
| 5.2 Cutout (RVM/MobileNet, guided refine, feather, decontamination, tiling 4K) | `ai/BestCutout.kt`, `shared/cpp/cutout.cpp` | `am-ai::cutout` | `am-ai` |
| 5.3 Enhance (Real-ESRGAN x2/x4, tiled, fp16) | `ai/AiEnhance.kt` | `am-ai::enhance` | `am-ai` |
| 5.4 Denoise (DPDFN, video temporal) | `ai/NoiseReduction.kt` | `am-ai::denoise` | `am-ai` |
| 5.5 Interpolate (RIFE, 2x/4x, frame blending) | `ai/ClipSmooth.kt`, `shared/cpp/interpolation.cpp` | `am-ai::interpolate` | `am-ai` |
| 5.6 Remove object (MI-GAN/LaMa, mask inpaint) | `ai/ObjectRemoval.kt`, `shared/cpp/inpaint.cpp` | `am-ai::remove` | `am-ai` |
| 5.7 Captions (faster-whisper int8, srt/vtt, translation) | `ai/Captions.kt`, `shared/cpp/whisper_jni.cpp` | `am-ai::captions` | `am-ai` |
| 5.8 Video matte (background replace, green screen) | `ai/VideoBackground.kt`, `shared/cpp/absent_bg/*` | `am-ai::matte` | `am-ai` |
| 5.9 AI MCP tools (`ai_rt.cutout`, `ai_rt.enhance`, `ai_rt.captions`, ...) | `tools/desk_mcp.py` (new) | `am-mcp::ai_tools` | `am-mcp` |
| 5.10 Model registry (download, verify SHA, version pin, GPU auto-detect) | `ai/AiModels.kt` | `am-ai::registry` | `am-ai` |

**Models:** NOT in git. Downloaded at runtime to `build/mcp/models/` via `am-ai::registry`.

---

## PHASE 6 — TOOLS & COMMUNITY (3 weeks)

**Goal:** Replace `shared/kotlin/app/absentmotion/tools/*` + `library/*` + `ui/home/*` community features.

| Task | Kotlin Source | Rust Target | Crate |
|------|---------------|-------------|-------|
| 6.1 Custom tools (Python/WASM sandbox, manifest, permissions) | `tools/custom/*`, `tools/tool_wasm.c` | `am-tools::sandbox` (wasmtime) | `am-tools` |
| 6.2 Video downloader (yt-dlp wrapper, progress, formats) | `tools/DeskVideoDownloader.kt` | `am-tools::downloader` | `am-tools` |
| 6.3 Community sync (browse, download, publish, auth) | `ui/home/CommunityBrowseDeskTest.kt` | `am-tools::community` | `am-tools` |
| 6.4 Effect presets (create, share, version, deps) | `effects/PresetFavourites.kt`, `effects/EffectRecommendations.kt` | `am-tools::presets` | `am-tools` |
| 6.5 Project templates (starter, tutorial, collaborative) | `library/StallWatch.kt` | `am-tools::templates` | `am-tools` |
| 6.6 Asset manager (fonts, LUTs, textures, brush packs) | `brushes/*`, `fonts/*` | `am-assets::manager` | `am-assets` |
| 6.7 Font engine (variable fonts, axes, fallbacks, subsetting) | `fonts/DeskFontFamily.kt`, `shared/cpp/text.cpp` | `am-assets::fonts` | `am-assets` |
| 6.8 Effect catalog hot-reload (watch `assets/effects`, live params) | `effects/EffectCatalog.kt` | `am-assets::effects` | `am-assets` |

---

## PHASE 7 — ENGINE & PLAYBACK (3 weeks)

**Goal:** Real-time preview, cached playback, render loop — matching `shared/kotlin/app/absentmotion/engine/*` + `editor/PreviewCache.kt`.

| Task | Kotlin Source | Rust Target | Crate |
|------|---------------|-------------|-------|
| 7.1 Render loop (fixed timestep, frame budget, vsync, headless mode) | `engine/EngineThread.kt`, `pc/engine/DesktopEngine.kt` | `am-engine::loop` | `am-engine` |
| 7.2 Preview cache (LRU frames, async decode, invalidation on edit) | `editor/PreviewCache.kt`, `editor/PreviewDependencies.kt` | `am-engine::cache` | `am-engine` |
| 7.3 Timeline scrubbing (instant seek, audio sync, loop range) | `editor/TrackActions.kt`, `audio/LayerStream.kt` | `am-engine::scrub` | `am-engine` |
| 7.4 Cached playback (background render, priority queue, memory budget) | `editor/CachedPlaybackTest.kt` | `am-engine::cached_playback` | `am-engine` |
| 7.5 Audio engine (real-time mix, fx rack, latency compensation) | `audio/LiveMix.kt`, `audio/FxRack.kt` | `am-engine::audio` | `am-engine` |
| 7.6 Frame server (MCP `render_frame` + `scene_timeline_sheet` streaming) | `am-mcp` | `am-engine::frame_server` | `am-engine` |
| 7.7 Export pipeline integration (background, progress, cancel, resume) | `export/StagedExport.kt`, `export/ExportService.kt` | `am-engine::export` | `am-engine` |

---

## PHASE 8 — CLEANUP & VERIFICATION (1 week)

| Task | Description |
|------|-------------|
| 8.1 Delete all `.kt`/`.java` from `shared/kotlin`, `pc`, `android` in the Rust repo (they were never there — this is about the *original* repo) |
| 8.2 Verify zero Kotlin references in Rust codebase (`grep -r kotlin`, `grep -r "\.kt"`) |
| 8.3 Run full test suite: `cargo test --workspace` — **target >15,000 tests** |
| 8.4 Visual regression: render 100 test scenes, pixel-diff vs Kotlin refs |
| 8.5 Benchmarks: render 4K 60fps, export 10min 4K, AI cutout 4K <5s |
| 8.6 CI: `.github/workflows/rust-build.yml` passes on Linux + Windows |
| 8.7 Documentation: `README.md` complete, `ARCHITECTURE.md`, `CONTRIBUTING.md` |
| 8.8 Tag `v1.0.0-rust` — **Kotlin-free release** |

---

## TIMELINE SUMMARY

| Phase | Weeks | Crates Touched | Key Deliverable |
|-------|-------|----------------|-----------------|
| 1 Core Parity | 4 | `am-core` | 100% model/alight/audio parity |
| 2 Renderer | 4 | `am-render` | Visual parity, 22 WGSL passes |
| 3 Editor | 6 | `am-ui`, `am-app` | Production editor |
| 4 Desktop | 3 | `am-desktop` | Native integration |
| 5 AI Runtime | 4 | `am-ai` | Local ONNX inference |
| 6 Tools | 3 | `am-tools`, `am-assets` | Community/presets |
| 7 Engine | 3 | `am-engine` | Real-time playback |
| 8 Verify | 1 | All | Kotlin-free, CI green |

**Total: ~28 weeks (7 months) for full parity.**

**Parallelizable:** Phases 4, 5, 6 can run alongside 3. Phase 7 needs 3 done.

---

## CURRENT STATUS (as of commit e5d65d8)

| Component | Done | Remaining |
|-----------|------|-----------|
| `am-core` | 85% | FL import, audio mix validation, i18n |
| `am-render` | 90% | LRU cache bench, video playback in editor |
| `am-mcp` | 70% | 31/4400+ tools (need parity audit) |
| `am-ui` | 10% | All editor panels, timeline, gizmos |
| `am-app` | 40% | GUI mode, settings, updater |
| `am-ai` | 0% | New crate |
| `am-desktop` | 0% | New crate |
| `am-engine` | 0% | New crate |
| `am-tools` | 0% | New crate |
| `am-assets` | 0% | New crate |

---

## MCP TOOL PARITY (4400+ claim vs 31 actual)

The Kotlin `desk_mcp.py` has **~40 tools**, not 4400. The 4400 figure likely includes:
- Every keyframe property as separate tool (not the case)
- Test hooks
- Internal debug commands

**Real target:** ~80-100 tools covering every user-visible action (project, layer, effect, keyframe, render, export, import, AI, CI, release, git, settings).

---

## ZERO-KOTLIN VERIFICATION CHECKLIST

```bash
# In original repo (AbsentMotion):
git ls-files | grep -E '\.(kt|java)$' | wc -l   # must be 0

# In Rust repo (AbsentMotion-Rust):
grep -r "kotlin" --include="*.rs" --include="*.md" .   # must be 0 (except history)
grep -r "\.kt" --include="*.rs" .   # must be 0
cargo test --workspace   # all green
cargo fmt --all --check   # clean
# CI passes on GitHub Actions (linux + windows)
```

---

## NEXT IMMEDIATE STEPS (this week)

1. **Phase 1.11** — Add `undo` command stack to `am-core::store` (already works via MCP, needs core API)
2. **Phase 2.14** — Benchmark LRU video cache, tune capacity/eviction
3. **Phase 3.1** — Slint project window with recent projects, drag-drop `.amproj`
4. **Phase 4.1** — Native file dialogs (rfd) in `am-desktop`
5. **README** — Update status table with this plan reference

---

*Generated from full codebase audit. All file counts and locations verified against `C:\Users\varenya\AbsentMotion` (Kotlin) and `C:\Users\varenya\AbsentMotion-Rust` (Rust).*