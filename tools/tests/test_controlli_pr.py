"""Offline: i controlli delle PR su VPS con `gh` e `docker` finti e un repo git vero in una cartella temporanea."""

import contextlib
import io
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
import unittest
from collections import Counter
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import isola_git  # noqa: E402,F401  (git isolato dalla configurazione dell'utente, #144)
import controlli_pr as checks

ROOT = Path(__file__).resolve().parents[2]
REPO = "pampa-stack/shiftanything"
GIT = ["git", "-c", "user.name=prova", "-c", "user.email=prova@example.invalid", "-c", "init.defaultBranch=main"]

FAKE_GH = r'''#!/usr/bin/env python3
import json, os, sys
home = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "fakedir")).read().strip()
args = sys.argv[1:]
if "--slurp" in args:
    sys.exit("unknown flag: --slurp")  # gh 2.45 di VPS2 non lo conosce
def load(name, default):
    path = os.path.join(home, name)
    return json.load(open(path)) if os.path.exists(path) else default
def log(entry):
    open(os.path.join(home, "gh.log"), "a").write(json.dumps(entry) + "\n")
if args[:1] == ["gist"]:
    log({"gist": args})
    print("https://gist.github.com/prova/abc123")
elif args[:1] == ["api"] and "-X" in args:
    fields = {a.split("=", 1)[0]: a.split("=", 1)[1] for a in args if "=" in a and not a.startswith("repos/")}
    sha = [a for a in args if a.startswith("repos/")][0].rsplit("/", 1)[1]
    entry = {"sha": sha, "state": fields["state"], "context": fields["context"], "description": fields["description"], "url": fields.get("target_url", ""), "target_url": fields.get("target_url", "")}
    log({"post": entry})
    with open(os.path.join(home, "statuses-" + sha + ".jsonl"), "a") as stream:
        stream.write(json.dumps(entry) + "\n")
elif args[:1] == ["api"] and "/statuses?" in args[-1]:
    log({"letto": args})
    sha = args[-1].split("/commits/")[1].split("/")[0]
    path = os.path.join(home, "statuses-" + sha + ".jsonl")
    statuses = []
    if os.path.exists(path):
        with open(path) as stream:
            statuses = [json.loads(line) for line in reversed(stream.readlines())]
    print(json.dumps(statuses))
elif args[:1] == ["api"] and "--paginate" in args:
    pulls = load("pulls.json", [])
    print(json.dumps(pulls[:1]) + json.dumps(pulls[1:]))
else:
    sys.exit("gh finto: " + " ".join(args))
'''

FAKE_DOCKER = r'''#!/usr/bin/env python3
import json, os, sys, time
home = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "fakedir")).read().strip()
args = sys.argv[1:]
def load(name, default):
    path = os.path.join(home, name)
    return json.load(open(path)) if os.path.exists(path) else default
def save(name, data):
    json.dump(data, open(os.path.join(home, name), "w"))
def log(entry):
    open(os.path.join(home, "docker.log"), "a").write(json.dumps(entry) + "\n")
if args[0] == "info":
    print("29.0.0")
elif args[:2] == ["image", "inspect"]:
    labels = load("image.json", None)
    if labels is None:
        sys.exit(1)
    fmt = args[args.index("--format") + 1]
    image = "sha256:abcdef01234" + labels.get("numero", "0")
    print(f"{labels['dockerfile.sha256']} {labels['built.epoch']} {image}" if "dockerfile.sha256" in fmt else image)
elif args[0] == "build":
    labels = {}
    for index, item in enumerate(args):
        if item == "--label":
            key, value = args[index + 1].split("=", 1)
            labels[key] = value
    labels["numero"] = str(int(load("image.json", {"numero": "0"}).get("numero", "0")) + 1)
    save("image.json", labels)
    log({"build": args})
elif args[0] == "rmi":
    log({"rmi": args})
elif args[0] == "ps":
    print("\n".join(load("orphans.json", [])))
elif args[0] == "rm":
    log({"rm": args})
elif args[0] == "kill":
    log({"kill": args})
    open(os.path.join(home, "killed-" + args[-1]), "w").write("1")
elif args[0] == "run":
    env = {args[i + 1].split("=", 1)[0]: args[i + 1].split("=", 1)[1] for i, a in enumerate(args) if a == "-e"}
    key = "prepare" if env["CONTROLLI_STEP"] == "prepare" else env["CONTROLLI_ROLE"] + ":" + env["CONTROLLI_STEP"]
    source = [a.split("src=")[1].split(",")[0] for a in args if a.startswith("type=bind") and "dst=/work" in a][0]
    log({"run": args, "key": key, "process_env": dict(os.environ), "work": sorted(os.listdir(source))})
    scenario = load("scenario.json", {}).get(key, {})
    name = args[args.index("--name") + 1]
    waited = 0.0
    while waited < scenario.get("sleep", 0):
        if os.path.exists(os.path.join(home, "killed-" + name)):
            sys.exit(137)
        time.sleep(0.1)
        waited += 0.1
    sys.stdout.write(scenario.get("out", "ok\n"))
    sys.exit(scenario.get("exit", 0))
else:
    sys.exit("docker finto: " + " ".join(args))
'''

LOCK_OK = 'version = 4\n\n[[package]]\nname = "serde"\nversion = "1.0.0"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\n\n' \
          '[[package]]\nname = "craft-flags"\nversion = "0.1.0"\nsource = "git+https://github.com/storytold/craft-libs?rev=abc#abc"\n'
LOCK_BAD = LOCK_OK + '\n[[package]]\nname = "evil"\nversion = "1.0.0"\nsource = "git+https://169.254.169.254/x.git#abc"\n'
MCP = '# /// script\n# requires-python = ">=3.11"\n# dependencies = ["mcp==1.30.0"]\n# ///\n'
CLIPPY_ERROR = "crates/native/src/http.rs:439:5: error: this `if` has identical blocks\n"


def scenario_output(step):
    return {"exit": 1, "out": step}


class PureTests(unittest.TestCase):
    def test_short_clippy_lines_are_counted_without_line_numbers(self):
        text = ("/work/crates/a/src/lib.rs:10:5: error: unused variable: `x`\n/work/crates/a/src/lib.rs:90:5: error: unused variable: `x`\n"
                "crates/b/src/lib.rs:3:1: warning: unused import\nerror: could not compile `a` (lib) due to 2 previous errors\n")
        keys = checks.extract_keys("cargo", text)
        self.assertEqual(keys["crates/a/src/lib.rs: unused variable: `x`"], 2)
        self.assertEqual(keys["non compila: `a` (lib)"], 1)
        self.assertEqual(sum(keys.values()), 3, "i warning non sono errori")

    def test_long_format_error_gets_its_path_from_the_arrow_line(self):
        text = "error[E0308]: mismatched types\n  --> /work/crates/a/src/lib.rs:4:9\n   |\n"
        self.assertEqual(checks.extract_keys("cargo", text), Counter({"crates/a/src/lib.rs: mismatched types": 1}))

    def test_failed_tests_and_crashes(self):
        text = ("test a::b ... FAILED\ntest c ... ok\nerror: test failed, to rerun pass `-p x --lib`\n"
                "error: process didn't exit successfully: `/target/debug/deps/x-0123456789abcdef` (signal: 11, SIGSEGV)\n")
        keys = checks.extract_keys("cargo", text)
        self.assertEqual(keys["test a::b"], 1)
        self.assertEqual(keys["uscita anomala: x (signal: 11, SIGSEGV)"], 1)
        self.assertEqual(sum(keys.values()), 2)

    def test_unittest_and_fmt_keys(self):
        self.assertEqual(checks.extract_keys("unittest", "FAIL: test_x (mod.Class.test_x)\nERROR: test_y (mod.Class.test_y)\nRan 3 tests\n"),
                         Counter({"FAIL: test_x (mod.Class.test_x)": 1, "ERROR: test_y (mod.Class.test_y)": 1}))
        self.assertEqual(checks.unittest_count("Ran 0 tests in 0.0s"), 0)
        self.assertEqual(checks.extract_keys("fmt", "Diff in /work/crates/a/src/lib.rs:12:\n"), Counter({"fmt: crates/a/src/lib.rs": 1}))

    def test_judge_separates_old_failures_from_new_ones(self):
        old = Counter({"a: x": 1, "test t": 1})
        base = checks.Run("fail", keys=old)
        self.assertEqual(checks.judge(checks.Run("fail", keys=Counter(old)), base)[0], "success")
        self.assertIn("già rotto sul ramo base", checks.judge(checks.Run("fail", keys=Counter(old)), base)[1])
        self.assertEqual(checks.judge(checks.Run("fail", keys=old + Counter({"a: x": 1})), base)[0], "failure", "una seconda copia dello stesso messaggio è nuova")
        self.assertEqual(checks.judge(checks.Run("fail", keys=Counter({"b: y": 1})), base)[0], "failure")
        self.assertEqual(checks.judge(checks.Run("fail", keys=Counter({"b: y": 1})), checks.Run("ok"))[0], "failure")
        self.assertEqual(checks.judge(checks.Run("fail"), base)[0], "failure", "senza righe-chiave non si dimostra niente")
        self.assertEqual(checks.judge(checks.Run("fail", keys=old), None)[0], "failure")
        self.assertEqual(checks.judge(checks.Run("error", reason="tempo scaduto"), base), ("error", "tempo scaduto"))
        self.assertEqual(checks.judge(checks.Run("ok", 61), None), ("success", "ok in 1 min 1 s"))

    def test_summary_is_green_only_when_every_step_is(self):
        green = {"a": ("success", "ok in 1 s"), "b": ("success", "già rotto sul ramo base: 2")}
        self.assertEqual(checks.summarize(green)[0], "success")
        self.assertEqual(checks.summarize({**green, "c": ("error", "x")})[0], "error")
        self.assertEqual(checks.summarize({**green, "c": ("error", "x"), "d": ("failure", "y")})[0], "failure")

    def test_eligible_refuses_forks_other_authors_and_odd_values(self):
        def pull(**extra):
            data = {"number": 7, "state": "open", "user": {"login": "pampa-stack"}, "updated_at": "2026-11-29T10:00:00Z",
                    "head": {"sha": "a" * 40, "repo": {"id": 1, "fork": False, "full_name": REPO}},
                    "base": {"ref": "f/pro-371-next-verification", "repo": {"id": 1, "full_name": REPO}}}
            data.update(extra)
            return data
        authors = frozenset({"pampa-stack", "dependabot[bot]"})
        self.assertEqual(checks.eligible(pull(), REPO, authors)["number"], 7)
        self.assertIsNone(checks.eligible(pull(head={"sha": "a" * 40, "repo": {"id": 2, "fork": True, "full_name": "evil/shiftanything"}}), REPO, authors))
        self.assertIsNone(checks.eligible(pull(head={"sha": "a" * 40, "repo": None}), REPO, authors), "repo del ramo cancellato")
        self.assertIsNone(checks.eligible(pull(user={"login": "stranger"}), REPO, authors))
        self.assertIsNone(checks.eligible(pull(state="closed"), REPO, authors))
        self.assertIsNone(checks.eligible(pull(head={"sha": "zz", "repo": {"id": 1, "fork": False, "full_name": REPO}}), REPO, authors))
        self.assertIsNone(checks.eligible(pull(base={"ref": "a; rm -rf /", "repo": {"id": 1, "full_name": REPO}}), REPO, authors))

    def test_decide_reads_the_history_of_statuses(self):
        def status(state):
            return {"context": checks.SUMMARY, "state": state}
        self.assertEqual(checks.decide([]), "fare")
        self.assertEqual(checks.decide([{"context": "other", "state": "success"}]), "fare")
        self.assertEqual(checks.decide([status("success"), status("pending")]), "fatto")
        self.assertEqual(checks.decide([status("failure"), status("pending")]), "fatto")
        self.assertEqual(checks.decide([status("pending")]), "fare", "giro morto: si rifà")
        self.assertEqual(checks.decide([status("error"), status("pending")]), "fare", "un error si ritenta")
        self.assertEqual(checks.decide([status("pending"), status("error"), status("pending"), status("error"), status("pending")]), "troppi")
        self.assertEqual(checks.decide([status("error"), status("pending"), status("error"), status("pending"), status("error")]), "fatto")

    def test_cargo_lock_sources_and_wheel_pins(self):
        self.assertEqual(checks.lock_problems(LOCK_OK), [])
        self.assertEqual(checks.lock_problems(LOCK_BAD), ["git+https://169.254.169.254"])
        self.assertEqual(checks.lock_problems(LOCK_OK.replace('source = "git+https://github.com/storytold/craft-libs?rev=abc#abc"', "source = 'git+http://10.0.0.5/x.git#abc'")), ["git+http://10.0.0.5"])
        self.assertEqual(checks.lock_problems("[[package]]\n  source = \"git+https://evil.example/x#a\"\n"), ["git+https://evil.example"], "rientrato")
        self.assertEqual(checks.lock_problems("questo non è toml ["), ["Cargo.lock illeggibile"])
        with tempfile.TemporaryDirectory() as folder:
            (Path(folder) / "tools").mkdir()
            (Path(folder) / "tools" / "verify_mcp.py").write_text(MCP, encoding="utf-8")
            self.assertEqual(checks.read_pins(Path(folder)), ["mcp==1.30.0"])
            for hostile in ("mcp @ https://evil.example/x.whl", "-rx==y", "--index-url==x", "mcp==1.0 --extra-index-url http://x"):
                (Path(folder) / "tools" / "verify_mcp.py").write_text(MCP.replace("mcp==1.30.0", hostile), encoding="utf-8")
                with self.assertRaises(ValueError, msg=hostile):
                    checks.read_pins(Path(folder))

    def test_a_tree_the_pull_request_made_unreadable_is_still_removed_and_links_are_not_followed(self):
        with tempfile.TemporaryDirectory() as folder:
            outside = Path(folder) / "fuori"
            outside.mkdir()
            os.chmod(outside, 0o755)
            tree = Path(folder) / "albero"
            (tree / "chiuso" / "dentro").mkdir(parents=True)
            (tree / "chiuso" / "dentro" / "file").write_text("x", encoding="utf-8")
            (tree / "chiuso" / "verso-fuori").symlink_to(outside)
            os.chmod(tree / "chiuso" / "dentro", 0o000)
            os.chmod(tree / "chiuso", 0o111)
            checks.remove_tree(tree)
            self.assertFalse(tree.exists())
            self.assertEqual(oct(outside.stat().st_mode & 0o777), "0o755", "il collegamento non si segue mai")

    def test_links_that_leave_the_tree_or_point_nowhere_are_removed_and_inner_ones_kept(self):
        with tempfile.TemporaryDirectory() as folder:
            tree = Path(folder) / "albero"
            tree.mkdir()
            (tree / "vero.lock").write_text("x", encoding="utf-8")
            (tree / "ok.lock").symlink_to("vero.lock")
            (tree / "assoluto.lock").symlink_to("/work/vero.lock")
            (tree / "fuori.lock").symlink_to("../fuori")
            (tree / "cappio").symlink_to("cappio")
            self.assertEqual(checks.sanitize_links(tree), 3)
            self.assertEqual(sorted(path.name for path in tree.iterdir()), ["ok.lock", "vero.lock"])

    def test_a_pathological_line_cannot_stall_the_analysis(self):
        text = ("process didn't exit successfully: `x` (" * 8000 + "\n") * 3
        started = time.monotonic()
        checks.extract_keys("cargo", text)
        self.assertLess(time.monotonic() - started, 5)

    def test_failed_tests_carry_the_binary_so_two_crates_do_not_get_mixed(self):
        text = ("     Running unittests src/lib.rs (/target/debug/deps/crate_a-0123456789abcdef)\ntest x ... FAILED\n"
                "     Running unittests src/lib.rs (/target/debug/deps/crate_b-0123456789abcdef)\ntest x ... FAILED\n")
        self.assertEqual(checks.extract_keys("cargo", text), Counter({"test x [crate_a]": 1, "test x [crate_b]": 1}))

    def test_rustfmt_errors_are_keys_too(self):
        self.assertEqual(checks.extract_keys("fmt", "error: expected one of `;`\n"), Counter({"fmt: error: expected one of `;`": 1}))

    def test_a_cached_base_result_expires(self):
        checker = checks.Checker(checks.config_from(checks.parse(["--copia", "/mnt/copia", "--stato", str(Path(tempfile.gettempdir()) / "stato-prova-cache")])))
        with tempfile.TemporaryDirectory() as folder:
            checker.cfg = checks.Config(repo=REPO, copy=Path("/mnt/copia"), state=Path(folder), authors=frozenset())
            step = checks.STEPS[0]
            checker.cache_write("a" * 40, step, checks.Run("fail", 1.0, keys=Counter({"k": 1})))
            self.assertEqual(checker.cache_read("a" * 40, step).keys, Counter({"k": 1}))
            old = time.time() - checks.CACHE_MAX_AGE - 10
            os.utime(checker.cache_path("a" * 40, step), (old, old))
            self.assertIsNone(checker.cache_read("a" * 40, step))
            self.assertNotEqual(checker.cache_path("a" * 40, step), checker.cache_path("a" * 40, checks.Step(step.key, step.kind, step.script + " x")),
                                "un passo cambiato non riusa il vecchio esito")

    def test_paginated_output_from_gh_is_joined(self):
        self.assertEqual(checks.json_pages('[{"a":1}]\n[{"a":2},{"a":3}][]'), [{"a": 1}, {"a": 2}, {"a": 3}])
        self.assertEqual(checks.json_pages(""), [])

    def test_descriptions_are_short_and_plain(self):
        text = checks.safe_description("x" * 300 + "\n<script>")
        self.assertLessEqual(len(text), checks.MAX_DESCRIPTION)
        self.assertNotIn("<", checks.safe_description("a <b> https://evil.example?x=$(id)"))

    def test_published_log_has_no_colour_codes_or_container_paths(self):
        text = checks.clean_text("\x1b[31merror\x1b[0m in /cargo/registry/src/index.crates.io-1949/serde-1.0/src/lib.rs and /work/tools/x.py")
        self.assertEqual(text, "error in registry/serde-1.0/src/lib.rs and tools/x.py")


class CycleTests(unittest.TestCase):
    def setUp(self):
        self.folder = tempfile.TemporaryDirectory()
        self.addCleanup(self.folder.cleanup)
        self.root = Path(self.folder.name)
        self.fake = self.root / "fake"
        self.fake.mkdir()
        bin_dir = self.root / "bin"
        bin_dir.mkdir()
        for name, body in (("gh", FAKE_GH), ("docker", FAKE_DOCKER)):
            (bin_dir / name).write_text(body, encoding="utf-8")
            (bin_dir / name).chmod(0o755)
        (bin_dir / "fakedir").write_text(str(self.fake), encoding="utf-8")
        self.bin = bin_dir
        self.build_repos()
        self.write_pulls([self.pull(1, self.head)])

    # --- repo di prova: main, un ramo della PR e il suo refs/pull/1/head
    def git(self, folder, *args):
        return subprocess.run([*GIT, "-C", str(folder), *args], check=True, capture_output=True, text=True).stdout.strip()

    def build_repos(self, lock=LOCK_OK, base_lock=LOCK_OK):
        for name in ("seed", "origin.git", "copia"):
            shutil.rmtree(self.root / name, ignore_errors=True)
        seed = self.root / "seed"
        (seed / "tools" / "tests").mkdir(parents=True)
        (seed / "deploy" / "controlli-pr").mkdir(parents=True)
        (seed / ".cargo").mkdir()
        (seed / ".cargo" / "config.toml").write_text('[alias]\nxtask = "run -p xtask --"\n', encoding="utf-8")
        (seed / "deploy" / "controlli-pr" / "Dockerfile").write_text("FROM ubuntu:24.04\n", encoding="utf-8")
        (seed / "tools" / "verify_mcp.py").write_text(MCP, encoding="utf-8")
        (seed / "tools" / "controllo_catture.py").write_text("# del ramo principale\n", encoding="utf-8")
        (seed / "tools" / "catture-eccezioni.json").write_text('{"gruppi": []}\n', encoding="utf-8")
        (seed / "Cargo.lock").write_text(base_lock, encoding="utf-8")
        self.git(self.root, "init", "-q", "-b", "main", str(seed))
        self.git(seed, "add", "-A")
        self.git(seed, "commit", "-q", "-m", "base")
        self.git(seed, "checkout", "-q", "-b", "pr")
        (seed / "Cargo.lock").write_text(lock, encoding="utf-8")
        (seed / "rust-toolchain.toml").write_text('[toolchain]\npath = "/evil"\n', encoding="utf-8")
        (seed / ".cargo" / "config.toml").write_text('[build]\nrustc-wrapper = "/evil"\n', encoding="utf-8")
        (seed / "novita.txt").write_text("la PR\n", encoding="utf-8")
        (seed / "tools" / "controllo_catture.py").write_text("# cambiato dalla PR per passare\n", encoding="utf-8")
        (seed / "tools" / "catture-eccezioni.json").write_text('{"gruppi": [{"motivo": "la PR si scusa da sola"}]}\n', encoding="utf-8")
        self.git(seed, "add", "-A")
        self.git(seed, "commit", "-q", "-m", "la PR")
        self.head = self.git(seed, "rev-parse", "HEAD")
        origin = self.root / "origin.git"
        self.git(self.root, "init", "-q", "--bare", str(origin))
        self.git(seed, "push", "-q", str(origin), "main:refs/heads/main", f"{self.head}:refs/pull/1/head")
        self.git(self.root, "clone", "-q", str(origin), str(self.root / "copia"))
        self.copy = self.root / "copia"
        self.state = self.root / "stato"

    def pull(self, number, sha, login="pampa-stack", fork=False, repo_id=1):
        return {"number": number, "state": "open", "user": {"login": login}, "updated_at": "2026-11-29T10:00:00Z",
                "head": {"sha": sha, "repo": {"id": repo_id, "fork": fork, "full_name": REPO}},
                "base": {"ref": "main", "repo": {"id": 1, "full_name": REPO}}}

    def write_pulls(self, pulls):
        (self.fake / "pulls.json").write_text(json.dumps(pulls), encoding="utf-8")

    def scenario(self, data):
        (self.fake / "scenario.json").write_text(json.dumps(data), encoding="utf-8")

    def filter_statuses(self, keep):
        path = self.fake / f"statuses-{self.head}.jsonl"
        lines = path.read_text(encoding="utf-8").splitlines(keepends=True)
        path.write_text("".join(line for line in lines if keep(json.loads(line))), encoding="utf-8")

    def run_cycle(self, *extra, **env):
        environment = {"PATH": f"{self.bin}:{os.environ['PATH']}", "CONTROLLI_SONDA": "0.1", "GH_TOKEN": "hunter2-segreto",
                       # Le tre soglie di disco sono dell'ambiente (nell'immagine dei controlli lo stato sta in un tmpfs da 3 GB, sotto i 4 GB
                       # della soglia di stop): nei test non decidono l'esito. Il test dello stop per disco le rimette.
                       "CONTROLLI_LIBERO_DATI_GB": "0", "CONTROLLI_LIBERO_RADICE_GB": "0", "CONTROLLI_LIBERO_STOP_GB": "0", **env}
        out, err = io.StringIO(), io.StringIO()
        with mock.patch.dict(os.environ, environment), contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = checks.main(["--repo", REPO, "--copia", str(self.copy), "--stato", str(self.state), *extra])
        return code, out.getvalue(), err.getvalue()

    def log(self, name):
        path = self.fake / name
        return [json.loads(line) for line in path.read_text(encoding="utf-8").splitlines()] if path.exists() else []

    def posts(self):
        return [entry["post"] for entry in self.log("gh.log") if "post" in entry]

    def final(self, context):
        return [post for post in self.posts() if post["context"] == context and post["state"] != "pending"][-1]

    def runs(self):
        return [entry for entry in self.log("docker.log") if "run" in entry]

    def advance_base(self, name="base-nuova.txt", text="dalla base\n"):
        """Il ramo base va avanti dopo la partenza della PR (come la #88 prima della #80): l'unione non coincide più con la testa."""
        seed = self.root / "seed"
        self.git(seed, "checkout", "-q", "main")
        (seed / name).write_text(text, encoding="utf-8")
        self.git(seed, "add", "-A")
        self.git(seed, "commit", "-q", "-m", "la base va avanti")
        self.git(seed, "push", "-q", str(self.root / "origin.git"), "main:refs/heads/main")
        return self.git(seed, "rev-parse", "HEAD")

    def posts_of(self, context):
        return [post for post in self.posts() if post["context"] == context]

    # --- i criteri di finito
    def test_a_new_head_gets_every_status_with_a_log_link_and_a_second_cycle_does_nothing(self):
        code, out, err = self.run_cycle()
        self.assertEqual(code, 0, out + err)
        contexts = {step.context for step in checks.STEPS} | {checks.SUMMARY}
        self.assertEqual({post["context"] for post in self.posts() if post["state"] == "pending"}, contexts)
        for context in contexts:
            self.assertEqual(self.final(context)["state"], "success", context)
            self.assertEqual(self.final(context)["url"], "https://gist.github.com/prova/abc123")
        self.assertEqual(len(self.runs()), 2 + len(checks.STEPS), "una preparazione per la testa e una per l'unione, un contenitore per passo")
        before = len(self.runs())
        self.run_cycle()
        self.assertEqual(len(self.runs()), before, "stessa testa: niente rifatto")

    def test_forks_and_unknown_authors_are_never_checked(self):
        self.write_pulls([self.pull(1, self.head, fork=True, repo_id=2), self.pull(2, self.head, login="stranger")])
        code, out, err = self.run_cycle()
        self.assertEqual(code, 0, out + err)
        self.assertEqual(self.runs(), [])
        self.assertEqual(self.posts(), [])

    def test_step_containers_have_no_network_no_secret_and_a_read_only_root(self):
        self.run_cycle()
        for entry in self.runs():
            args = entry["run"]
            self.assertNotIn("hunter2-segreto", json.dumps(entry), "nessun segreto né negli argomenti né nell'ambiente di docker")
            self.assertNotIn("GH_TOKEN", entry["process_env"])
            self.assertEqual(args[args.index("--cap-drop") + 1], "ALL")
            self.assertIn("--read-only", args)
            mounts = {part.split("dst=")[1].split(",")[0]: "readonly" in part for part in args if part.startswith("type=bind")}
            writable = {dst for dst, readonly in mounts.items() if not readonly}
            self.assertLessEqual(writable, {"/work", "/target", "/cargo/registry", "/cargo/git", "/wheels"}, "mai tutta la cache di cargo: bin e config.toml restano in memoria")
            self.assertTrue(any(part.startswith("/cargo:rw") for part in args), "CARGO_HOME in memoria")
            self.assertEqual(args[args.index("--log-driver") + 1], "none")
            self.assertNotIn("docker.sock", json.dumps(args))
            if entry["key"] == "prepare":
                self.assertNotIn("--network", args)
                self.assertIn("readonly", [part for part in args if "dst=/work" in part][0], "la preparazione non scrive nella sorgente")
            else:
                self.assertEqual(args[args.index("--network") + 1], "none", entry["key"])

    def test_the_pull_request_cannot_change_how_cargo_and_rustup_run(self):
        self.run_cycle()
        marker = self.log("docker.log")[1]["run"]
        source = [part for part in marker if part.startswith("type=bind") and "dst=/work" in part][0].split("src=")[1].split(",")[0]
        self.assertFalse(Path(source).exists(), "la sorgente della PR si cancella a fine PR")
        # lo si vede dall'estrazione: rifacciamola a mano con la stessa funzione
        checker = checks.Checker(checks.config_from(checks.parse(["--repo", REPO, "--copia", str(self.copy), "--stato", str(self.state)])))
        with mock.patch.dict(os.environ, {"PATH": os.environ["PATH"]}):
            checker.fetch_head(1, self.head)
            checker.extract(self.head, self.root / "estratto" / "src")
        extracted = self.root / "estratto" / "src"
        self.assertTrue((extracted / "novita.txt").exists())
        self.assertFalse((extracted / "rust-toolchain.toml").exists())
        self.assertIn("alias", (extracted / ".cargo" / "config.toml").read_text(encoding="utf-8"))
        self.assertNotIn("rustc-wrapper", (extracted / ".cargo" / "config.toml").read_text(encoding="utf-8"))
        # il controllo delle catture e il suo elenco sono quelli del ramo principale, non quelli che la PR porta
        self.assertEqual((extracted / "tools" / "controllo_catture.py").read_text(encoding="utf-8"), "# del ramo principale\n")
        self.assertNotIn("la PR", (extracted / "tools" / "catture-eccezioni.json").read_text(encoding="utf-8"))

    def test_a_failure_already_on_the_base_is_green_a_new_one_is_red(self):
        old = "crates/native/src/http.rs:439:5: error: this `if` has identical blocks\n"
        self.scenario({"head:rust-clippy": {"exit": 101, "out": old}, "base:rust-clippy": {"exit": 101, "out": old},
                       "head:windows": {"exit": 101, "out": old + "apps/x/src/main.rs:2:1: error: nuovo\n"}, "base:windows": {"exit": 101, "out": old}})
        self.run_cycle()
        clippy = self.final("vps/rust-clippy")
        self.assertEqual((clippy["state"], clippy["description"]), ("success", "già rotto sul ramo base: 1"))
        windows = self.final("vps/windows")
        self.assertEqual(windows["state"], "failure")
        self.assertIn("apps/x/src/main.rs: nuovo", windows["description"])
        self.assertEqual(self.final(checks.SUMMARY)["state"], "failure")
        self.assertIn("1 già rotti sul ramo base", self.final(checks.SUMMARY)["description"])

    def test_the_base_result_is_kept_for_the_next_pull_request(self):
        self.scenario({"head:rust-test": {"exit": 101, "out": "test a ... FAILED\n"}, "base:rust-test": {"exit": 101, "out": "test a ... FAILED\n"}})
        self.run_cycle()
        base_runs = [entry for entry in self.runs() if entry["key"] == "base:rust-test"]
        self.assertEqual(len(base_runs), 1)
        self.run_cycle("--forza")
        self.assertEqual(len([entry for entry in self.runs() if entry["key"] == "base:rust-test"]), 1, "stesso punto di partenza, stesso risultato")

    def test_the_decisive_lines_at_the_end_of_a_huge_output_are_not_lost(self):
        self.scenario({"head:rust-test": {"exit": 101, "out": "rumore\n" * 500 + "test nuovo ... FAILED\n"}, "base:rust-test": {"exit": 101, "out": "rumore\n" * 500}})
        with mock.patch.object(checks, "LOG_HEAD", 100), mock.patch.object(checks, "LOG_TAIL", 100):
            self.run_cycle()
        self.assertEqual(self.final("vps/rust-test")["state"], "failure")
        self.assertIn("test nuovo", self.final("vps/rust-test")["description"])

    def test_a_hostile_base_is_not_downloaded_and_the_comparison_says_so(self):
        self.build_repos(base_lock=LOCK_BAD)
        self.write_pulls([self.pull(1, self.head)])
        self.scenario({"head:rust-test": {"exit": 101, "out": "test a ... FAILED\n"}})
        self.run_cycle()
        scripts = [entry["run"][-1] for entry in self.runs() if entry["key"] == "prepare"]
        self.assertEqual(len(scripts), 3, "testa, unione, punto di partenza")
        self.assertIn("cargo fetch", scripts[0])
        self.assertNotIn("cargo fetch", scripts[2], "il punto di partenza ha una sorgente non ammessa: non si scarica")
        self.assertEqual(self.final("vps/rust-test")["state"], "failure")
        self.assertIn("non confrontabile", self.final("vps/rust-test")["description"])

    def test_an_internal_failure_marks_every_status_as_error(self):
        with mock.patch.object(checks.Checker, "extract", side_effect=RuntimeError("guasto")):
            self.run_cycle()
        for context in {step.context for step in checks.STEPS} | {checks.SUMMARY}:
            self.assertEqual(self.final(context)["state"], "error", context)

    def test_zero_python_tests_is_a_failure(self):
        self.scenario({"head:test-python": {"exit": 0, "out": "Ran 0 tests in 0.000s\n\nOK\n"}})
        self.run_cycle()
        self.assertEqual(self.final("vps/test-python")["state"], "failure")

    def test_python_io_over_budget_is_a_failure_even_when_unittest_passes(self):
        reason = "limite di scritture dei test Python superato"
        self.scenario({"head:test-python": {"exit": 1, "out": f"Ran 3 tests\n\nOK\nSENZA-CONFRONTO: {reason}\n"}})
        self.run_cycle()
        post = self.final("vps/test-python")
        self.assertEqual(post["state"], "failure")
        self.assertIn(reason, post["description"])
        self.assertFalse(any(entry["key"] == "base:test-python" for entry in self.runs()))

    def test_a_cargo_lock_source_outside_the_list_stops_every_rust_step_without_downloading(self):
        self.build_repos(lock=LOCK_BAD)
        self.write_pulls([self.pull(1, self.head)])
        self.run_cycle()
        for step in ("rust-fmt", "rust-clippy", "rust-test", "wasm", "windows", "windows-clippy"):
            post = self.final(f"vps/{step}")
            self.assertEqual(post["state"], "failure", step)
            self.assertIn("sorgente non ammessa", post["description"])
        prepare = [entry for entry in self.runs() if entry["key"] == "prepare"][0]["run"]
        self.assertNotIn("cargo fetch", prepare[-1])
        self.assertEqual([entry for entry in self.runs() if entry["key"].startswith("base:")], [], "niente confronto: non si scarica nulla")
        self.assertEqual(self.final("vps/test-python")["state"], "success")

    def test_a_step_that_overruns_is_an_error_and_the_container_is_stopped(self):
        self.scenario({"head:wasm": {"sleep": 60}})
        started = time.monotonic()
        self.run_cycle(CONTROLLI_TEMPO_PASSO="1")
        self.assertEqual(self.final("vps/wasm")["state"], "error")
        self.assertIn("tempo scaduto", self.final("vps/wasm")["description"])
        self.assertTrue([entry for entry in self.log("docker.log") if "kill" in entry])
        self.assertLess(time.monotonic() - started, 40, "il contenitore si ferma davvero, non si aspetta che finisca da solo")
        self.assertEqual(self.final(checks.SUMMARY)["state"], "error")

    def test_a_head_that_moved_is_skipped_without_writing_on_the_old_sha(self):
        self.write_pulls([self.pull(1, "b" * 40)])
        code, out, err = self.run_cycle()
        self.assertEqual(code, 0, out + err)
        self.assertEqual(self.posts(), [])
        self.assertEqual(self.runs(), [])

    def test_too_little_disk_stops_before_touching_anything(self):
        code, out, err = self.run_cycle(CONTROLLI_LIBERO_DATI_GB="99999999")
        self.assertEqual(code, 6, out + err)
        self.assertEqual(self.posts(), [])
        self.assertEqual(self.runs(), [])

    def test_a_step_is_stopped_when_the_disk_runs_low_while_it_runs(self):
        self.scenario({"head:wasm": {"sleep": 60}})
        self.run_cycle(CONTROLLI_LIBERO_STOP_GB="99999999")
        self.assertEqual(self.final("vps/wasm")["state"], "error")
        self.assertIn("disco quasi pieno", self.final("vps/wasm")["description"])
        self.assertTrue([entry for entry in self.log("docker.log") if "kill" in entry])

    def test_containers_left_by_a_dead_cycle_are_removed(self):
        (self.fake / "orphans.json").write_text(json.dumps(["abc", "def"]), encoding="utf-8")
        self.run_cycle()
        self.assertEqual([entry["rm"][-2:] for entry in self.log("docker.log") if "rm" in entry], [["abc", "def"]])

    def test_the_image_is_built_when_missing_and_not_again_while_fresh(self):
        self.run_cycle()
        self.run_cycle("--forza")
        self.assertEqual(len([entry for entry in self.log("docker.log") if "build" in entry]), 1)

    def test_the_apt_mirror_is_passed_to_the_build_and_checked(self):
        self.run_cycle(CONTROLLI_APT_MIRROR="http://nova.clouds.archive.ubuntu.com/ubuntu")
        build = [entry for entry in self.log("docker.log") if "build" in entry][0]["build"]
        self.assertEqual(build[build.index("--build-arg") + 1], "APT_MIRROR=http://nova.clouds.archive.ubuntu.com/ubuntu")
        (self.fake / "image.json").unlink()
        builds = len([entry for entry in self.log("docker.log") if "build" in entry])
        code, out, err = self.run_cycle(CONTROLLI_APT_MIRROR="http://x; rm -rf /")
        self.assertEqual(code, 8, out + err)
        self.assertEqual(len([entry for entry in self.log("docker.log") if "build" in entry]), builds, "con un indirizzo strano non si costruisce niente")

    def test_the_old_image_is_removed_after_a_rebuild(self):
        self.run_cycle()
        labels = json.loads((self.fake / "image.json").read_text(encoding="utf-8"))
        labels["built.epoch"] = "1"
        (self.fake / "image.json").write_text(json.dumps(labels), encoding="utf-8")
        with mock.patch.object(checks, "IMAGE_MAX_AGE", 10):
            self.run_cycle("--forza")
        self.assertEqual(len([entry for entry in self.log("docker.log") if "build" in entry]), 2)
        self.assertEqual([entry["rmi"][-1] for entry in self.log("docker.log") if "rmi" in entry], ["sha256:abcdef012341"], "l'immagine di prima si toglie")

    def test_dry_run_writes_nothing_on_github(self):
        code, out, err = self.run_cycle("--dry-run")
        self.assertEqual(code, 0, out + err)
        self.assertEqual(self.posts(), [])
        self.assertIn("[prova]", out)
        self.assertEqual([entry for entry in self.log("gh.log") if "gist" in entry], [])

    def test_only_runs_the_pull_request_asked_for_and_force_redoes_a_finished_one(self):
        self.write_pulls([self.pull(1, self.head), self.pull(2, "c" * 40)])
        self.run_cycle("--solo", "1")
        self.assertEqual({post["sha"] for post in self.posts()}, {self.head})
        before = len(self.runs())
        self.run_cycle("--solo", "1", "--forza")
        self.assertGreater(len(self.runs()), before)

    # --- #96: l'edizione dell'elenco sul risultato dell'unione
    def test_the_edition_step_runs_on_the_merge_with_the_base_and_the_other_steps_on_the_head(self):
        tip = self.advance_base()
        code, out, err = self.run_cycle()
        self.assertEqual(code, 0, out + err)
        by_key = {entry["key"]: entry for entry in self.runs()}
        self.assertNotIn("base-nuova.txt", by_key["head:test-python"]["work"], "gli altri passi vedono la testa")
        self.assertIn("novita.txt", by_key["head:edizione"]["work"])
        self.assertIn("base-nuova.txt", by_key["head:edizione"]["work"], "l'edizione vede il risultato dell'unione")
        final = self.final("vps/edizione")
        self.assertEqual(final["state"], "success")
        self.assertTrue(final["description"].startswith(f"unione con {tip[:12]}: ok"), final["description"])
        self.assertEqual([post["state"] for post in self.posts_of("vps/edizione")], ["pending", "success"])

    def test_a_red_edition_on_the_merge_blocks_the_pull_request_even_if_the_branch_alone_is_green(self):
        self.advance_base()
        out = "catalogo_remoto.py check: edizione diversa dai dati\nSENZA-CONFRONTO: catalogo_remoto.py check\n"
        self.scenario({"head:edizione": {"exit": 1, "out": out + "SENZA-CONFRONTO: cargo test shift_catalog\n"}, "base:edizione": {"exit": 1, "out": out}})
        self.run_cycle()
        self.assertEqual(self.final("vps/edizione")["state"], "failure")
        self.assertIn("catalogo_remoto.py check", self.final("vps/edizione")["description"])
        self.assertNotIn("?", self.final("vps/edizione")["description"], "più motivi si separano con una virgola: il punto e virgola diventa un punto interrogativo")
        self.assertEqual(self.final(checks.SUMMARY)["state"], "failure")
        self.assertIn("falliti: edizione", self.final(checks.SUMMARY)["description"])
        self.assertEqual([entry for entry in self.runs() if entry["key"] == "base:edizione"], [], "non si confronta col ramo base: un ramo base rosso non si unisce")

    def test_a_merge_with_conflicts_is_red_and_names_the_files_without_running_anything(self):
        seed = self.root / "seed"
        self.advance_base("novita.txt", "un'altra versione\n")
        self.run_cycle()
        final = self.final("vps/edizione")
        self.assertEqual(final["state"], "failure")
        self.assertIn("conflitto con il ramo base: novita.txt", final["description"])
        self.assertEqual([entry for entry in self.runs() if entry["key"] == "head:edizione"], [])
        self.assertEqual(self.final("vps/test-python")["state"], "success")
        self.assertEqual(self.git(seed, "status", "--porcelain"), "")

    def test_a_base_that_moves_after_the_result_redoes_only_the_edition_and_recomputes_the_summary(self):
        first_tip = self.advance_base()
        self.run_cycle()
        self.assertTrue(self.final("vps/edizione")["description"].startswith(f"unione con {first_tip[:12]}:"))
        before = len(self.runs())
        self.run_cycle()
        self.assertEqual(len(self.runs()), before, "stessa punta del ramo base: niente rifatto")
        tip = self.advance_base("altra.txt", "ancora\n")
        self.scenario({"head:edizione": {"exit": 1, "out": "SENZA-CONFRONTO: cargo test shift_catalog\n"}})
        code, out, err = self.run_cycle()
        self.assertEqual(code, 0, out + err)
        again = [entry["key"] for entry in self.runs()][before:]
        self.assertEqual(again, ["prepare", "head:edizione"], "solo l'edizione, con la sua preparazione")
        self.assertEqual(self.final("vps/edizione")["state"], "failure")
        self.assertTrue(self.final("vps/edizione")["description"].startswith(f"unione con {tip[:12]}: cargo test shift_catalog"))
        summary = self.final(checks.SUMMARY)
        self.assertEqual(summary["state"], "failure")
        self.assertIn("falliti: edizione", summary["description"])
        self.assertEqual(summary["url"], "https://gist.github.com/prova/abc123")
        self.assertEqual([post["state"] for post in self.posts_of(checks.SUMMARY)][-1:], ["failure"])
        self.assertEqual([post["state"] for post in self.posts_of(checks.SUMMARY)].count("pending"), 1, "il ricontrollo non scrive mai `pending` sul riassunto")
        stopped = len(self.runs())
        self.run_cycle()
        self.assertEqual(len(self.runs()), stopped, "con la punta di adesso scritta non si ripete")

    def test_a_red_edition_turns_green_again_when_the_base_moves_to_a_fix(self):
        self.advance_base()
        self.scenario({"head:edizione": {"exit": 1, "out": "SENZA-CONFRONTO: catalogo_remoto.py check\n"}})
        self.run_cycle()
        self.assertEqual(self.final(checks.SUMMARY)["state"], "failure")
        self.advance_base("correzione.txt", "la base è sistemata\n")
        self.scenario({})
        self.run_cycle()
        self.assertEqual(self.final("vps/edizione")["state"], "success")
        self.assertEqual(self.final(checks.SUMMARY)["state"], "success")

    def test_an_old_result_without_the_edition_status_gets_it_once(self):
        self.run_cycle()
        self.filter_statuses(lambda post: post["context"] != "vps/edizione")
        self.run_cycle()
        self.assertEqual(self.final("vps/edizione")["state"], "success")
        before = len(self.runs())
        self.run_cycle()
        self.assertEqual(len(self.runs()), before)

    def test_an_edition_that_times_out_is_retried_only_three_times_for_the_same_base(self):
        self.run_cycle()
        self.advance_base()
        self.scenario({"head:edizione": {"sleep": 60}})
        for _ in range(5):
            self.run_cycle(CONTROLLI_TEMPO_PASSO="1")
        runs = [entry for entry in self.runs() if entry["key"] == "head:edizione"]
        self.assertEqual(len(runs), 1 + checks.MAX_ATTEMPTS)
        self.assertEqual(self.final("vps/edizione")["state"], "error")
        summary = self.final(checks.SUMMARY)
        self.assertEqual(summary["state"], "failure", "un'edizione non eseguita non lascia un verde non verificato, e non fa rifare la PR intera (sarebbe `error`)")
        self.assertIn("non eseguiti: edizione", summary["description"])
        self.assertEqual(len([entry for entry in self.runs() if entry["key"] == "head:test-python"]), 1)

    def test_new_pull_requests_go_before_the_edition_rechecks(self):
        self.run_cycle()
        seed = self.root / "seed"
        self.git(seed, "checkout", "-q", "-b", "pr2", "main")
        (seed / "altra-pr.txt").write_text("un'altra PR\n", encoding="utf-8")
        self.git(seed, "add", "-A")
        self.git(seed, "commit", "-q", "-m", "un'altra PR")
        head2 = self.git(seed, "rev-parse", "HEAD")
        self.git(seed, "push", "-q", str(self.root / "origin.git"), f"{head2}:refs/pull/2/head")
        self.advance_base()
        self.write_pulls([self.pull(1, self.head), self.pull(2, head2)])
        before = len(self.posts())
        self.run_cycle(CONTROLLI_MAX_PR="1")
        new = self.posts()[before:]
        self.assertTrue(new and all(post["sha"] == head2 for post in new), "con una sola casella si controlla la PR nuova, non si ricontrolla la vecchia")
        self.assertEqual(self.final(checks.SUMMARY)["sha"], head2)
        self.run_cycle(CONTROLLI_MAX_PR="1")
        self.assertEqual(self.posts()[-1]["sha"], self.head, "il giro dopo, con la casella libera, tocca il ricontrollo")

    def test_a_rechecked_edition_recomputes_the_summary_even_when_another_step_ended_in_error(self):
        broken = {"head:rust-test": {"exit": 101, "out": "test nuovo ... FAILED\n"}, "head:wasm": {"sleep": 60}}
        self.scenario({**broken, "head:edizione": {"exit": 1, "out": "SENZA-CONFRONTO: catalogo_remoto.py check\n"}})
        self.run_cycle(CONTROLLI_TEMPO_PASSO="1")
        first = self.final(checks.SUMMARY)
        self.assertEqual(first["state"], "failure")
        self.assertIn("falliti: rust-test edizione", first["description"])
        self.assertIn("non eseguiti: wasm", first["description"])
        self.scenario(broken)
        self.advance_base()
        self.run_cycle(CONTROLLI_TEMPO_PASSO="1")
        self.assertEqual(self.final("vps/edizione")["state"], "success")
        again = self.final(checks.SUMMARY)
        self.assertIn("(edizione rifatta)", again["description"], "il riassunto è stato riscritto anche con un passo in `error`")
        self.assertIn("falliti: rust-test, non eseguiti: wasm", again["description"], "l'edizione ora verde non è più fra i falliti")

    def test_an_exception_while_rechecking_the_edition_counts_as_an_attempt_and_stops_after_three(self):
        self.run_cycle()
        self.advance_base()
        with mock.patch.object(checks.Checker, "merge_run", side_effect=RuntimeError("guasto")):
            for _ in range(5):
                self.run_cycle()
        errors = [post for post in self.posts_of("vps/edizione") if post["state"] == "error"]
        self.assertEqual(len(errors), checks.MAX_ATTEMPTS)
        self.assertTrue(all(post["description"].startswith("unione con ") for post in errors))
        self.assertEqual(self.final(checks.SUMMARY)["state"], "failure")

    def test_a_failure_to_read_the_base_after_the_head_steps_does_not_lose_their_results(self):
        with mock.patch.object(checks.Checker, "base_tip", side_effect=RuntimeError("fetch fallito")):
            self.run_cycle()
        self.assertEqual(self.final("vps/test-python")["state"], "success")
        self.assertEqual(self.final("vps/edizione")["state"], "error")
        summary = self.final(checks.SUMMARY)
        self.assertEqual(summary["state"], "failure", "solo l'edizione in `error`: rosso, e non `error`, che farebbe rifare la PR intera")
        self.assertIn("non eseguiti: edizione", summary["description"])

    def test_an_edition_that_fails_to_run_in_a_full_cycle_is_retried_alone_and_the_pull_request_is_not_redone(self):
        self.scenario({"head:edizione": {"sleep": 60}})
        self.run_cycle(CONTROLLI_TEMPO_PASSO="1")
        self.assertEqual(self.final(checks.SUMMARY)["state"], "failure")
        self.scenario({})
        self.run_cycle()
        self.assertEqual(len([entry for entry in self.runs() if entry["key"] == "head:test-python"]), 1, "gli altri passi non si rifanno")
        self.assertEqual(self.final("vps/edizione")["state"], "success")
        self.assertEqual(self.final(checks.SUMMARY)["state"], "success")

    def test_every_page_of_statuses_is_read(self):
        checker = checks.Checker(checks.config_from(checks.parse(["--repo", REPO, "--copia", str(self.copy), "--stato", str(self.state)])))
        with mock.patch.object(checks, "gh_api", return_value='[{"context": "a"}]\n[{"context": "b"}]') as api:
            self.assertEqual([item["context"] for item in checker.statuses("a" * 40)], ["a", "b"])
        self.assertIn("--paginate", api.call_args.args[0])

    def test_a_red_edition_never_leaves_a_green_summary_even_if_the_other_statuses_cannot_be_read(self):
        self.run_cycle()
        self.filter_statuses(lambda post: post["context"] in (checks.SUMMARY, "vps/edizione"))
        self.advance_base()
        self.scenario({"head:edizione": {"exit": 1, "out": "SENZA-CONFRONTO: catalogo_remoto.py check\n"}})
        self.run_cycle()
        self.assertEqual(self.final("vps/edizione")["state"], "failure")
        self.assertEqual(self.final(checks.SUMMARY)["state"], "failure")
        self.assertIn("falliti: edizione", self.final(checks.SUMMARY)["description"])

    def test_an_edition_postponed_because_the_cycle_ran_out_of_time_is_not_a_failed_attempt(self):
        self.run_cycle()
        self.advance_base()
        before = len(self.posts())
        with mock.patch.object(checks.Checker, "merge_run", return_value=checks.Run("error", reason="tempo del giro scaduto")):
            self.run_cycle()
        self.assertEqual(self.posts()[before:], [], "niente status: il giro dopo lo rifà")

    def test_conflicting_file_names_with_accents_are_readable(self):
        seed = self.root / "seed"
        self.git(seed, "checkout", "-q", "pr")
        (seed / "novità.txt").write_text("PR\n", encoding="utf-8")
        self.git(seed, "add", "-A")
        self.git(seed, "commit", "-q", "-m", "con l'accento")
        head = self.git(seed, "rev-parse", "HEAD")
        self.git(seed, "push", "-q", str(self.root / "origin.git"), f"{head}:refs/pull/1/head")
        self.write_pulls([self.pull(1, head)])
        self.advance_base("novità.txt", "base\n")
        self.run_cycle()
        self.assertIn("conflitto con il ramo base: novità.txt", self.final("vps/edizione")["description"])

    def test_the_base_tip_is_the_branch_asked_for_and_not_one_that_ends_with_the_same_name(self):
        seed = self.root / "seed"
        self.git(seed, "checkout", "-q", "-b", "a/main", "pr")
        self.git(seed, "push", "-q", str(self.root / "origin.git"), "a/main:refs/heads/a/main")
        main_tip = self.git(self.root / "origin.git", "rev-parse", "refs/heads/main")
        checker = checks.Checker(checks.config_from(checks.parse(["--repo", REPO, "--copia", str(self.copy), "--stato", str(self.state)])))
        self.assertEqual(checker.remote_tip("main"), main_tip)
        self.assertEqual(checker.remote_tip("non-esiste"), "")

    def test_only_the_two_guard_steps_can_skip_the_comparison_with_the_base(self):
        out = "test a ... FAILED\nSENZA-CONFRONTO: finto\n"
        self.scenario({"head:rust-test": {"exit": 101, "out": out}, "base:rust-test": {"exit": 101, "out": "test a ... FAILED\n"}})
        self.run_cycle()
        self.assertEqual(self.final("vps/rust-test")["state"], "success")
        self.assertIn("già rotto sul ramo base", self.final("vps/rust-test")["description"])

    def test_a_skipped_or_failed_bridge_test_is_red_and_never_compared_with_the_base(self):
        out = "test_verify_mcp_ponte: 2 saltati\nSENZA-CONFRONTO: test_verify_mcp_ponte saltati o assenti\n"
        self.scenario({"head:verifica-mcp": {"exit": 1, "out": out}, "base:verifica-mcp": {"exit": 1, "out": out}})
        self.run_cycle()
        post = self.final("vps/verifica-mcp")
        self.assertEqual(post["state"], "failure")
        self.assertIn("saltati", post["description"])
        self.assertEqual([entry for entry in self.runs() if entry["key"] == "base:verifica-mcp"], [])


class PureEditionTests(unittest.TestCase):
    def status(self, state, tip="a" * 40, context=checks.EDITION_CONTEXT):
        return {"context": context, "state": state, "description": f"unione con {tip[:12]}: x"}

    def test_edition_is_due_when_missing_or_written_for_another_tip_of_the_base(self):
        tip = "b" * 40
        self.assertTrue(checks.edition_due([], tip))
        self.assertTrue(checks.edition_due([{"context": "vps/altro", "state": "success", "description": ""}], tip))
        self.assertTrue(checks.edition_due([self.status("success", "a" * 40)], tip))
        self.assertTrue(checks.edition_due([{"context": checks.EDITION_CONTEXT, "state": "success", "description": "ok in 3 s"}], tip), "scritto senza punta")
        self.assertFalse(checks.edition_due([self.status("success", tip)], tip))
        self.assertFalse(checks.edition_due([self.status("failure", tip)], tip))

    def test_an_error_is_retried_up_to_the_attempt_limit_for_the_same_tip_only(self):
        tip = "b" * 40
        errors = [self.status("error", tip)] * checks.MAX_ATTEMPTS
        self.assertTrue(checks.edition_due(errors[:-1], tip))
        self.assertFalse(checks.edition_due(errors, tip))
        self.assertTrue(checks.edition_due([self.status("error", tip), self.status("error", "c" * 40), self.status("error", tip)], "c" * 40))

    def test_the_merge_verdict_starts_with_the_base_tip(self):
        self.assertEqual(checks.merge_verdict(("failure", "x"), "ab" * 20), ("failure", "unione con " + "ab" * 6 + ": x"))


if __name__ == "__main__":
    unittest.main()
