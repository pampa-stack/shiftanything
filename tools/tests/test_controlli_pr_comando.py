"""Offline: il comando del timer (deploy/controlli-pr.sh) con una copia dedicata finta e uno script Python finto."""

import fcntl
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import isola_git  # noqa: E402,F401  (git isolato dalla configurazione dell'utente, #144)

ROOT = Path(__file__).resolve().parents[2]
COMMAND = ROOT / "deploy" / "controlli-pr.sh"
BRANCH = "f/prova"
GIT = ["git", "-c", "user.name=prova", "-c", "user.email=prova@example.invalid"]
STUB = "#!/usr/bin/env python3\nimport sys\nprint('ARGS', *sys.argv[1:])\n"


class CommandTests(unittest.TestCase):
    def setUp(self):
        self.folder = tempfile.TemporaryDirectory()
        self.addCleanup(self.folder.cleanup)
        self.root = Path(self.folder.name)
        self.seed, self.copy, self.state = self.root / "seed", self.root / "copia", self.root / "stato"
        (self.seed / "tools").mkdir(parents=True)
        (self.seed / "deploy" / "controlli-pr").mkdir(parents=True)
        (self.seed / "tools" / "controlli_pr.py").write_text(STUB, encoding="utf-8")
        (self.seed / "deploy" / "controlli-pr" / "Dockerfile").write_text("FROM ubuntu:24.04\n", encoding="utf-8")
        self.git(self.seed, "init", "-q", "-b", BRANCH)
        self.git(self.seed, "add", "-A")
        self.git(self.seed, "commit", "-q", "-m", "ramo")
        self.git(self.root, "clone", "-q", str(self.seed), str(self.copy))

    def git(self, folder, *args):
        return subprocess.run([*GIT, "-C", str(folder), *args], check=True, capture_output=True, text=True).stdout.strip()

    def run_command(self, *args, **env):
        environment = {**os.environ, "CONTROLLI_COPIA": str(self.copy), "CONTROLLI_STATO": str(self.state), "CONTROLLI_RAMO": BRANCH, **env}
        return subprocess.run([str(COMMAND), *args], env=environment, capture_output=True, text=True, timeout=60, check=False)

    def test_runs_the_script_of_the_branch_and_passes_the_arguments(self):
        result = self.run_command("--solo", "80", "--dry-run")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("ARGS --repo pampa-stack/shiftanything", result.stdout)
        self.assertIn("--solo 80 --dry-run", result.stdout)
        self.assertIn(f"--copia {self.copy}", result.stdout)

    def test_the_copy_follows_the_branch_so_the_script_comes_from_there_and_not_from_a_pull_request(self):
        (self.seed / "tools" / "controlli_pr.py").write_text(STUB.replace("ARGS", "NUOVO"), encoding="utf-8")
        self.git(self.seed, "commit", "-q", "-am", "nuovo")
        self.assertIn("NUOVO", self.run_command().stdout)

    def test_missing_copy_exits_2(self):
        result = self.run_command(CONTROLLI_COPIA=str(self.root / "non-esiste"))
        self.assertEqual(result.returncode, 2)
        self.assertIn("gh repo clone", result.stderr)

    def test_a_second_cycle_exits_3_and_touches_nothing(self):
        self.state.mkdir()
        with open(self.state / "giro.lock", "w") as handle:
            fcntl.flock(handle, fcntl.LOCK_EX)
            result = self.run_command()
        self.assertEqual(result.returncode, 3)
        self.assertNotIn("ARGS", result.stdout)
        self.assertIn("già in corso", result.stderr)

    def test_lock_failure_is_not_reported_as_another_cycle(self):
        bin_dir = self.root / "bin"
        bin_dir.mkdir()
        python = bin_dir / "python3"
        python.write_text("#!/bin/sh\nexit 1\n", encoding="utf-8")
        python.chmod(0o755)
        result = self.run_command(PATH=f"{bin_dir}{os.pathsep}{os.environ['PATH']}")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Impossibile acquisire il blocco", result.stderr)
        self.assertNotIn("già in corso", result.stderr)

    def test_a_copy_edited_by_hand_exits_5(self):
        (self.copy / "tools" / "controlli_pr.py").write_text("# a mano\n", encoding="utf-8")
        self.assertEqual(self.run_command().returncode, 5)

    def test_files_missing_in_the_branch_exit_4(self):
        self.git(self.seed, "rm", "-q", "tools/controlli_pr.py")
        self.git(self.seed, "commit", "-q", "-m", "senza")
        result = self.run_command()
        self.assertEqual(result.returncode, 4)
        self.assertIn("tools/controlli_pr.py", result.stderr)

    def test_the_lock_is_not_inherited_by_the_script(self):
        # Il blocco è il descrittore 9: lo script lanciato non deve averlo, o un contenitore rimasto vivo lo terrebbe.
        probe = "#!/usr/bin/env python3\nimport os\ntry:\n os.fstat(9)\nexcept OSError:\n print('FD9 False')\nelse:\n print('FD9 True')\n"
        (self.seed / "tools" / "controlli_pr.py").write_text(probe, encoding="utf-8")
        self.git(self.seed, "commit", "-q", "-am", "sonda")
        self.assertIn("FD9 False", self.run_command().stdout)


if __name__ == "__main__":
    unittest.main()
