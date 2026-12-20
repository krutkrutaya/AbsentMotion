import json
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PLACEHOLDER_RE = re.compile(r"%(?:\d+\$)?[sdfgxXceEo]")
INCLUDE_RE = re.compile(r'^\s*#\s*include\s*"([^"]+)"', re.M)
COMPOSABLE_FUN_RE = re.compile(r"@Composable\b[\s\w<>,.:?()=*]*\bfun\s+")
EXTERNAL_PREFIXES = ("include/", "src/", "modules/", "unicode/", "third_party/", "android/", "absent/")
EXTERNAL_HEADERS = {
    "net.h", "cpu.h", "gpu.h", "datareader.h", "allocator.h", "rife_ops.h",
    "rnnoise.h", "whisper.h", "quickjs.h", "expat.h", "jni.h", "dpdfnet.h", "lame.h",
}


def load_lint_baseline(root):
    baseline = root / "android" / "lint-baseline.xml"
    if not baseline.is_file():
        return set()
    return set(re.findall(r'file="([^"]+)"', baseline.read_text(encoding="utf-8", errors="replace")))


def check_composable_locale(root):
    issues = []
    baselined = load_lint_baseline(root)
    for base in (root / "shared" / "kotlin", root / "android" / "src" / "main" / "kotlin"):
        if not base.is_dir():
            continue
        for path in base.rglob("*.kt"):
            text = path.read_text(encoding="utf-8", errors="replace")
            if "Locale.getDefault()" not in text or "@Composable" not in text:
                continue
            rel = str(path.relative_to(root)).replace("\\", "/")
            if any(rel.endswith(b.replace("../", "").replace("\\", "/")) for b in baselined):
                continue
            for match in COMPOSABLE_FUN_RE.finditer(text):
                brace = text.find("{", match.end())
                if brace == -1:
                    continue
                depth = 1
                pos = brace + 1
                end = len(text)
                while pos < end and depth > 0:
                    ch = text[pos]
                    if ch == "{":
                        depth += 1
                    elif ch == "}":
                        depth -= 1
                    pos += 1
                body = text[brace:pos]
                for loc_match in re.finditer(r"Locale\.getDefault\(\)", body):
                    line = text[: brace + loc_match.start()].count("\n") + 1
                    issues.append(f"NonObservableLocale: {rel}:{line}")
    return issues


def check_xml_and_placeholders(root):
    issues = []
    for base in (root / "shared" / "res", root / "android" / "src" / "main" / "res"):
        if not base.is_dir():
            continue
        for path in base.rglob("*.xml"):
            try:
                ET.parse(path)
            except ET.ParseError as error:
                rel = str(path.relative_to(root)).replace("\\", "/")
                issues.append(f"XmlParseError: {rel}: {error}")
    base_xml = root / "shared" / "res" / "values" / "strings.xml"
    if base_xml.is_file():
        base_map = {}
        try:
            for el in ET.parse(base_xml).getroot().findall("string"):
                name = el.attrib.get("name")
                if name:
                    base_map[name] = sorted(PLACEHOLDER_RE.findall("".join(el.itertext())))
        except ET.ParseError:
            return issues
        for loc_xml in sorted((root / "shared" / "res").glob("values-*/strings.xml")):
            try:
                root_el = ET.parse(loc_xml).getroot()
            except ET.ParseError:
                continue
            for el in root_el.findall("string"):
                name = el.attrib.get("name")
                if name in base_map:
                    got = sorted(PLACEHOLDER_RE.findall("".join(el.itertext())))
                    if got != base_map[name]:
                        issues.append(
                            f"PlaceholderMismatch: {loc_xml.parent.name}:{name} expected={base_map[name]} got={got}"
                        )
    return issues


def check_cpp_includes(root):
    issues = []
    cpp_dir = root / "shared" / "cpp"
    if not cpp_dir.is_dir():
        return issues
    for path in cpp_dir.rglob("*"):
        if path.suffix not in (".cpp", ".c", ".h", ".hpp"):
            continue
        text = path.read_text(encoding="utf-8", errors="replace")
        for match in INCLUDE_RE.finditer(text):
            inc = match.group(1).replace("\\", "/")
            if inc.startswith(EXTERNAL_PREFIXES) or inc in EXTERNAL_HEADERS:
                continue
            local = path.parent / inc
            shared = cpp_dir / inc
            if not local.is_file() and not shared.is_file():
                rel = str(path.relative_to(root)).replace("\\", "/")
                issues.append(f"MissingCppInclude: {rel}: {inc}")
    return issues


def check_json_files(root):
    issues = []
    targets = [root / "tools" / "parity.json"]
    effects_dir = root / "shared" / "assets" / "effects"
    if effects_dir.is_dir():
        targets.extend(sorted(effects_dir.glob("*.json")))
    for path in targets:
        if not path.is_file():
            continue
        try:
            json.loads(path.read_text(encoding="utf-8"))
        except ValueError as error:
            rel = str(path.relative_to(root)).replace("\\", "/")
            issues.append(f"JsonParseError: {rel}: {error}")
    return issues


def run_all(root):
    issues = []
    issues.extend(check_composable_locale(root))
    issues.extend(check_xml_and_placeholders(root))
    issues.extend(check_cpp_includes(root))
    issues.extend(check_json_files(root))
    return issues


def main():
    issues = run_all(ROOT)
    if issues:
        for item in issues:
            print(item)
        print(f"static_audit_check: {len(issues)} issue(s)")
        return 1
    print("static_audit_check: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
