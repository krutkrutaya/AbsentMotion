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
    ".h": ("C Header", "slash"),
}


def classify_slash_line(line: str, block_depth: int) -> tuple[bool, bool, int]:
    """Return (has_code, has_comment, next_block_depth), ignoring tokens inside strings."""
    i = 0
    n = len(line)
    in_str = False
    has_code = False
    has_comment = block_depth > 0
    while i < n:
        ch = line[i]
        nxt = line[i + 1] if i + 1 < n else ""
        if block_depth > 0:
            has_comment = True
            if ch == "/" and nxt == "*":
                block_depth += 1
                i += 2
            elif ch == "*" and nxt == "/":
                block_depth -= 1
                i += 2
            else:
                i += 1
            continue
        if in_str:
            has_code = True
            if ch == "\\":
                i += 2
                continue
            if ch == '"':
                in_str = False
            i += 1
            continue
        if ch == "/" and nxt == "/":
            has_comment = True
            break
        if ch == "/" and nxt == "*":
            has_comment = True
            block_depth += 1
            i += 2
            continue
        if ch == '"':
            has_code = True
            in_str = True
            i += 1
            continue
        if not ch.isspace():
            has_code = True
        i += 1
    return has_code, has_comment, block_depth


def classify(lines, comment_style):
    total = len(lines)
    blank = 0
    comment = 0
    code = 0
    block_depth = 0
    in_xml_comment = False

    for line in lines:
        stripped = line.strip()
        if not stripped:
            blank += 1
            continue
        if comment_style == "slash":
            has_code, has_comment, block_depth = classify_slash_line(stripped, block_depth)
            if has_code:
                code += 1
            elif has_comment:
                comment += 1
            else:
                blank += 1
        elif comment_style == "hash":
            if stripped.startswith("#"):
                comment += 1
            else:
                code += 1
        elif comment_style == "xml":
            if in_xml_comment:
                comment += 1
                if "-->" in stripped:
                    in_xml_comment = False
            elif stripped.startswith("<!--"):
                comment += 1
                if "-->" not in stripped:
                    in_xml_comment = True
            else:
                code += 1
        else:
            code += 1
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
