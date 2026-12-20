import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import static_audit_check as sac


class StaticAuditCheckTest(unittest.TestCase):
    def test_detects_composable_locale(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            f = root / "shared" / "kotlin" / "app" / "Test.kt"
            f.parent.mkdir(parents=True)
            f.write_text("@Composable fun A() { val x = Locale.getDefault() }", encoding="utf-8")
            issues = sac.check_composable_locale(root)
            self.assertEqual(len(issues), 1)
            self.assertIn("NonObservableLocale", issues[0])

    def test_ignores_default_param_locale(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            f = root / "shared" / "kotlin" / "app" / "Ok.kt"
            f.parent.mkdir(parents=True)
            f.write_text("fun fmt(locale: Locale = Locale.getDefault()) { }", encoding="utf-8")
            self.assertEqual(sac.check_composable_locale(root), [])

    def test_detects_placeholder_mismatch(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            b = root / "shared" / "res" / "values" / "strings.xml"
            l = root / "shared" / "res" / "values-ru" / "strings.xml"
            b.parent.mkdir(parents=True)
            l.parent.mkdir(parents=True)
            b.write_text('<resources><string name="k">Hi %1$s (%2$d) 100% smaller</string></resources>', encoding="utf-8")
            l.write_text('<resources><string name="k">Hi %1$s</string></resources>', encoding="utf-8")
            issues = sac.check_xml_and_placeholders(root)
            self.assertEqual(len(issues), 1)
            self.assertIn("PlaceholderMismatch", issues[0])

    def test_detects_missing_local_cpp_include(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            c = root / "shared" / "cpp" / "a.cpp"
            c.parent.mkdir(parents=True)
            c.write_text('#include "nope.h"\n#include "include/core/SkCanvas.h"\n#include "net.h"\n', encoding="utf-8")
            issues = sac.check_cpp_includes(root)
            self.assertEqual(len(issues), 1)
            self.assertIn("nope.h", issues[0])


if __name__ == "__main__":
    unittest.main()
