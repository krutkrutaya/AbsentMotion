#!/usr/bin/env python3
"""Count real, non-empty, non-comment Rust code lines across the workspace.

Splits production code (`src`, excluding `#[cfg(test)]` modules / `tests.rs` /
`src/tests/` / `tests/`) from test code so progress reflects real source growth.
"""
import argparse
import json
import os
from pathlib import Path

ROOT = Path(__file__).resolve().parent
SKIP_DIRS = {".git", "target", "build", ".idea", ".vscode", "__pycache__", "node_modules", ".cargo"}


def is_test_path(rel_path: Path) -> bool:
    parts = [p.lower() for p in rel_path.parts]
    name = rel_path.name.lower()
    return (
        "tests" in parts
        or "benches" in parts
        or name == "tests.rs"
        or name.endswith("_test.rs")
    )


def strip_strings_and_track_comments(line: str, in_block: bool) -> tuple[str, bool]:
    """Strip string literals and comments, returning (remaining_code, in_block)."""
    out = []
    i = 0
    n = len(line)
    in_str = False
    while i < n:
        ch = line[i]
        nxt = line[i + 1] if i + 1 < n else ""
        if in_block:
            if ch == "*" and nxt == "/":
                in_block = False
                i += 2
            else:
                i += 1
            continue
        if in_str:
            if ch == "\\":
                i += 2
                continue
            if ch == '"':
                in_str = False
            i += 1
            continue
        if ch == "/" and nxt == "/":
            break
        if ch == "/" and nxt == "*":
            in_block = True
            i += 2
            continue
        if ch == '"':
            in_str = True
            out.append('"')
            i += 1
            continue
        out.append(ch)
        i += 1
    return "".join(out).strip(), in_block


def count_rust_file(path: Path, split_cfg_test: bool = True) -> tuple[int, int]:
    """Return (prod_code_lines, test_code_lines) for a single `.rs` file."""
    try:
        lines = path.read_text(encoding="utf-8-sig", errors="replace").splitlines()
    except OSError:
        return 0, 0

    rel = path.relative_to(ROOT)
    file_is_test = is_test_path(rel)
    prod = 0
    tests = 0
    in_block = False
    in_cfg_test = False
    brace_depth = 0
    cfg_test_pending = False
    cfg_test_depth = None

    for raw in lines:
        code, in_block = strip_strings_and_track_comments(raw, in_block)
        if not code:
            continue

        if split_cfg_test and not file_is_test and not in_cfg_test:
            if code.startswith("#[cfg(test)]"):
                cfg_test_pending = True
                tests += 1
                continue

        if file_is_test or in_cfg_test:
            tests += 1
        elif cfg_test_pending:
            tests += 1
            if "{" in code:
                in_cfg_test = True
                cfg_test_depth = brace_depth
                cfg_test_pending = False
            elif code.endswith(";"):
                cfg_test_pending = False
        else:
            prod += 1

        brace_depth += code.count("{") - code.count("}")
        if brace_depth < 0:
            brace_depth = 0
        if in_cfg_test and cfg_test_depth is not None and brace_depth <= cfg_test_depth:
            in_cfg_test = False
            cfg_test_depth = None

    return prod, tests


def scan_workspace() -> dict[str, dict[str, int]]:
    crates_dir = ROOT / "crates"
    per_crate: dict[str, dict[str, int]] = {}
    if not crates_dir.is_dir():
        return per_crate

    for current, dirs, files in os.walk(crates_dir):
        dirs[:] = [d for d in dirs if d not in SKIP_DIRS]
        for name in files:
            if not name.endswith(".rs"):
                continue
            path = Path(current) / name
            rel = path.relative_to(crates_dir)
            crate = rel.parts[0] if rel.parts else "root"
            prod, tests = count_rust_file(path)
            entry = per_crate.setdefault(crate, {"files": 0, "prod": 0, "tests": 0})
            entry["files"] += 1
            entry["prod"] += prod
            entry["tests"] += tests
    return per_crate


def main() -> None:
    parser = argparse.ArgumentParser(description="Count real non-empty non-comment Rust code lines")
    parser.add_argument("--json", action="store_true", help="output JSON")
    args = parser.parse_args()

    stats = scan_workspace()
    rows = sorted(stats.items(), key=lambda kv: (-kv[1]["prod"], kv[0]))
    total_files = sum(v["files"] for _, v in rows)
    total_prod = sum(v["prod"] for _, v in rows)
    total_tests = sum(v["tests"] for _, v in rows)

    if args.json:
        print(
            json.dumps(
                {
                    "total_files": total_files,
                    "total_prod_code": total_prod,
                    "total_test_code": total_tests,
                    "crates": {k: v for k, v in rows},
                },
                indent=2,
            )
        )
        return

    print(f"Rust LOC (non-empty, non-comment) — {ROOT}")
    print(f"{'Crate':<16} {'Files':>6} {'Prod':>8} {'Tests':>8} {'Total':>8}")
    print("-" * 50)
    for crate, v in rows:
        print(f"{crate:<16} {v['files']:>6} {v['prod']:>8} {v['tests']:>8} {v['prod'] + v['tests']:>8}")
    print("-" * 50)
    print(f"{'TOTAL':<16} {total_files:>6} {total_prod:>8} {total_tests:>8} {total_prod + total_tests:>8}")


if __name__ == "__main__":
    main()
