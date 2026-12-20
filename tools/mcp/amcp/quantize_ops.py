import hashlib
import json
import shutil
from pathlib import Path

from .core import REGISTRY, ToolError, s_string

QUANT_DIR = ("build", "mcp", "models", "quantized")


@REGISTRY.register(
    "model.quantize",
    "model",
    "Probe AI model dtypes/sizes and simulate or report FP32->FP16 quantization savings and SHA-256.",
    properties={
        "action": s_string("Operation", enum=["probe", "plan"], default="probe"),
        "name": s_string("Optional model name filter"),
    },
    read_only=False,
    tags=["model", "quantize", "perf"],
)
def model_quantize(root, args):
    from .ai_runtime_ops import DEFAULT_REGISTRY
    models = DEFAULT_REGISTRY.get("models", [])
    target = str(args.get("name") or "").strip()
    if target:
        models = [m for m in models if m.get("name") == target]
        if not models:
            raise ToolError(f"unknown model: {target}")
    has_ncnn = shutil.which("ncnn2fp16") is not None
    rows = []
    for m in models:
        size = int(m.get("size_bytes") or 0)
        est_fp16 = size // 2 if size > 0 else 0
        rows.append({
            "name": m.get("name"),
            "framework": m.get("framework"),
            "license": m.get("license"),
            "size_bytes": size,
            "est_fp16_bytes": est_fp16,
            "savings_pct": 50.0 if size > 0 else 0.0,
            "ncnn2fp16_available": has_ncnn,
            "ssim_drop_gate_pct": 1.0,
        })
    out_dir = Path(root).joinpath(*QUANT_DIR)
    out_dir.mkdir(parents=True, exist_ok=True)
    report = out_dir / "quantize_report.json"
    payload = {"action": args.get("action") or "probe", "count": len(rows), "models": rows}
    report.write_text(json.dumps(payload, indent=2), encoding="utf-8")
    digest = hashlib.sha256(report.read_bytes()).hexdigest()
    return {**payload, "report": str(report.relative_to(Path(root))).replace("\\", "/"), "sha256": digest}
