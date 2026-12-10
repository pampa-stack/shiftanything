"""Offline: gli script dei passi `verifica-mcp` (parte dei test del ponte) e `edizione`, lanciati con bash fuori da Docker.

Il Python del venv è un parametro; `cargo` è un programma finto nel PATH; la cartella di lavoro è una cartella temporanea.
"""

import concurrent.futures
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import isola_git  # noqa: E402,F401  (git isolato dalla configurazione dell'utente, #144)
import controlli_pr as checks

PASSING = "import unittest\nclass T(unittest.TestCase):\n    def test_ok(self):\n        pass\n"
SKIPPED = "import unittest\n@unittest.skip('manca mcp')\nclass T(unittest.TestCase):\n    def test_ok(self):\n        pass\n"
FAILING = "import unittest\nclass T(unittest.TestCase):\n    def test_rotto(self):\n        self.fail('rotto')\n"
EMPTY = "import unittest\n"
EXPECTED_FAILURE = "import unittest\nclass T(unittest.TestCase):\n    @unittest.expectedFailure\n    def test_rotto(self):\n        self.fail('rotto')\n"


class Workdir(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.work = self.root / "work"
        (self.work / "tools" / "tests").mkdir(parents=True)
        self.bin = self.root / "bin"
        self.bin.mkdir()

    def write(self, relative, text):
        path = self.work / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")

    def bash(self, script):
        env = {**os.environ, "PATH": f"{self.bin}:{os.environ['PATH']}"}
        return subprocess.run(["bash", "-c", "set -o pipefail; " + script], cwd=self.work, env=env, capture_output=True, text=True, timeout=60, check=False)


class CatturePasso(Workdir):
    """Il passo `catture` (#108): lo script del ramo principale sull'albero della PR, rosso senza confronto col ramo base."""

    def setUp(self):
        super().setUp()
        tools = Path(__file__).resolve().parents[1]
        self.write("tools/controllo_catture.py", (tools / "controllo_catture.py").read_text(encoding="utf-8"))
        self.write("tools/catture-eccezioni.json", '{"gruppi": []}\n')

    def run_step(self):
        return self.bash(next(step.script for step in checks.STEPS if step.key == "catture"))

    def png(self, relative, larghezza, altezza):
        import struct
        import zlib

        def chunk(tipo, corpo):
            return struct.pack(">I", len(corpo)) + tipo + corpo + struct.pack(">I", zlib.crc32(tipo + corpo) & 0xFFFFFFFF)

        riga = 1 + (larghezza + 7) // 8
        dati = (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", larghezza, altezza, 1, 0, 0, 0, 0))
                + chunk(b"IDAT", zlib.compress(b"\0" * (riga * altezza))) + chunk(b"IEND", b""))
        path = self.work / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(dati)

    def test_a_tree_with_a_cropped_image_passes(self):
        self.png("docs/verification/x/finestra.png", 1111, 650)
        result = self.run_step()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_two_simultaneous_checks_keep_their_own_error(self):
        self.write("tools/controllo_catture.py", '''import os, time
from pathlib import Path
gate = Path(os.environ["CAPTURE_GATE"])
case = os.environ["CAPTURE_CASE"]
deadline = time.monotonic() + 10
if case == "first":
    print("  first.png: [schermo] first", flush=True)
    (gate / "first").touch()
    while not (gate / "second").exists() and time.monotonic() < deadline:
        time.sleep(0.01)
else:
    while not (gate / "first").exists() and time.monotonic() < deadline:
        time.sleep(0.01)
    print("  second.png: [schermo] second", flush=True)
    (gate / "second").touch()
raise SystemExit(1)
''')
        script = next(step.script for step in checks.STEPS if step.key == "catture")

        def run(case):
            env = {**os.environ, "PATH": f"{self.bin}:{os.environ['PATH']}", "CAPTURE_GATE": str(self.root), "CAPTURE_CASE": case}
            return subprocess.run(["bash", "-c", "set -o pipefail; " + script], cwd=self.work, env=env, capture_output=True, text=True, timeout=30)

        with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
            first, second = list(pool.map(run, ["first", "second"]))
        self.assertEqual(first.returncode, 1, first.stdout + first.stderr)
        self.assertEqual(second.returncode, 1, second.stdout + second.stderr)
        self.assertIn("SENZA-CONFRONTO: catture: first.png:", first.stdout)
        self.assertIn("SENZA-CONFRONTO: catture: second.png:", second.stdout)

    def test_a_full_screen_image_is_red_and_the_description_names_it_without_a_comparison_with_the_base(self):
        self.png("docs/verification/x/intera.png", 1440, 900)
        result = self.run_step()
        self.assertEqual(result.returncode, 1)
        line = [item for item in result.stdout.splitlines() if item.startswith("SENZA-CONFRONTO: catture: ")]
        self.assertEqual(len(line), 1, result.stdout)
        self.assertIn("docs/verification/x/intera.png", line[0])
        self.assertIn("catture", checks.NO_COMPARE_STEPS)

    def test_an_error_without_an_image_line_still_says_what_broke(self):
        self.write("tools/controllo_catture.py", 'import sys\nprint("controllo delle immagini: ElencoNonValido: rotto", file=sys.stderr)\nraise SystemExit(1)\n')
        result = self.run_step()
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        line = [item for item in result.stdout.splitlines() if item.startswith("SENZA-CONFRONTO: catture: ")]
        self.assertEqual(len(line), 1, result.stdout)
        self.assertIn("rotto", line[0])
        self.assertNotIn("uscita 1", line[0])

    def test_a_missing_script_is_red_not_green(self):
        (self.work / "tools" / "controllo_catture.py").unlink()
        result = self.run_step()
        self.assertEqual(result.returncode, 1)
        self.assertIn("SENZA-CONFRONTO: catture", result.stdout)


class BridgeTestsStep(Workdir):
    def run_part(self):
        return self.bash("rc=0\n" + checks.PONTE_TESTS.format(python=sys.executable) + "exit $rc")

    def test_a_branch_without_the_bridge_tests_does_not_fail(self):
        result = self.run_part()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_passing_tests_pass(self):
        self.write("tools/tests/test_verify_mcp_ponte.py", PASSING)
        result = self.run_part()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_skipped_tests_fail_because_in_this_venv_mcp_is_there(self):
        self.write("tools/tests/test_verify_mcp_ponte.py", SKIPPED)
        result = self.run_part()
        self.assertEqual(result.returncode, 1)
        self.assertIn("SENZA-CONFRONTO: test_verify_mcp_ponte saltati", result.stdout)

    def test_a_failing_test_fails(self):
        self.write("tools/tests/test_verify_mcp_ponte.py", FAILING)
        result = self.run_part()
        self.assertEqual(result.returncode, 1)
        self.assertIn("SENZA-CONFRONTO: test_verify_mcp_ponte falliti", result.stdout)

    def test_a_test_marked_as_expected_to_fail_cannot_hide_a_broken_bridge(self):
        self.write("tools/tests/test_verify_mcp_ponte.py", EXPECTED_FAILURE)
        self.assertEqual(self.run_part().returncode, 1)

    def test_a_file_with_no_tests_fails(self):
        self.write("tools/tests/test_verify_mcp_ponte.py", EMPTY)
        self.assertEqual(self.run_part().returncode, 1)

    def test_only_the_bridge_file_runs(self):
        self.write("tools/tests/test_verify_mcp_ponte.py", PASSING)
        self.write("tools/tests/test_altro.py", FAILING)
        self.assertEqual(self.run_part().returncode, 0)

    def test_the_real_step_runs_the_bridge_tests_after_verify_mcp_in_the_venv(self):
        script = next(step.script for step in checks.STEPS if step.key == "verifica-mcp")
        self.assertLess(script.index("tools/verify_mcp.py"), script.index("test_verify_mcp_ponte.py"))
        self.assertNotIn("|| exit 1\n/tmp/venv/bin/python tools/verify_mcp.py", script)
        self.assertIn("verify_mcp.py || rc=1", script, "un verify_mcp.py rosso non salta i test del ponte: il log dice cosa è rotto")
        self.assertIn("/tmp/venv/bin/python - <<'PY'", script)
        self.assertNotIn("{python}", script)


class EditionStep(Workdir):
    def fake_cargo(self, code, output):
        self.write("../bin/cargo", f"#!/usr/bin/env bash\ncat <<'EOF'\n{output}\nEOF\nexit {code}\n")
        (self.bin / "cargo").chmod(0o755)

    def tree(self, check=0, tests=PASSING):
        self.write("tools/catalogo_remoto.py", f"import sys\nsys.exit({check})\n")
        self.write("tools/tests/test_catalogo_remoto.py", tests)
        self.write("crates/core/src/shift_catalog.rs", "")

    def run_step(self):
        script = checks.EDITION_SCRIPT.replace("/tmp/edizione-rust.log", str(self.root / "rust.log"))
        return self.bash(script)

    def test_all_three_green(self):
        self.tree()
        self.fake_cargo(0, "running 13 tests\ntest result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 224 filtered out")
        result = self.run_step()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertNotIn("SENZA-CONFRONTO", result.stdout)

    def test_each_red_check_is_named_and_none_stops_the_others(self):
        self.tree(check=1, tests=FAILING)
        self.fake_cargo(101, "test shift_catalog::tests::x ... FAILED")
        result = self.run_step()
        self.assertEqual(result.returncode, 1)
        for line in ("SENZA-CONFRONTO: catalogo_remoto.py check", "SENZA-CONFRONTO: test_catalogo_remoto.py", "SENZA-CONFRONTO: cargo test shift_catalog"):
            self.assertIn(line, result.stdout)
        self.assertIn("test shift_catalog::tests::x ... FAILED", result.stdout, "l'uscita di cargo resta nel log")

    def test_the_embedded_edition_check_alone_is_enough_to_go_red(self):
        self.tree(check=1)
        self.fake_cargo(0, "test result: ok. 13 passed; 0 failed")
        result = self.run_step()
        self.assertEqual(result.returncode, 1)
        self.assertEqual(result.stdout.count("SENZA-CONFRONTO"), 1)

    def test_a_cargo_filter_that_finds_no_test_is_red_not_green(self):
        self.tree()
        self.fake_cargo(0, "running 0 tests\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 237 filtered out")
        result = self.run_step()
        self.assertEqual(result.returncode, 1)
        self.assertIn("non ha eseguito nessun test", result.stdout)

    def test_a_filter_with_tests_in_only_one_binary_is_green(self):
        self.tree()
        self.fake_cargo(0, "test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out\ntest result: ok. 13 passed; 0 failed")
        self.assertEqual(self.run_step().returncode, 0)

    def test_files_missing_from_an_old_base_are_not_a_failure(self):
        self.fake_cargo(1, "non si deve lanciare")
        result = self.run_step()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertNotIn("non si deve lanciare", result.stdout)


if __name__ == "__main__":
    unittest.main()
