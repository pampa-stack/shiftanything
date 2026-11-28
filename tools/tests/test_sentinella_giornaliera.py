"""Offline: the daily command with a fake `gh` on PATH."""

import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import aggiorna_release as updater

ROOT = Path(__file__).resolve().parents[2]
COMMAND = ROOT / "deploy" / "sentinella-giornaliera.sh"
FIXTURE = Path(__file__).resolve().parent / "fixtures" / "release-watch" / "meetily-v0.5.0.json"
REPO = "https://github.com/Zackriya-Solutions/meetily"
BRANCH = "f/pro-371-next-verification"
GIT = ["git", "-c", "user.name=prova", "-c", "user.email=prova@example.invalid"]
FAKE_GH = """#!/usr/bin/env bash
printf '%s\\n' "$*" >> "$FAKE_LOG"
case "$*" in
  "api user --jq .login") [ -n "${FAKE_NO_LOGIN:-}" ] && exit 1; echo bot-test ;;
  "api --hostname github.com -X GET repos/Zackriya-Solutions/meetily/releases/latest")
    [ -n "${FAKE_DOWN:-}" ] && { echo "gh: network down" >&2; exit 1; }; cat "$FAKE_RELEASE" ;;
  api\\ repos/*/issues\\?*) echo "[]" ;;
  "issue create"*) cat > "$FAKE_BODY"; echo https://github.com/o/r/issues/1 ;;
  "label create"*) ;;
  *) echo "gh: HTTP 404 (HTTP 404)" >&2; exit 1 ;;
esac
"""


class DailyCommandTests(unittest.TestCase):
    def setUp(self):
        self.folder = tempfile.TemporaryDirectory()
        self.addCleanup(self.folder.cleanup)
        self.root = Path(self.folder.name)
        (self.root / "bin").mkdir()
        gh = self.root / "bin" / "gh"
        gh.write_text(FAKE_GH, encoding="utf-8")
        gh.chmod(0o755)
        # A local "origin" with the branch the command must follow, and the dedicated copy cloned from it.
        self.seed, self.copy = self.root / "seed", self.root / "copia"
        self.seed.mkdir()
        shutil.copytree(ROOT / "tools", self.seed / "tools",
                        ignore=shutil.ignore_patterns("__pycache__", "tests", "*.pyc"))
        self.git(self.seed, "init", "-q", "-b", BRANCH)
        self.git(self.seed, "add", "-A")
        self.git(self.seed, "commit", "-q", "-m", "ramo principale")
        self.git(self.root, "clone", "-q", str(self.seed), str(self.copy))
        self.observed = updater.github_release("Zackriya-Solutions/meetily", updater.json_file(FIXTURE))[0]

    def git(self, folder, *args):
        return subprocess.run([*GIT, "-C", str(folder), *args], check=True, capture_output=True, text=True).stdout.strip()

    def run_command(self, before, **flags):
        catalog = [{"id": "meetily", "repo": REPO, "release": before},
                   {"id": "senza-release", "repo": "https://github.com/example/missing"}]
        for name, data in (("catalog.json", catalog), ("shifter.json", {"profiles": []}), ("rules.json", [])):
            (self.root / name).write_text(json.dumps(data), encoding="utf-8")
        env = {**os.environ, "PATH": f"{self.root / 'bin'}:{os.environ['PATH']}", "PYTHONDONTWRITEBYTECODE": "1",
               "FAKE_LOG": str(self.root / "gh.log"), "FAKE_RELEASE": str(FIXTURE),
               "FAKE_BODY": str(self.root / "body.md"), "SENTINELLA_COPIA": str(self.copy),
               "SENTINELLA_RAMO": BRANCH, **flags}
        result = subprocess.run(
            [str(COMMAND), "--catalog", str(self.root / "catalog.json"), "--shifter", str(self.root / "shifter.json"),
             "--approved", str(self.root / "rules.json")],
            cwd=self.root, env=env, capture_output=True, text=True, timeout=60, check=False)
        log = (self.root / "gh.log").read_text(encoding="utf-8") if (self.root / "gh.log").exists() else ""
        return result, log

    def test_nothing_changed_exits_zero_even_if_an_app_is_skipped_and_writes_nothing(self):
        result, log = self.run_command(self.observed)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("Nessun cambio", result.stdout)
        self.assertNotIn("issue create", log)
        self.assertNotIn("label create", log)

    def test_a_new_release_opens_the_issue_with_the_login_of_gh(self):
        result, log = self.run_command({**self.observed, "version": "v0.4.0", "date": "2026-10-01"})
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("issue create", log)
        self.assertIn("`meetily` · release · v0.4.0 → v0.5.0", (self.root / "body.md").read_text(encoding="utf-8"))

    def test_the_copy_is_moved_to_the_tip_of_the_main_branch_before_reading(self):
        (self.seed / "nuovo.txt").write_text("dopo", encoding="utf-8")
        self.git(self.seed, "add", "-A")
        self.git(self.seed, "commit", "-q", "-m", "avanza")
        self.git(self.copy, "checkout", "-q", "-b", "lavoro")
        result, _ = self.run_command(self.observed)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.git(self.copy, "rev-parse", "HEAD"), self.git(self.seed, "rev-parse", "HEAD"))
        self.assertFalse(list(self.copy.rglob("__pycache__")))

    def test_a_missing_copy_is_a_clear_error_and_writes_nothing(self):
        shutil.rmtree(self.copy)
        result, log = self.run_command(self.observed)
        self.assertEqual(result.returncode, 2)
        self.assertIn("Copia dedicata mancante", result.stderr)
        self.assertIn("gh repo clone", result.stderr)
        self.assertNotIn("issue create", log)

    def test_real_errors_exit_nonzero_and_write_nothing(self):
        for flags in ({"FAKE_DOWN": "1"}, {"FAKE_NO_LOGIN": "1"}):
            with self.subTest(flags=flags):
                result, log = self.run_command({**self.observed, "version": "v0.4.0"}, **flags)
                self.assertNotEqual(result.returncode, 0)
                self.assertNotIn("issue create", log)
                (self.root / "gh.log").unlink(missing_ok=True)


if __name__ == "__main__":
    unittest.main()
