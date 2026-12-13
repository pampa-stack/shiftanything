"""Il limite della suite conta anche le scritture dei sottoprocessi."""

from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

TOOLS = Path(__file__).resolve().parents[1]


@unittest.skipUnless(sys.platform.startswith("linux"), "serve /proc/self/io di Linux")
class BudgetTests(unittest.TestCase):
    def test_a_passing_suite_can_exceed_the_budget_in_a_child_process(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            (root / "test_example.py").write_text(
                "import subprocess, sys, unittest\n"
                "class Example(unittest.TestCase):\n"
                "    def test_output(self):\n"
                "        subprocess.run([sys.executable, '-c', "
                "\"from pathlib import Path; Path('output').write_bytes(b'x' * 131072)\"], check=True)\n",
                encoding="utf-8",
            )
            command = (
                f"import sys; sys.path.insert(0, {str(TOOLS)!r}); "
                "from pathlib import Path; from controlla_io_test import BUDGETS, run_suite; "
                "sys.exit(run_suite(Path('.'), dict.fromkeys(BUDGETS, int(sys.argv[1]))))"
            )
            for budget, status in ((64 * 1024, 1), (512 * 1024, 0)):
                with self.subTest(budget=budget):
                    result = subprocess.run(
                        [sys.executable, "-B", "-c", command, str(budget)],
                        cwd=root, capture_output=True, text=True, check=False,
                    )
                    self.assertIn("\nOK\n", result.stderr)
                    self.assertEqual(result.returncode, status, result.stderr)
                    self.assertEqual("limite di scritture dei test Python superato" in result.stderr, bool(status))
