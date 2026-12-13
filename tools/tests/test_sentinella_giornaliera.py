"""Offline: the daily command with a fake `gh` on PATH."""

import fcntl
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from datetime import datetime, timezone
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import isola_git  # noqa: E402,F401  (git isolato dalla configurazione dell'utente, #144)
import aggiorna_release as updater
from ai_catalogo import LOTTO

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
  "api graphql"*) if [ -n "${FAKE_GRAPHQL:-}" ]; then python3 "$FAKE_GRAPHQL" "$@"; else echo '{"data":{}}'; fi ;;
  *) echo "gh: HTTP 404 (HTTP 404)" >&2; exit 1 ;;
esac
"""


# Risponde come GitHub per le voci AI: ogni repo chiesto esiste con i dati del file, tranne quelli in FAKE_GONE (non trovati).
FAKE_GRAPHQL_PY = r"""
import json, os, re, sys
voci = {v["repo"].removeprefix("https://github.com/").lower(): v for v in json.load(open(os.environ["FAKE_AI"]))["entries"]}
gone = {n.lower() for n in os.environ.get("FAKE_GONE", "").split(",") if n}
query = sys.argv[-1]
dati, errori = {}, []
for alias, owner, name in re.findall(r'(r\d+): repository\(owner:"([^"]+)",name:"([^"]+)"\)', query):
    chiave = f"{owner}/{name}".lower()
    voce = voci.get(chiave)
    if voce is None or chiave in gone:
        dati[alias] = None
        errori.append({"type": "NOT_FOUND", "path": [alias]})
        continue
    dati[alias] = {"nameWithOwner": f"{owner}/{name}", "stargazerCount": voce["stars"]["count"], "isArchived": False, "isFork": False,
                   "description": "", "licenseInfo": {"spdxId": voce["license"]["spdx"]} if voce["license"]["spdx"] else None,
                   "repositoryTopics": {"nodes": []}, "defaultBranchRef": {"target": {"committedDate": os.environ["FAKE_TODAY"] + "T00:00:00Z"}}}
print(json.dumps({"data": dati, **({"errors": errori} if errori else {})}))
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
        tools = self.seed / "tools"
        tools.mkdir()
        for name in ("aggiorna_release.py", "apri_issue_aggiornamenti.py"):
            shutil.copyfile(ROOT / "tools" / name, tools / name)
        (tools / "doc-hashes.json").write_text('{"schema": 1, "apps": {}}', encoding="utf-8")
        self.git(self.seed, "init", "-q", "-b", BRANCH)
        self.git(self.seed, "add", "-A")
        self.git(self.seed, "commit", "-q", "-m", "ramo principale")
        self.git(self.root, "clone", "-q", str(self.seed), str(self.copy))
        self.observed = updater.github_release("Zackriya-Solutions/meetily", updater.json_file(FIXTURE))[0]

    def git(self, folder, *args):
        return subprocess.run([*GIT, "-C", str(folder), *args], check=True, capture_output=True, text=True).stdout.strip()

    def run_command(self, before, extra=(), **flags):
        catalog = [{"id": "meetily", "repo": REPO, "release": before},
                   {"id": "senza-release", "repo": "https://github.com/example/missing"}]
        for name, data in (("catalog.json", catalog), ("shifter.json", {"profiles": []}), ("rules.json", [])):
            (self.root / name).write_text(json.dumps(data), encoding="utf-8")
        inherited = {key: value for key, value in os.environ.items() if key != "PYTHONDONTWRITEBYTECODE"}
        env = {**inherited, "PATH": f"{self.root / 'bin'}:{os.environ['PATH']}", "FAKE_LOG": str(self.root / "gh.log"), "FAKE_RELEASE": str(FIXTURE),
               "FAKE_BODY": str(self.root / "body.md"), "SENTINELLA_COPIA": str(self.copy),
               "SENTINELLA_RAMO": BRANCH, "SENTINELLA_PROVA": "1", **flags}
        env = {key: value for key, value in env.items() if value is not None}  # SENTINELLA_RAMO=None: variabile non impostata
        result = subprocess.run(
            [str(COMMAND), "--catalog", str(self.root / "catalog.json"), "--shifter", str(self.root / "shifter.json"),
             "--approved", str(self.root / "rules.json"), *extra],
            cwd=self.root, env=env, capture_output=True, text=True, timeout=60, check=False)
        log = (self.root / "gh.log").read_text(encoding="utf-8") if (self.root / "gh.log").exists() else ""
        return result, log

    def seed_ai_files(self, voci):
        core = self.seed / "crates" / "core"
        core.mkdir(parents=True)
        for name in ("ai-programmi.json", "ai-categorie.json", "ai-vocabolario.txt"):
            shutil.copyfile(ROOT / "crates" / "core" / name, core / name)
        ai = core / "ai.json"
        ai.write_text(json.dumps({"format": 1, "entries": voci}), encoding="utf-8")
        # The weekly discovery is not due, so the daily run only needs valid JSON here.
        (core / "ai-testi.json").write_text("{}", encoding="utf-8")
        shutil.copyfile(ROOT / "tools" / "ai_catalogo.py", self.seed / "tools" / "ai_catalogo.py")
        today = datetime.now(timezone.utc).date().isoformat()  # the weekly discovery is not due: it would need the lists
        (self.seed / "tools" / "ai-baseline.json").write_text(json.dumps({"last_discovery": today, "link_per_lista": {}}), encoding="utf-8")
        self.git(self.seed, "add", "-A")
        self.git(self.seed, "commit", "-q", "-m", "voci AI")
        fake = self.root / "graphql.py"
        fake.write_text(FAKE_GRAPHQL_PY, encoding="utf-8")
        return {"FAKE_GRAPHQL": str(fake), "FAKE_AI": str(ai), "FAKE_TODAY": today}

    def test_the_ai_entries_are_checked_when_the_branch_carries_their_files(self):
        # #115: three entries are gone for the (fake) API, so the issue says they leave the filter.
        voci = json.loads((ROOT / "crates" / "core" / "ai.json").read_text(encoding="utf-8"))["entries"]
        gone = [voce["repo"].removeprefix("https://github.com/") for voce in voci[:3]]
        flags = self.seed_ai_files(voci[:LOTTO + 1])
        result, log = self.run_command(self.observed, FAKE_GONE=",".join(gone), **flags)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("voci AI cambiate: 3", result.stdout)
        self.assertGreater(log.count("api graphql"), 1)
        body = (self.root / "body.md").read_text(encoding="utf-8")
        self.assertIn("esce dal filtro", body)
        self.assertIn(voci[0]["id"], body)

    def test_a_broken_ai_answer_does_not_stop_the_app_releases(self):
        # An empty GitHub answer for the AI entries must not hide the release of the apps (the issue still opens).
        voci = json.loads((ROOT / "crates" / "core" / "ai.json").read_text(encoding="utf-8"))["entries"]
        flags = self.seed_ai_files(voci[:1])
        flags.pop("FAKE_GRAPHQL")  # the default fake answers {"data":{}}
        result, log = self.run_command({**self.observed, "version": "v0.4.0", "date": "2026-10-01"}, **flags)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("voci AI saltate", result.stdout)
        self.assertIn("voci AI cambiate: 0", result.stdout)
        self.assertIn("meetily", (self.root / "body.md").read_text(encoding="utf-8"))

    def test_every_array_that_can_be_empty_is_expanded_the_way_bash_3_2_accepts(self):
        # macOS ships bash 3.2: under `set -u` "${nome[@]}" of an empty array is "unbound variable" there (fixed in bash 4.4).
        # No bash 3.2 here, so the script text is checked: arrays started empty must use ${nome[@]+"${nome[@]}"}.
        text = COMMAND.read_text(encoding="utf-8")
        empty = re.findall(r"local (\w+)=\(\)", text)
        self.assertIn("ai_flags", empty)
        for name in empty:
            self.assertIsNone(re.search(r'(?<!\+)"\$\{%s\[@\]\}"' % name, text), name)  # the bare form, not the one after "+"
            self.assertIn('${%s[@]+"${%s[@]}"}' % (name, name), text, name)

    def test_the_ai_check_is_skipped_when_the_branch_lacks_its_files(self):
        result, log = self.run_command(self.observed)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("voci AI cambiate: 0", result.stdout)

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

    def test_without_a_branch_override_the_copy_follows_a_freshly_fetched_main_not_an_old_branch(self):
        # Il ramo vecchio resta fermo; main avanza dopo l'ultimo clone della copia (#375).
        self.git(self.seed, "checkout", "-q", "-b", "main")
        (self.seed / "solo-main.txt").write_text("fatto su main", encoding="utf-8")
        self.git(self.seed, "add", "-A")
        self.git(self.seed, "commit", "-q", "-m", "avanza main")
        old_tip = self.git(self.seed, "rev-parse", BRANCH)
        result, _ = self.run_command(self.observed, SENTINELLA_RAMO=None, SENTINELLA_PROVA=None)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.git(self.copy, "rev-parse", "HEAD"), self.git(self.seed, "rev-parse", "main"))
        self.assertNotEqual(self.git(self.copy, "rev-parse", "HEAD"), old_tip)
        self.assertTrue((self.copy / "solo-main.txt").exists())

    def test_an_old_branch_in_the_environment_is_refused_without_the_explicit_trial_flag(self):
        # Il ramo vecchio nell'ambiente del timer (SENTINELLA_RAMO) non deve riportare la sentinella indietro (#375).
        result, log = self.run_command(self.observed, SENTINELLA_PROVA=None)
        self.assertEqual(result.returncode, 6, result.stderr)
        self.assertIn("legge solo main", result.stderr)
        self.assertNotIn("issue create", log)
        self.assertNotEqual(self.git(self.copy, "rev-parse", "--abbrev-ref", "HEAD"), "HEAD")  # la copia non è stata mossa

    def test_main_is_accepted_without_the_trial_flag(self):
        self.git(self.seed, "checkout", "-q", "-b", "main")
        result, _ = self.run_command(self.observed, SENTINELLA_RAMO="main", SENTINELLA_PROVA=None)
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_the_default_branch_is_main_and_the_fetch_comes_before_the_checkout(self):
        text = COMMAND.read_text(encoding="utf-8")
        self.assertIn('SENTINELLA_RAMO:-main}', text)
        self.assertLess(text.index(" fetch --quiet origin"), text.index("checkout --quiet --detach"))

    def test_a_missing_copy_is_a_clear_error_and_writes_nothing(self):
        shutil.rmtree(self.copy)
        result, log = self.run_command(self.observed)
        self.assertEqual(result.returncode, 2)
        self.assertIn("Copia dedicata mancante", result.stderr)
        self.assertIn("gh repo clone", result.stderr)
        self.assertNotIn("issue create", log)

    def test_a_run_limited_with_app_is_a_trial_and_leaves_the_issue_alone(self):
        result, log = self.run_command({**self.observed, "version": "v0.4.0"}, extra=["--app", "meetily"])
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("`meetily` · release · v0.4.0 → v0.5.0", result.stdout)
        self.assertNotIn("issue create", log)
        self.assertNotIn("label create", log)

    def test_the_skipped_apps_are_listed_in_the_output(self):
        result, _ = self.run_command(self.observed)
        self.assertIn("saltate per no_stable_supported_source: senza-release", result.stdout)

    def test_a_second_run_at_the_same_time_stops_with_a_clear_message(self):
        lock = Path(self.git(self.copy, "rev-parse", "--absolute-git-dir")) / "sentinella.lock"
        with lock.open("w") as held:
            fcntl.flock(held, fcntl.LOCK_EX | fcntl.LOCK_NB)
            result, log = self.run_command(self.observed)
        self.assertEqual(result.returncode, 3)
        self.assertIn("già in corso", result.stderr)
        self.assertNotIn("issue create", log)

    def test_a_copy_edited_by_hand_is_refused_not_silently_used(self):
        (self.copy / "tools" / "aggiorna_release.py").write_text("sbagliato\n", encoding="utf-8")
        before = self.git(self.copy, "rev-parse", "HEAD")
        self.git(self.seed, "commit", "-q", "--allow-empty", "-m", "avanza")
        result, log = self.run_command(self.observed)
        self.assertEqual(self.git(self.copy, "rev-parse", "HEAD"), before)
        self.assertEqual(result.returncode, 5)
        self.assertIn("modifiche a mano", result.stderr)
        self.assertNotIn("issue create", log)

    def test_versioned_link_to_an_external_script_is_never_executed(self):
        target = self.root / "external.py"
        marker = self.root / "executed"
        target.write_text(f"open({str(marker)!r}, 'w').write('executed')\n", encoding="utf-8")
        script = self.seed / "tools" / "aggiorna_release.py"
        script.unlink()
        script.symlink_to(target)
        self.git(self.seed, "add", "-A")
        self.git(self.seed, "commit", "-q", "-m", "link")
        result, _ = self.run_command(self.observed)
        self.assertNotEqual(result.returncode, 0)
        self.assertFalse(marker.exists())

    def test_a_branch_without_the_sentinel_files_stops_before_enabling_anything(self):
        self.git(self.seed, "rm", "-q", "tools/doc-hashes.json")
        self.git(self.seed, "commit", "-q", "-m", "senza baseline")
        result, log = self.run_command(self.observed)
        self.assertEqual(result.returncode, 4)
        self.assertIn("manca tools/doc-hashes.json", result.stderr)
        self.assertNotIn("issue create", log)

    def test_a_branch_that_does_not_exist_is_an_error(self):
        result, log = self.run_command(self.observed, SENTINELLA_RAMO="f/non-esiste")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("non-esiste", result.stderr)
        self.assertNotIn("issue create", log)

    def test_real_errors_exit_nonzero_and_write_nothing(self):
        for flags, message in (({"FAKE_DOWN": "1"}, "Nessuna release letta"), ({"FAKE_NO_LOGIN": "1"}, None)):
            with self.subTest(flags=flags):
                result, log = self.run_command({**self.observed, "version": "v0.4.0"}, **flags)
                self.assertNotEqual(result.returncode, 0)
                if message:
                    self.assertIn(message, result.stderr)
                else:
                    # Without a login nothing else is asked of GitHub.
                    self.assertEqual(log.strip(), "api user --jq .login")
                self.assertNotIn("issue create", log)
                (self.root / "gh.log").unlink(missing_ok=True)


if __name__ == "__main__":
    unittest.main()
