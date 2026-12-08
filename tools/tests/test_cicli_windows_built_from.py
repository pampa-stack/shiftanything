"""#430: the Windows cycle tooling says where the verifier comes from and refuses a binary that is not the one built.

The guest side is PowerShell (no PowerShell here), so these tests check what the host side writes and refuses: a job is made only for a build with a
built-from record, the record is the one the jobs expect, and the cycle script refuses a log that lacks the line."""
import json
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LOTS = sorted(path for path in (ROOT / "docs/verification").glob("cicli-windows-w*-026") if (path / "strumenti/make-jobs.py").is_file())
COMMIT = "a" * 40
SHA = "b" * 64
CONFIG = {
    "id": "demo", "repo": "o/demo", "proc": "demo", "like": "demo", "names": ["Demo"], "exes": [], "build": 9, "wait": 5,
    "old": {"tag": "v1.0.0", "name": "demo-1.0.0-setup.exe", "size": 10, "sha256": "c" * 64},
    "new": {"tag": "v1.0.1", "name": "demo-1.0.1-setup.exe", "size": 11, "sha256": "d" * 64},
}


def make_jobs(lot, record):
    """Runs make-jobs.py of `lot` on a copy of the lot's tools with `record` as built-from-9.txt (None: no file)."""
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        tools = tmp / "lot/strumenti"
        tools.mkdir(parents=True)
        for name in ("make-jobs.py",):
            (tools / name).write_text((lot / "strumenti" / name).read_text())
        if record is not None:
            (tmp / "lot/built-from-9.txt").write_text(record + "\n")
        config = tmp / "config.json"
        config.write_text(json.dumps(CONFIG))
        out = tmp / "jobs"
        run = subprocess.run([sys.executable, "-I", str(tools / "make-jobs.py"), str(config), str(out)], capture_output=True, text=True)
        jobs = {path.name: path.read_text() for path in out.glob("*.ps1")} if out.is_dir() else {}
        return run, jobs


class BuiltFrom(unittest.TestCase):
    def test_a_lot_with_cycle_tooling_exists(self):
        self.assertTrue(LOTS, "no Windows lot with make-jobs.py")

    def test_a_cycle_without_a_build_record_gets_no_jobs(self):
        for lot in LOTS:
            run, jobs = make_jobs(lot, None)
            self.assertNotEqual(run.returncode, 0, lot.name)
            self.assertIn("built-from-9.txt", run.stderr + run.stdout)
            self.assertFalse(jobs, "no job may be written without the record")

    def test_a_record_that_is_not_a_commit_and_a_digest_is_refused(self):
        for lot in LOTS:
            for bad in ("commit=unknown launcher-binary-sha256=" + SHA, "commit=" + COMMIT, "commit=" + COMMIT + " launcher-binary-sha256=short", ""):
                run, jobs = make_jobs(lot, bad)
                self.assertNotEqual(run.returncode, 0, f"{lot.name}: {bad!r}")
                self.assertFalse(jobs)

    def test_every_job_that_runs_the_verifier_checks_it_against_the_record_first(self):
        record = f"commit={COMMIT} launcher-binary-sha256={SHA}"
        for lot in LOTS:
            run, jobs = make_jobs(lot, record)
            self.assertEqual(run.returncode, 0, run.stderr)
            steps = {name: text for name, text in jobs.items() if re.search(r"-[abc]\.ps1$", name)}
            self.assertEqual(len(steps), 3, steps.keys())
            for name, text in steps.items():
                self.assertIn(f"$ExpectBuilt='{record}'", text, name)
                lines = [line.strip() for line in text.splitlines()]
                self.assertIn("Built-From", lines, name)
                # the check comes before the first thing the job does with the verifier
                self.assertLess(lines.index("Built-From"), min(i for i, line in enumerate(lines) if line.startswith(("V ", "Std-Check", "Snap "))), name)

    def test_the_guest_side_refuses_a_missing_record_a_different_record_and_a_different_binary(self):
        for lot in LOTS:
            common = (lot / "strumenti/w2common.ps1").read_text() if (lot / "strumenti/w2common.ps1").is_file() else next((lot / "strumenti").glob("w*common.ps1")).read_text()
            body = common[common.index("function Built-From"):]
            for refusal in ("BUILT_FROM_MISSING", "BUILT_FROM_MISMATCH the record says", "BUILT_FROM_MISMATCH $Exe hashes to"):
                self.assertIn(refusal, body, f"{lot.name}: {refusal}")
            self.assertIn("Get-FileHash $Exe", body)

    def test_the_build_job_writes_the_record_and_the_cycle_script_refuses_a_log_without_the_line(self):
        for lot in LOTS:
            build = (lot / "strumenti/build-job.ps1").read_text()
            self.assertIn("@@COMMIT@@", build)
            self.assertIn(".built-from", build)
            self.assertIn("BUILT-FROM $line", build)
            self.assertIn("Get-FileHash", build)
            cycle = (lot / "strumenti/cycle.sh").read_text()
            self.assertIn("CYCLE_REFUSED", cycle)
            self.assertIn("BUILT-FROM commit=", cycle)
            host = (lot / "strumenti/build.sh").read_text()
            self.assertIn("git -C \"$root\" status --porcelain", host)
            self.assertIn("commit them first", host)


if __name__ == "__main__":
    unittest.main()
