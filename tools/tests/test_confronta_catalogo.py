"""Offline: il confronto dei pesi non si ferma sulle schede senza size_max (#376)."""

import contextlib
import importlib.util
import io
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
SCRIPT = ROOT / "docs" / "verification" / "pesi-download-299" / "confronta_catalogo.py"


def load_script():
    spec = importlib.util.spec_from_file_location("confronta_catalogo", SCRIPT)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def app(version, size_min, size_max, extra=()):
    packages = [{"platform": "linux", "size_min": size_min, "size_max": size_max}, *extra]
    return {"id": "senza-massimo", "release": {"version": version, "packages": packages}}


class WeightComparisonTests(unittest.TestCase):
    def run_comparison(self, before, after):
        module = load_script()
        module.load = lambda ref: [before] if ref == "base" else [after]
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = module.main(["base", "testa"])
        return code, out.getvalue()

    def test_a_card_without_size_max_still_reaches_the_losses_list(self):
        for missing in (None, "assente"):
            with self.subTest(size_max=missing):
                old = app("1.0.0", 5_000_000, None)
                new = app("1.1.0", 6_000_000, None)
                if missing == "assente":
                    del old["release"]["packages"][0]["size_max"]
                code, text = self.run_comparison(old, new)
                self.assertEqual(code, 0, text)
                self.assertIn("1.0.0 -> 1.1.0", text)
                self.assertIn("perdite: 0", text)

    def test_the_losses_are_listed_even_when_size_max_is_null(self):
        old = app("1.0.0", 5_000_000, None, extra=[{"platform": "macos", "size_min": 7_000_000, "size_max": None}])
        code, text = self.run_comparison(old, app("1.0.0", 5_000_000, None))
        self.assertEqual(code, 1, text)
        self.assertIn("perdite: 2", text)
        self.assertIn("senza-massimo: pacchetti 2 -> 1", text)


if __name__ == "__main__":
    unittest.main()
