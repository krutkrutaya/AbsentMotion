#!/usr/bin/env python3
import argparse
import os
from pathlib import Path

ROOT = Path(__file__).resolve().parent
SKIP_DIRS = {".git", "target", "build", ".idea", ".vscode", "__pycache__", "node_modules", ".cargo"}
DATA_DIRS = {"assets", "testdata"}
LANGUAGES = {
    ".rs": ("Rust", "slash"),
    ".slint": ("Slint", "slash"),
    ".py": ("Python", "hash"),
    ".toml": ("TOML", "hash"),
    ".yml": ("YAML", "hash"),
    ".yaml": ("YAML", "hash"),
    ".md": ("Markdown", "none"),
    ".xml": ("XML", "xml"),
    ".json": ("JSON", "none"),
    ".sh": ("Shell", "hash"),
}


def classify(lines, comment_style):
    total = len(lines)
    blank = 0
    comment = 0
    block_depth = 0
    for line in lines:
        stripped = line.strip()
        if not stripped:
            blank += 1
            continue
        if comment_style == "slash":
            if block_depth > 0:
                comment += 1
                block_depth += stripped.count("/*")
                block_depth -= stripped.count("*/")
                if block_depth < 0:
                    block_depth = 0
                continue
            if stripped.startswith("//"):
                comment += 1
                continue
            if "/*" in stripped:
                before = stripped.split("/*", 1)[0].strip()
                if not before:
                    comment += 1
                    block_depth += stripped.count("/*")
                    block_depth -= stripped.count("*/")
                    if block_depth < 0:
                        block_depth = 0
                    continue
                block_depth += stripped.count("/*")
                block_depth -= stripped.count("*/")
                if block_depth < 0:
                    block_depth = 0
        elif comment_style == "hash":
            if stripped.startswith("#"):
                comment += 1
                continue
        elif comment_style == "xml":
            if stripped.startswith("<!--"):
                comment += 1
                continue
    code = total - blank - comment
    return total, code, comment, blank


def scan(include_data=False):
    stats = {}
    for current, dirs, files in os.walk(ROOT):
        relative = Path(current).relative_to(ROOT)
        dirs[:] = [
            d
            for d in dirs
            if d not in SKIP_DIRS and (include_data or not (relative == Path(".") and d in DATA_DIRS))
        ]
        for name in files:
            path = Path(current) / name
            ext = path.suffix.lower()
            if ext not in LANGUAGES:
                continue
            language, style = LANGUAGES[ext]
            try:
                text = path.read_text(encoding="utf-8-sig", errors="replace")
            except OSError:
                continue
            lines = text.splitlines()
            total, code, comment, blank = classify(lines, style)
            bucket = stats.setdefault(language, [0, 0, 0, 0, 0])
            bucket[0] += 1
            bucket[1] += total
            bucket[2] += code
            bucket[3] += comment
            bucket[4] += blank
    return stats


def main():
    parser = argparse.ArgumentParser(description="Count lines of code in the project")
    parser.add_argument("--include-data", action="store_true", help="also count assets and testdata files")
    parser.add_argument("--json", action="store_true", help="print machine-readable JSON")
    args = parser.parse_args()

    stats = scan(args.include_data)
    rows = sorted(stats.items(), key=lambda item: (-item[1][2], item[0]))
    if args.json:
        import json

        print(json.dumps({name: {"files": v[0], "lines": v[1], "code": v[2], "comment": v[3], "blank": v[4]} for name, v in rows}, indent=2))
        return

    print(f"Project: {ROOT}")
    print(f"{'Language':<12} {'Files':>6} {'Lines':>8} {'Code':>8} {'Comment':>8} {'Blank':>8}")
    print("-" * 56)
    total_files = total_lines = total_code = total_comment = total_blank = 0
    for name, values in rows:
        files, lines, code, comment, blank = values
        print(f"{name:<12} {files:>6} {lines:>8} {code:>8} {comment:>8} {blank:>8}")
        total_files += files
        total_lines += lines
        total_code += code
        total_comment += comment
        total_blank += blank
    print("-" * 56)
    print(f"{'TOTAL':<12} {total_files:>6} {total_lines:>8} {total_code:>8} {total_comment:>8} {total_blank:>8}")


if __name__ == "__main__":
    main()
