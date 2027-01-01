# AbsentMotion-Rust

Experimental Rust rewrite of the AbsentMotion frontend and backend.

- **UI**: [Slint](https://slint.rs) (`crates/am-ui`, `renderer-winit-skia`).
- **Renderer**: [Skia](https://skia.org) via `skia-safe` for 2D scene rasterisation (shapes, images, text, blur masks) and **wgpu** for the canvas shader pass (WGSL grading/blur shader, offscreen texture render + readback).
- **Backend**: Rust crates for the scene XML model, keyframe/easing evaluation, effects catalog, project/settings storage, and an MCP stdio server (`crates/am-mcp`).

## Workspace

```
crates/am-core    scene XML model, keyframes/easing, effects catalog, project store, settings
crates/am-render  Skia scene renderer + wgpu canvas/WGSL shader pass
crates/am-ui      Slint UI (app.slint)
crates/am-mcp     MCP JSON-RPC backend over stdio
crates/am-app     desktop binary: GUI, headless renderer, MCP mode
assets/effects    effect definitions (shared catalog)
testdata          sample scenes/media
```

## Build and test

```bash
cargo test --workspace      # 11,315 tests (am-core tests/tests.rs has ~9k generated checks)
cargo build -p am-app
cargo run -p am-app
```

## Run modes

```bash
# Slint + Skia + wgpu editor
cargo run -p am-app

# MCP stdio server (JSON-RPC)
cargo run -p am-app -- --mcp

# Headless render to PNG (works without a window)
cargo run -p am-app -- --headless --scene testdata/scenes/easing.xml --time 500 --width 640 --height 360 --out build/easing-500.png
# skip wgpu and use Skia only
cargo run -p am-app -- --headless --no-gpu --out build/skia.png
```

`--headless` picks the Skia renderer for rasterisation and then passes the frame through the wgpu WGSL shader canvas when an adapter is available (backend status is printed; `skia+wgpu` or `skia`).

## Current status

This is a test branch for the rewrite. Working so far:

- Scene XML parse/write round-trip, keyframe sampling (`cubicBezier`, bounce/elastic/step/cyclic/random easing, hold, reverse), colours, layer transforms/opacity, bookmarks/media metadata.
- Effects catalog loader for the 272 shared effect JSON definitions.
- Project store (XML files, atomic save) and persisted settings (`Auto` memory profile default).
- Skia rasteriser: shapes (rect, roundrect, circle/oval, triangle/quad/penta/hexa with p1..pn, poly, star, multifoil, plus, arrow, wideline, line, arc, pie, moon, callout, custom SVG `<path d=...>`, multi-contour with `exclude`, animated `<knot>` beziers), drawing layers (`pen`/`brush`/`fill`/`eraser` strokes with pressure and hardness), linear/radial/sweep gradient fills, borders (`border`/`path-stroke` with inside/outside/centered, cap/join), drop shadows, layer `blending` modes (multiply/screen/overlay/difference/lighten/...), images with `fill`/`fit`/`stretch`, video frames via ffmpeg (`fillVideo`), text layers (local font loading from `testdata/fonts`/`fonts` + `googlefonts?name=` parsing + system font fallback, wrapping by `wrapWidth`, left/center/right alignment, gradient fill, border and blurred shadow), blur effects via mask filter, scene-order layer compositing, parent chains, groups and masks.
- Audio backend: pure-Rust WAV reader/writer/converter, scene audio mixing (`mix_scene_audio`), ffmpeg decode fallback for m4a/mp3/ogg.
- Export pipeline: PNG still, animated GIF (`gif` crate), MP4 via ffmpeg stdin piping, WAV scene audio mix (`--export wav` / `export_video format=wav`).
- wgpu canvas: per-effect WGSL pipelines on offscreen ping-pong textures (separable box blur, glow/bloom, brightness/contrast/saturation/vignette grade, chromatic split, pixelate, hue rotation, invert, sepia, sharpen/unsharp, threshold, posterize, RGB split (angle), scanlines, color temperature, exposure); parameters come from active layers' `<effect>` nodes per layer (`effect_passes_for_layer`) — each affected top-level layer renders to its own transparent frame, gets its WGSL chain, and is alpha-composited in scene order; fullscreen-triangle shaders + readback.
- Slint editor: project title, layers list (hidden indicator), layer buttons (add shape, toggle visibility, duplicate, delete, move up/down), effects list (scrollable, click to apply to selected layer), preview image, timeline slider, playback timer, PNG/GIF/MP4 export.
- MCP backend (31 tools/call): `list_projects`, `get_project`, `create_project`, `add_shape`, `set_layer_hidden`, `set_layer_visible`, `set_layer`, `get_layer`, `duplicate_layer`, `delete_layer`, `add_effect`, `set_effect`, `remove_effect`, `list_effects`, `describe_effect`, `add_marker`, `list_markers`, `delete_marker`, `reorder_layer`, `set_layer_parent`, `get_keyframes`, `set_project_settings`, `set_keyframe`, `delete_keyframes`, `split_layer`, `undo`, `import_alight` (XML/ZIP), `export_alight` (Alight-compatible XML), `render_frame`, `scene_timeline_sheet` (contact-sheet grid PNG), `export_video` (PNG/GIF/MP4/WAV).

Known to be unfinished / next:

- Real-time video playback in the editor with LRU frame caching, full drawing animation, more native effect WGSL passes (directional blur, radial blur, twirl, wave warp, glitch, chroma key, levels, duotone now implemented), font asset loading (woff2/ttf from `testdata/fonts`).
- Full Alight Motion project import/export format (XML and ZIP archive both ways) and remaining MCP parity tools.
- More MCP tools matching the original server.
