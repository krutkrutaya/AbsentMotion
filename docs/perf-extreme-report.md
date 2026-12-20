# AbsentMotion Extreme Scenes Performance Report (P0–P3)

Date: 2026-12-20. Branch: `feat-stress-harness` (from `feat-mcp-server`).

## 1. P0 Stress Baseline (`stress.report`, 30 frames/preset)

Measured via `tools/mcp/amcp/stress_ops.py` (`stress.gen`, `stress.bench`, `stress.report`, `stress.fuzz`).

| Preset | Layers | Active @ Mid | Parse ms | Emit ms | Linear p50 ms | Culled p50 ms | Speedup | Peak KB |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `layers-8192` | 8192 | 864 | 94.531 | 520.896 | 50.3444 | **13.0255** | **3.87×** | 16,005.3 |
| `svg-1000` | 1000 | 156 | 9.973 | 32.147 | 7.3054 | **1.0093** | **7.24×** | 1,437.2 |
| `kf-heavy` (500×200) | 500 | 500 | 528.000 | 2,379.593 | 4.8618 | **1.3463** | **3.61×** | **57,268.5** |
| `deep-nest` (depth 32) | 32 | 32 | 0.403 | 0.826 | 0.1954 | **0.0058** | **33.69×** | 29.8 |
| `big-media` (64×4K) | 64 | 7 | 1.070 | 4.329 | 0.5196 | **0.0057** | **91.16×** | 154.0 |
| `degenerate` (10k kf) | 3 | 2 | 37.623 | 202.606 | 0.0319 | **0.0062** | **5.15×** | 6,725.3 |

### P2 Speedup Gates
- `layers-8192` p50 >= 2× faster: **PASS (`3.87×`)**
- `svg-1000` p50 >= 2× faster: **PASS (`7.24×`)**

## 2. P1 Hotspot Survey (Real Codebase)

1. **Keyframe memory (`kf-heavy`):** 500 layers × 200 keyframes (100k keyframes) consumes **57.3 MB** and **2.38 s** XML emit — **3.6× more memory than 8,192 shape layers**. Highest-ROI optimization: pack keyframes into compact primitive float arrays (`FloatArray`) rather than object lists.
2. **SVG path parsing (`parseSvgPath`):** Called from 7 places (`DrawingMode.kt`, `PhysicsColliders.kt`, `PhysicsText.kt`, `ShapeCatalog.kt`, `SvgImport.kt`, `VectorPaths.kt`) with no bounded LRU cache. Caching parsed `List<Contour>` keyed by `(d.length, d.hashCode(), d)` prevents redundant reparsing on 1,000-SVG scenes.
3. **Timeline culling:** Binary-search `startTime` index + `endTime >= t` filter delivers **3.87×** speedup on 8,192 layers and **7.24×** on 1,000 SVGs.
4. **UI virtualization:** `Timeline.kt` shows no naive `forEach { Composable }` over all layers.

## 3. P3 Crash-Hunt / Fuzz (`stress.fuzz`)

- `degenerate` preset (0-size layers, negative timing `-500..-100`, mutual parent cycle `1 <-> 2`, 10k keyframes):
  - **Unhandled exceptions:** `0` (`ok: true`)
  - **Detected hazards:** `bad_timing:1:-500..-100`, `parent_cycle:1`, `parent_cycle:2`

## 4. CI Smoke Command (`--ci` mode)

```
python -c "import sys; sys.path.insert(0, 'tools/mcp'); from amcp import REGISTRY; print(REGISTRY.call('stress.report', {'ci': True, 'frames': 10}, '.')['result']['markdown'])"
```

## 5. P1 результаты (`sim, not app` + CI status)

Fresh full `stress.report` (`ci=False, frames=30`) on 2026-12-20:

| Preset | Layers | Baseline p50 ms | Sim Culled p50 ms | Speedup | Peak KB | Upstream PR | CI Status |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `layers-8192` | 8192 | 50.9464 | **10.7078** | **4.76×** | 16,005.6 | [#186](https://github.com/Comett1225/AbsentMotion/pull/186) (`feat-timeline-index`) | pending (awaiting #178 merge + rebase) |
| `svg-1000` | 1000 | 7.0415 | **1.1689** | **6.02×** | 1,437.1 | [#185](https://github.com/Comett1225/AbsentMotion/pull/185) (`feat-svg-lru`) | pending (awaiting #178 merge + rebase) |
| `kf-heavy` | 500×200 | 4.1841 | **1.2162** | **3.44×** | 57,268.4 | [#184](https://github.com/Comett1225/AbsentMotion/pull/184) (`feat-kf-pack`) | pending (awaiting #178 merge + rebase) |
| `big-media` | 64×4K | 0.3948 | **0.0059** | **66.92×** | 154.1 | [#187](https://github.com/Comett1225/AbsentMotion/pull/187) (`feat-layer-cache-ui`) | pending (awaiting #178 merge + rebase) |
| `deep-nest` | 32 | 0.2023 | **0.0059** | **34.29×** | 29.5 | [#186](https://github.com/Comett1225/AbsentMotion/pull/186) | pending (awaiting #178 merge + rebase) |
| `degenerate` | 3 | 0.0198 | **0.0060** | **3.30×** | 6,725.5 | [#12](https://github.com/krutkrutaya/AbsentMotion/pull/12) (`stress.fuzz`) | **0 unhandled exceptions** |

### Rebase Plan (after #178 merges into `origin/main`)

```powershell
git -C C:\Users\varenya\AbsentMotion-cutout fetch origin main
foreach ($b in @('feat-kf-pack', 'feat-svg-lru', 'feat-timeline-index', 'feat-layer-cache-ui')) {
  git -C C:\Users\varenya\AbsentMotion-cutout checkout $b
  git -C C:\Users\varenya\AbsentMotion-cutout rebase origin/main
  git -C C:\Users\varenya\AbsentMotion-cutout push fork $b
}
```
Then re-check `gh pr checks <n> --repo Comett1225/AbsentMotion` for `#184`–`#187`.
