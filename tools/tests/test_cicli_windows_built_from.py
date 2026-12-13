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
            self.assertIn("controlla-ciclo.py", cycle)
            host = (lot / "strumenti/build.sh").read_text()
            self.assertIn("git -C \"$root\" status --porcelain", host)
            self.assertIn("commit them first", host)


class BuildScript(unittest.TestCase):
    """build.sh run against a temporary git repository and a fake relay folder (SHIFT_RELAY); a thread plays the guest."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name) / "repo"
        self.relay = Path(self.tmp.name) / "relay"
        for sub in ("files", "jobs", "out"):
            (self.relay / sub).mkdir(parents=True)
        self.lot = self.root / "docs/verification/cicli-windows-w9-026"
        (self.lot / "strumenti").mkdir(parents=True)
        for name in ("build.sh", "build-job.ps1"):
            (self.lot / "strumenti" / name).write_text((LOTS[0] / "strumenti" / name).read_text())
        (self.lot / "strumenti/cycle.sh").write_text("# job prefix w9-\n")
        (self.root / "crates").mkdir()
        (self.root / "crates/lib.rs").write_text("fn main() {}\n")
        self.git("init", "-q", "--template=")
        self.git("add", "-A")
        self.git("-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-q", "-m", "c")
        self.commit = self.git("rev-parse", "HEAD").strip()

    def tearDown(self):
        self.tmp.cleanup()

    def git(self, *args):
        return subprocess.run(["git", "-C", str(self.root), *args], capture_output=True, text=True, check=True).stdout

    def build(self, number, guest=None, wait="400"):
        env = {"PATH": "/usr/bin:/bin", "SHIFT_RELAY": str(self.relay), "SHIFT_POLL": "0.05", "SHIFT_BUILD_WAIT": wait, "HOME": self.tmp.name}
        proc = subprocess.Popen(["bash", str(self.lot / "strumenti/build.sh"), number], env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        if guest:
            guest(number)
        out, err = proc.communicate(timeout=60)
        return proc.returncode, out, err

    def guest_reports(self, line):
        def play(number):
            import time
            job = self.relay / "jobs" / f"w9-000-build{number}.ps1"
            for _ in range(200):
                if job.exists():
                    break
                time.sleep(0.05)
            self.jobs_text = job.read_text() if job.exists() else ""
            (self.relay / "out" / f"w9-000-build{number}").write_text(line.replace("@@", self.commit) + "\n")
        return play

    def test_a_number_that_is_not_only_digits_is_refused_before_anything_is_written(self):
        for bad in ("", "1;calc", "../x", "7 8", "1234567", "-1", "$(id)", "1\n2"):
            code, _, err = self.build(bad)
            self.assertNotEqual(code, 0, repr(bad))
            self.assertIn("digits", err, repr(bad))
        self.assertEqual([p.name for p in self.relay.rglob("*") if p.is_file()], [])

    def test_a_tree_with_changes_in_the_code_is_refused(self):
        (self.root / "crates/lib.rs").write_text("fn main() { changed(); }\n")
        code, _, err = self.build("1")
        self.assertNotEqual(code, 0)
        self.assertIn("commit them first", err)

    def test_the_job_carries_the_commit_and_the_number_and_the_record_is_written(self):
        sha = "e" * 64
        code, out, err = self.build("12", self.guest_reports(f"BUILT-FROM commit=@@ launcher-binary-sha256={sha}"))
        self.assertEqual(code, 0, err)
        self.assertEqual((self.lot / "built-from-12.txt").read_text().strip(), f"commit={self.commit} launcher-binary-sha256={sha}")
        self.assertIn(f"$Commit='{self.commit}'", self.jobs_text)
        self.assertIn("$N='12'", self.jobs_text)
        self.assertTrue((self.relay / "files/w9-src12.tgz").is_file())

    def test_a_build_that_reports_another_commit_or_no_line_is_no_record(self):
        for report in ("BUILT-FROM commit=" + "f" * 40 + " launcher-binary-sha256=" + "e" * 64, "BUILD_FAILED cargo exited with 101", "BUILT-FROM commit=@@ launcher-binary-sha256=short"):
            code, _, err = self.build("3", self.guest_reports(report), wait="2")
            self.assertNotEqual(code, 0, report)
            self.assertFalse((self.lot / "built-from-3.txt").exists(), report)
            for leftover in list((self.relay / "out").iterdir()) + list((self.relay / "files").iterdir()) + list((self.relay / "jobs").iterdir()):
                leftover.unlink()

    def test_a_number_that_was_used_is_refused_and_an_old_output_is_never_taken_for_the_new_build(self):
        sha = "e" * 64
        self.assertEqual(self.build("4", self.guest_reports(f"BUILT-FROM commit=@@ launcher-binary-sha256={sha}"))[0], 0)
        # same number again: refused, with the old record and the old output left as they are
        before = (self.lot / "built-from-4.txt").read_text()
        code, _, err = self.build("4", wait="1")
        self.assertNotEqual(code, 0)
        self.assertIn("used before", err)
        self.assertEqual((self.lot / "built-from-4.txt").read_text(), before)
        # an output left in the relay by an earlier build of the same number, with the record gone
        (self.lot / "built-from-4.txt").unlink()
        code, _, err = self.build("4", wait="1")
        self.assertNotEqual(code, 0)
        self.assertIn("used before", err)
        self.assertFalse((self.lot / "built-from-4.txt").exists())


class ForceClose(unittest.TestCase):
    """An app that updates itself when it quits is stopped at once (config `force_close`), the others are closed the ordinary way first."""

    def test_the_job_carries_the_choice_and_the_close_honours_it(self):
        record = f"commit={COMMIT} launcher-binary-sha256={SHA}"
        for lot in LOTS:
            for forced in (False, True):
                config = dict(CONFIG, **({"force_close": True} if forced else {}))
                with tempfile.TemporaryDirectory() as tmp:
                    tmp = Path(tmp)
                    (tmp / "lot/strumenti").mkdir(parents=True)
                    (tmp / "lot/strumenti/make-jobs.py").write_text((lot / "strumenti/make-jobs.py").read_text())
                    (tmp / "lot/built-from-9.txt").write_text(record + "\n")
                    (tmp / "config.json").write_text(json.dumps(config))
                    run = subprocess.run([sys.executable, "-I", str(tmp / "lot/strumenti/make-jobs.py"), str(tmp / "config.json"), str(tmp / "jobs")], capture_output=True, text=True)
                    self.assertEqual(run.returncode, 0, run.stderr)
                    job = (tmp / "jobs/demo-a.ps1").read_text()
                self.assertIn("$ForceClose=$" + ("true" if forced else "false") + ";", job, lot.name)
            common = next((lot / "strumenti").glob("w*common.ps1")).read_text()
            close = common[common.index("function Close-App"):]
            self.assertIn("if (-not $ForceClose) { $p | Where-Object { $_.MainWindowHandle -ne 0 }", close)
            self.assertIn("-not $ForceClose -and @(Get-Process", close)


class CycleCheck(unittest.TestCase):
    """controlla-ciclo.py, which cycle.sh runs on every step and on the finished log, on logs as the relay brings them (CR LF line ends)."""

    LINE = "commit=" + "a" * 40 + " launcher-binary-sha256=" + "b" * 64
    OTHER = "commit=" + "c" * 40 + " launcher-binary-sha256=" + "d" * 64

    def log(self, lot, text, expect=None, eol="\r\n"):
        return self._log(lot, text.replace("\n", eol), (expect or self.LINE) + "\n")

    def _log(self, lot, text, record):
        with tempfile.TemporaryDirectory() as tmp:
            Path(tmp, "cycle.log").write_text(text, newline="")
            Path(tmp, "built-from.txt").write_text(record)
            run = subprocess.run([sys.executable, "-I", str(lot / "strumenti/controlla-ciclo.py"), "log", f"{tmp}/cycle.log", "--expect", f"{tmp}/built-from.txt"], capture_output=True, text=True)
        return run.returncode, run.stderr

    def step(self, lot, text):
        with tempfile.TemporaryDirectory() as tmp:
            Path(tmp, "out").write_text(text, newline="")
            run = subprocess.run([sys.executable, "-I", str(lot / "strumenti/controlla-ciclo.py"), "step", f"{tmp}/out"], capture_output=True, text=True)
        return run.returncode, run.stderr

    def good(self, line=None, extra=""):
        line = line or self.LINE
        step = lambda name: f"##### step {name} 2026-12-08T10:00:00Z\nBUILT-FROM {line}\nPASS something\n{extra}"
        return "##### step r 2026-12-08T10:00:00Z\n" + step("a") + step("b") + step("c") + "CYCLE_DONE x\n"

    def test_a_good_log_passes_with_either_line_ending(self):
        for lot in LOTS:
            for eol in ("\n", "\r\n"):
                code, err = self.log(lot, self.good(), eol=eol)
                self.assertEqual((code, err), (0, ""), f"{lot.name} {eol!r}")

    def test_a_failure_far_down_a_step_refuses_the_cycle_and_the_step(self):
        for lot in LOTS:
            filler = "a line of output\n" * 500
            for failure in ("ERROR: STEP_FAILED update v1.1 EXIT=1\n", "Error: something\nSTEP_FAILED launch EXIT=1 PASS_LINE=False\n", "ERROR: boom\n"):
                code, err = self.step(lot, f"BUILT-FROM {self.LINE}\n" + filler + failure)
                self.assertEqual(code, 1, f"{lot.name}: {failure!r}")
                code, err = self.log(lot, self.good(extra=filler + failure))
                self.assertEqual(code, 1, f"{lot.name}: {failure!r}")
                self.assertIn("failed", err)
            self.assertEqual(self.step(lot, f"BUILT-FROM {self.LINE}\n" + filler)[0], 0)

    def test_two_lines_in_a_step_none_or_different_ones_refuse_the_cycle(self):
        for lot in LOTS:
            twice = self.good(extra=f"BUILT-FROM {self.LINE}\n")
            self.assertEqual(self.log(lot, twice)[0], 1, "two lines in the same step")
            none = self.good().replace(f"BUILT-FROM {self.LINE}\n", "", 1)
            self.assertEqual(self.log(lot, none)[0], 1, "a step without the line")
            parts = self.good().split("##### step c")
            different = parts[0] + "##### step c" + parts[1].replace(self.LINE, self.OTHER)
            code, err = self.log(lot, different)
            self.assertEqual(code, 1, "different lines")
            self.assertIn("not identical", err)
            code, err = self.log(lot, self.good(self.OTHER))
            self.assertEqual(code, 1, "all alike but not the recorded line")
            self.assertIn("not the one recorded", err)
            self.assertEqual(self.log(lot, self.good().replace("##### step c", "##### step x"))[0], 1, "a step is missing")
            malformed = self.good(extra="BUILT-FROM commit=unknown\n")
            self.assertEqual(self.log(lot, malformed)[0], 1, "a malformed line next to a good one")

    def test_the_cycle_script_uses_the_checker_on_each_step_and_on_the_log(self):
        for lot in LOTS:
            cycle = (lot / "strumenti/cycle.sh").read_text()
            self.assertIn('controlla-ciclo.py" step', cycle)
            self.assertIn('controlla-ciclo.py" log', cycle)
            self.assertIn("--expect", cycle)
            self.assertNotIn("head -3", cycle, "the failure check reads the whole step, not its first lines")
            self.assertTrue((lot / "strumenti/controlla-ciclo.py").is_file())


class BuildJob(unittest.TestCase):
    """The guest side of the build and of the check read the same file, and a build that failed leaves no verifier to record."""

    def setUp(self):
        self.lot = LOTS[0]
        self.job = (self.lot / "strumenti/build-job.ps1").read_text()
        self.common = (self.lot / "strumenti/w2common.ps1").read_text()

    def test_the_build_writes_the_file_the_check_reads(self):
        written = re.search(r'Set-Content -Path "([^"]+)" -Value \$line', self.job).group(1)
        read = re.search(r'\$record = "([^"]+)"', self.common).group(1)
        n = "9"
        written_name = written.split("\\")[-1].replace("$N", n)
        read_name = read.replace("$Exe", f"verify{n}.exe")
        self.assertEqual(written_name, read_name)
        # and the verifier the jobs name is the one the build copies
        self.assertIn('"$w\\verify$N.exe"', self.job)
        self.assertIn("verify{cfg['build']}.exe", (self.lot / "strumenti/make-jobs.py").read_text())

    def test_the_old_binary_and_record_go_before_cargo_and_a_failed_cargo_stops_before_anything_is_recorded(self):
        at = {key: self.job.index(key) for key in ("foreach ($old in", "cargo.exe build", "$cargoExit = $LASTEXITCODE", "throw \"BUILD_FAILED cargo exited", "Copy-Item", "Set-Content -Path", "BUILT-FROM $line")}
        self.assertLess(at["foreach ($old in"], at["cargo.exe build"])
        self.assertLess(at["cargo.exe build"], at["$cargoExit = $LASTEXITCODE"])
        self.assertLess(at["$cargoExit = $LASTEXITCODE"], at["throw \"BUILD_FAILED cargo exited"])
        for later in ("Copy-Item", "Set-Content -Path", "BUILT-FROM $line"):
            self.assertLess(at["throw \"BUILD_FAILED cargo exited"], at[later], later)
        removed = self.job[at["foreach ($old in"]:self.job.index("\n", at["foreach ($old in"])]
        for what in ('verify$N.exe"', 'verify$N.exe.built-from', "$ex"):
            self.assertIn(what, removed)
        self.assertIn("exit /b %CARGO_EXIT%", self.job)
        self.assertIn("made no verifier", self.job)

    def test_the_guest_refuses_a_bad_number_or_commit_and_removes_no_path_built_from_them_unchecked(self):
        self.assertIn("-notmatch '^[0-9]{1,6}$'", self.job)
        self.assertIn("-notmatch '^[0-9a-f]{40}$'", self.job)
        recursive = [line for line in self.job.splitlines() if "-Recurse" in line and "Remove-Item" in line]
        self.assertEqual(len(recursive), 1)
        self.assertIn('$d -ne "$w\\src$N"', recursive[0])


if __name__ == "__main__":
    unittest.main()
