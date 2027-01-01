# AI Continuation Prompt — AbsentMotion Rust Rewrite

## CONTEXT
You are continuing a **full Kotlin → Rust rewrite** of AbsentMotion (Alight Motion alternative). The goal: **zero `.kt`/`.java` lines**, builds for **Linux, Windows, Android 8+ (foss+compat), iOS 15+ (foss+compat)**, versioned `6.1.1-rust`, `6.1.1-rust-foss`, `6.1.1-rust-compat`.

**Current state:** All crate skeletons exist. `am-core`, `am-render`, `am-mcp`, `am-ui`, `am-app` have working code. New crates (`am-engine`, `am-desktop`, `am-android`, `am-ios`, `am-assets`, `am-tools`, `am-ai`, `am-fla`, `am-apk`, `am-ipa`) are scaffolded with minimal `lib.rs`. **`am-engine` is being implemented now.**

**Repos:**
- `varenyasm/AbsentMotion` → branch `rust-rewrite`
- `varenyasm/absentmotion-rust` → branch `main`

**CI:** `.github/workflows/rust-build.yml` (Linux + Windows) passes. `cargo test --workspace` → 11,317 passed.

---

## YOUR TASK
Continue implementing **`am-engine`** to completion, then move through the plan phases systematically.

---

## FILES TO READ FIRST (in order)

### Core Architecture
1. `FULL_REWRITE_PLAN.md` — **THE MASTER PLAN**. Read completely.
2. `REWRITE_PLAN.md` — Phase breakdown, crate inventory, timeline.
3. `Cargo.toml` (workspace root) — crate list, version `6.1.1-rust`, features.

### Working Crates (reference implementations)
4. `crates/am-core/src/lib.rs` — exports: `scene`, `easing`, `effects`, `store`, `alight`, `audio`, `color`, `xml`
5. `crates/am-render/src/lib.rs` — `HybridRenderer`, `SkiaRenderOptions`, `FrameBuffer`, `export`, `skia_renderer`, `wgpu_renderer`, `video`
6. `crates/am-mcp/src/lib.rs` — `McpServer`, 31 JSON-RPC tools
7. `crates/am-app/src/main.rs` — CLI entry, `--headless`, `--mcp`, GUI modes

### In-Progress: `am-engine`
8. `crates/am-engine/src/lib.rs` — module structure
9. `crates/am-engine/src/cache.rs` — `PreviewCache` (LRU, budget, hit rate) ✅ **DONE**
10. `crates/am-engine/src/frame_server.rs` — `FrameServer`, `FrameRequest/Response` ✅ **DONE**
11. `crates/am-engine/src/loop_runner.rs` — `RenderLoop` (fixed timestep, coalescing) ✅ **DONE**
12. `crates/am-engine/src/playback.rs` — `Playback`, `PlaybackState`, `LoopMode` ✅ **DONE**
13. `crates/am-engine/src/export.rs` — `ExportQueue`, `ExportJob`, PNG/GIF/MP4/WAV ✅ **DONE**
14. `crates/am-engine/src/audio.rs` — `mix_scene_audio_to_wav` ✅ **DONE**

### Dependencies to understand
15. `crates/am-core/src/scene.rs` — `Scene`, `Layer`, keyframe sampling, `layers_at()`
16. `crates/am-render/src/skia_renderer.rs` — `render_scene_skia`, `render_scene_skia_with_base`
17. `crates/am-render/src/wgpu_renderer.rs` — `WgpuCanvas`, `EffectPass` (22 passes)

---

## IMMEDIATE NEXT STEPS (am-engine completion)

### 1. Fix compilation errors in `am-engine`
```bash
cargo check -p am-engine
```
Current errors (from last run):
- `gif::SetParameter` unresolved → check `gif` crate version/API
- `lru` crate import → add `use lru::LruCache;`
- `ExportStatus` → already aliased as `ExportJobStatus`
- `scene.hash()` → use `scene.to_xml().hash()`
- Unused imports, dead code warnings

### 2. Add tests and run
```bash
cargo test -p am-engine
cargo test --workspace
```

### 3. Implement missing `am-engine` modules (per plan)
- `src/audio_mixer.rs` — real-time audio mixing for playback (feature `audio`)
- `src/asset_pipeline.rs` — font/effect hot-reload integration with `am-assets`
- `src/timeline.rs` — keyframe timeline utilities for editor
- `src/render_graph.rs` — render graph for complex multi-pass scenes

### 4. Verify integration
```bash
cargo test --workspace
cargo fmt --all --check
```

---

## WORKFLOW PROTOCOL

### Maintain `workflow.md` (in `.gitignore`)
Create/update `workflow.md` after **every significant change**:

```markdown
# Workflow Log

## 2025-01-XX HH:MM — [Session ID]
**Goal:** [what you're doing]
**Files changed:** [list]
**Tests:** [pass/fail, count]
**Blockers:** [if any]
**Next:** [what to do next]
```

### Git discipline
- Commit after each logical unit (not every file)
- Message format: `crate: brief description`
- Push to **both** remotes after verified green:
  ```bash
  git push varenyasm rust-rewrite
  git push absentmotion-rust rust-rewrite:main
  ```

### CI Check
Before pushing, verify:
```bash
cargo fmt --all --check
cargo test --workspace
cargo check --workspace
```

---

## PHASE ORDER (from FULL_REWRITE_PLAN.md)

| Phase | Crates | Target |
|-------|--------|--------|
| **0** | Infra | Workspace, CI, all crate skeletons ✅ |
| **1** | `am-core`, `am-render` | 100% parity ✅ 90% |
| **2** | `am-engine` | **CURRENT** |
| **3** | `am-ui` + `am-desktop` + `am-app` | Desktop editor |
| **4** | `am-android` | JNI bridge + thin Kotlin shell |
| **5** | `am-ios` | ObjC bridge + Swift shell |
| **6** | `am-assets`, `am-tools`, `am-fla` | Fonts, tools, FLA import |
| **7** | `am-ai` | ONNX Runtime + 7 pipelines |
| **8** | `am-apk`, `am-ipa` | Build scripts, signing |
| **9** | Release | `6.1.1-rust` all 8 artifacts |

---

## SPECIFIC IMPLEMENTATION NOTES

### `am-engine/export.rs` — GIF encoder
```rust
// Current gif crate uses Frame::from_rgba, not from_rgba_speed
// Delay is in centiseconds (1/100s)
let delay = ((100.0 / fps as f32).round() as u16).max(1);
let mut frame = gif::Frame::from_rgba(w, h, &mut pixels);
frame.delay = delay;
encoder.write_frame(&frame)?;
```

### `am-engine/cache.rs` — LRU budget
```rust
// Entry size = width * height * 4 bytes
// Budget default 64 MiB → ~32 frames at 1080p
// Evict by scene_hash on project change
```

### `am-engine/loop_runner.rs` — Fixed timestep
```rust
// Coalesce: multiple Schedule → single render per frame
// RenderNow bypasses queue for immediate response (MCP)
// Stats: EMA for frame time, queue depth, dropped frames
```

### `am-engine/playback.rs` — Loop modes
```rust
LoopMode::Loop     // wrap at loop_end → loop_start
LoopMode::PingPong // forward then backward
// Time advance respects speed multiplier
```

---

## WHAT TO DO NOW

1. **Fix `am-engine` compilation** — run `cargo check -p am-engine`, fix each error
2. **Run tests** — `cargo test -p am-engine`, then `cargo test --workspace`
3. **Add missing modules** per plan
4. **Update `workflow.md`** after each session
5. **Push to both repos** when green

---

## GITIGNORE ENTRIES (add to `.gitignore`)
```
workflow.md
target/
*.log
*.tmp
build/
```

---

## CONTACT / ESCALATION
If blocked on architecture decision (e.g., Slint on Android, Metal vs wgpu on iOS), **stop and ask**. Do not guess.

---

**START NOW:** Run `cargo check -p am-engine` and fix first error.