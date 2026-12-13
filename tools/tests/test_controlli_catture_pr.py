"""Offline: il controllo delle catture sulle PR (`tools/controlli_catture_pr.py`) con un `gh` finto e un remoto git locale."""

import hashlib
import json
import os
import shutil
import stat
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import isola_git  # noqa: E402,F401  (git isolato dalla configurazione dell'utente, #144)
sys.path.insert(0, str(ROOT / "tools" / "tests"))

import controlli_catture_pr as runner  # noqa: E402
from test_controllo_catture import png  # noqa: E402

GIT = ["git", "-c", "user.name=prova", "-c", "user.email=prova@example.invalid", "-c", "commit.gpgsign=false"]
REPO = "pampa-stack/shiftanything"
FAKE_GH = r'''#!/usr/bin/env python3
import json, os, sys
state = os.environ["FAKE_GH_STATE"]
args = sys.argv[1:]
if args[:2] == ["gist", "create"]:
    print("https://gist.example.invalid/abc")
    sys.exit(0)
assert args[0] == "api", args
rest = args[1:]
if "-X" in rest:  # POST di uno status
    fields = {a.split("=", 1)[0]: a.split("=", 1)[1] for a in rest if "=" in a and not a.startswith("repos/")}
    with open(os.path.join(state, "posted.jsonl"), "a") as out:
        out.write(json.dumps({"path": [a for a in rest if a.startswith("repos/")][0], **fields}) + "\n")
    sys.exit(0)
path = rest[-1]
name = "pulls.json" if "/pulls" in path else "statuses.json"
sys.stdout.write(open(os.path.join(state, name)).read())
'''


def pull(numero, sha, autore="pampa-stack", base="main", fork=False):
    deposito = {"id": 1, "full_name": REPO, "fork": False}
    return {"number": numero, "state": "open", "user": {"login": autore},
            "head": {"sha": sha, "repo": {"id": 2 if fork else 1, "full_name": REPO, "fork": fork}}, "base": {"ref": base, "repo": deposito}}


class EligibilityTests(unittest.TestCase):
    def test_only_open_same_repo_prs_of_listed_authors_are_checked(self):
        autori = frozenset({"pampa-stack"})
        sha = "a" * 40
        self.assertIsNotNone(runner.eligible(pull(1, sha), REPO, autori))
        self.assertIsNone(runner.eligible(pull(1, sha, fork=True), REPO, autori))
        self.assertIsNone(runner.eligible(pull(1, sha, autore="altro"), REPO, autori))
        self.assertIsNone(runner.eligible({**pull(1, sha), "state": "closed"}, REPO, autori))
        self.assertIsNone(runner.eligible(pull(1, "zzz"), REPO, autori))

    def test_a_result_is_redone_only_when_missing_or_not_finished(self):
        self.assertTrue(runner.due([]))
        self.assertFalse(runner.due([{"context": runner.CONTEXT, "state": "success"}]))
        self.assertFalse(runner.due([{"context": runner.CONTEXT, "state": "failure"}, {"context": runner.CONTEXT, "state": "pending"}]))
        self.assertTrue(runner.due([{"context": runner.CONTEXT, "state": "error"}]))
        self.assertFalse(runner.due([{"context": runner.CONTEXT, "state": "error"}] * 3))
        # ogni giro lascia un `pending` e un `error`: due giri non sono sei tentativi
        self.assertTrue(runner.due([{"context": runner.CONTEXT, "state": s} for s in ("error", "pending", "error", "pending")]))
        self.assertFalse(runner.due([{"context": runner.CONTEXT, "state": s} for s in ("error", "pending") * 3]))
        self.assertTrue(runner.due([{"context": "vps/controlli", "state": "success"}]))


class LimitsTests(unittest.TestCase):
    def test_a_limit_the_system_refuses_is_skipped_and_the_other_one_is_still_set(self):
        chiamate = []

        def finto(quale, valori):
            chiamate.append(quale)
            if quale == runner.resource.RLIMIT_AS:
                raise ValueError("current limit exceeds maximum limit")  # come su macOS

        with mock.patch.object(runner.resource, "setrlimit", finto):
            runner.limits()  # non solleva
        self.assertEqual(chiamate, [runner.resource.RLIMIT_AS, runner.resource.RLIMIT_CPU])

    def test_the_check_still_runs_when_no_limit_can_be_set(self):
        def rifiuta(quale, valori):
            raise OSError("not permitted")

        with mock.patch.object(runner.resource, "setrlimit", rifiuta):
            risultato = subprocess.run([sys.executable, "-c", "print('ok')"], capture_output=True, text=True, preexec_fn=runner.limits, check=False)
        self.assertEqual((risultato.returncode, risultato.stdout.strip()), (0, "ok"))


class PaginationTests(unittest.TestCase):
    def test_pages_written_one_after_the_other_are_joined(self):
        self.assertEqual(runner.json_pages('[{"a":1}][{"a":2}]\n[]'), [{"a": 1}, {"a": 2}])
        self.assertEqual(runner.json_pages(""), [])


class RunnerTests(unittest.TestCase):
    def setUp(self):
        self.cartella = tempfile.TemporaryDirectory()
        self.addCleanup(self.cartella.cleanup)
        self.radice = Path(self.cartella.name)
        self.state = self.radice / "stato"
        self.state.mkdir()
        bin_dir = self.radice / "bin"
        bin_dir.mkdir()
        (bin_dir / "gh").write_text(FAKE_GH, encoding="utf-8")
        (bin_dir / "gh").chmod((bin_dir / "gh").stat().st_mode | stat.S_IEXEC)
        patcher = mock.patch.dict(os.environ, {"PATH": f"{bin_dir}{os.pathsep}{os.environ['PATH']}", "FAKE_GH_STATE": str(self.state), "TMPDIR": str(self.radice)})
        patcher.start()
        self.addCleanup(patcher.stop)
        self.remoto, self.copia, self.lavoro = self.radice / "remoto.git", self.radice / "copia", self.radice / "lavoro"
        subprocess.run(["git", "init", "-q", "--bare", "-b", "main", str(self.remoto)], check=True)
        subprocess.run([*GIT, "clone", "-q", str(self.remoto), str(self.lavoro)], check=True, capture_output=True)
        self.git(self.lavoro, "checkout", "-q", "-b", "main")
        (self.lavoro / "tools").mkdir()
        shutil.copy(ROOT / "tools" / "controllo_catture.py", self.lavoro / "tools")
        (self.lavoro / "tools" / "catture-eccezioni.json").write_text('{"gruppi": []}', encoding="utf-8")
        self.git(self.lavoro, "add", "-A")
        self.git(self.lavoro, "commit", "-q", "-m", "base")
        self.git(self.lavoro, "push", "-q", "origin", "main")
        subprocess.run([*GIT, "clone", "-q", str(self.remoto), str(self.copia)], check=True, capture_output=True)

    def git(self, cartella, *argomenti):
        return subprocess.run([*GIT, "-C", str(cartella), *argomenti], check=True, capture_output=True, text=True).stdout.strip()

    def scrivi(self, percorso, dati):
        (self.lavoro / percorso).parent.mkdir(parents=True, exist_ok=True)
        (self.lavoro / percorso).write_bytes(dati)

    def pr(self, numero, *, immagini=(), togli=(), autore="pampa-stack", fork=False, toccare_elenco=None, tools_come_prima=True):
        """Un ramo dalla base con i file dati, commit separati per ogni immagine e uno per ogni `togli`; ne fa la testa di `refs/pull/N/head`."""
        self.git(self.lavoro, "checkout", "-q", "-B", f"f/pr-{numero}", "main")
        for percorso, dati in immagini:
            self.scrivi(percorso, dati)
            self.git(self.lavoro, "add", "-A")
            self.git(self.lavoro, "commit", "-q", "-m", f"aggiunge {percorso}")
        for percorso in togli:
            self.git(self.lavoro, "rm", "-q", percorso)
            self.git(self.lavoro, "commit", "-q", "-m", f"toglie {percorso}")
        if toccare_elenco is not None:
            (self.lavoro / "tools" / "catture-eccezioni.json").write_text(json.dumps(toccare_elenco), encoding="utf-8")
            self.git(self.lavoro, "add", "-A")
            self.git(self.lavoro, "commit", "-q", "-m", "cambia l'elenco")
        sha = self.git(self.lavoro, "rev-parse", "HEAD")
        self.git(self.lavoro, "push", "-q", "origin", f"HEAD:refs/heads/f/pr-{numero}")
        subprocess.run(["git", "-C", str(self.remoto), "update-ref", f"refs/pull/{numero}/head", sha], check=True)
        return pull(numero, sha, autore=autore, fork=fork)

    def esegui(self, pulls, statuses=None, *argomenti):
        (self.state / "pulls.json").write_text(json.dumps(pulls), encoding="utf-8")
        (self.state / "statuses.json").write_text(json.dumps(statuses or []), encoding="utf-8")
        (self.state / "posted.jsonl").write_text("", encoding="utf-8")
        codice = runner.main(["--repo", REPO, "--copia", str(self.copia), "--stato", "ignorato", *argomenti])
        scritti = [json.loads(riga) for riga in (self.state / "posted.jsonl").read_text(encoding="utf-8").splitlines()]
        return codice, scritti

    def test_a_pr_with_a_cropped_image_is_green_and_one_with_a_full_screen_image_is_red(self):
        buona = self.pr(1, immagini=[("docs/verification/x/finestra.png", png(1111, 650))])
        cattiva = self.pr(2, immagini=[("docs/verification/x/intera.png", png(2940, 1912))])
        codice, scritti = self.esegui([buona, cattiva])
        self.assertEqual(codice, 0)
        finali = {item["path"].rsplit("/", 1)[1]: item for item in scritti if item["state"] != "pending"}
        self.assertEqual(finali[buona["head"]["sha"]]["state"], "success")
        self.assertEqual(finali[cattiva["head"]["sha"]]["state"], "failure")
        self.assertIn("intera.png", finali[cattiva["head"]["sha"]]["description"])
        self.assertEqual({item["context"] for item in scritti}, {runner.CONTEXT})
        self.assertIn("target_url", finali[cattiva["head"]["sha"]])

    def test_an_image_added_and_removed_inside_the_pr_is_still_red(self):
        info = self.pr(3, immagini=[("docs/verification/x/intera.png", png(1440, 900))], togli=["docs/verification/x/intera.png"])
        _, scritti = self.esegui([info])
        self.assertEqual([item["state"] for item in scritti if item["state"] != "pending"], ["failure"])

    def test_a_pr_cannot_excuse_its_own_image_by_changing_the_list_it_carries(self):
        immagine = png(1440, 900)
        sha = hashlib.sha256(immagine).hexdigest()
        info = self.pr(4, immagini=[("docs/verification/x/intera.png", immagine)],
                       toccare_elenco={"gruppi": [{"motivo": "motivo abbastanza lungo", "regole": ["schermo"], "file": {"docs/verification/x/intera.png": sha}}]})
        # prova che l'elenco della PR, se fosse usato, scuserebbe davvero l'immagine
        self.assertEqual(runner.sys.modules["controllo_catture"].classifica("docs/verification/x/intera.png", immagine,
                         runner.sys.modules["controllo_catture"].carica_elenco(self.lavoro / "tools" / "catture-eccezioni.json")), [])
        # l'elenco della PR scusa tutto ciò che vuole, ma il giro usa quello del ramo principale della copia dedicata
        _, scritti = self.esegui([info])
        self.assertEqual([item["state"] for item in scritti if item["state"] != "pending"], ["failure"])

    def test_a_pr_that_predates_the_check_is_checked_too_and_images_already_in_the_base_are_not(self):
        self.scrivi("docs/verification/x/vecchia.png", png(1111, 650))
        self.git(self.lavoro, "add", "-A")
        self.git(self.lavoro, "commit", "-q", "-m", "immagine già nella base")
        self.git(self.lavoro, "push", "-q", "origin", "main")
        self.git(self.copia, "pull", "-q", "origin", "main")
        info = self.pr(5, immagini=[("docs/verification/x/nuova.png", png(1200, 640))])
        _, scritti = self.esegui([info])
        self.assertEqual([item["state"] for item in scritti if item["state"] != "pending"], ["success"])

    def test_forks_and_unlisted_authors_are_left_alone_and_a_finished_result_is_not_redone(self):
        fork = self.pr(6, immagini=[("docs/verification/x/intera.png", png(2940, 1912))], fork=True)
        altro = self.pr(7, immagini=[("docs/verification/x/intera.png", png(2940, 1912))], autore="sconosciuto")
        fatta = self.pr(8, immagini=[("docs/verification/x/intera.png", png(2940, 1912))])
        _, scritti = self.esegui([fork, altro, fatta], [{"context": runner.CONTEXT, "state": "failure"}])
        self.assertEqual([item for item in scritti if fork["head"]["sha"] in item["path"] or altro["head"]["sha"] in item["path"]], [])
        _, scritti = self.esegui([fatta], [{"context": runner.CONTEXT, "state": "failure"}])
        self.assertEqual(scritti, [])
        _, scritti = self.esegui([fatta], [{"context": runner.CONTEXT, "state": "failure"}], "--forza")
        self.assertEqual([item["state"] for item in scritti if item["state"] != "pending"], ["failure"])

    def test_dry_run_writes_nothing_to_github(self):
        info = self.pr(9, immagini=[("docs/verification/x/intera.png", png(2940, 1912))])
        codice, scritti = self.esegui([info], None, "--dry-run")
        self.assertEqual((codice, scritti), (0, []))

    def test_a_broken_check_is_an_error_status_not_a_green_one(self):
        info = self.pr(10, immagini=[("docs/verification/x/finestra.png", png(1111, 650))])
        (self.copia / "tools" / "catture-eccezioni.json").write_text("{", encoding="utf-8")
        _, scritti = self.esegui([info])
        self.assertEqual([item["state"] for item in scritti if item["state"] != "pending"], ["error"])


class ScriptTests(unittest.TestCase):
    def prova(self, principale, catture):
        """Lancia deploy/controlli-pr.sh con due script finti (`catture` None = il ramo non ce l'ha); dà (uscita, stdout)."""
        with tempfile.TemporaryDirectory() as cartella:
            base = Path(cartella)
            seme, copia, stato = base / "seme", base / "copia", base / "stato"
            (seme / "tools").mkdir(parents=True)
            (seme / "deploy" / "controlli-pr").mkdir(parents=True)
            (seme / "tools" / "controlli_pr.py").write_text(f"#!/usr/bin/env python3\nimport sys\nprint('PRINCIPALE')\nsys.exit({principale})\n", encoding="utf-8")
            if catture is not None:
                (seme / "tools" / "controlli_catture_pr.py").write_text(f"#!/usr/bin/env python3\nimport sys\nprint('CATTURE')\nsys.exit({catture})\n", encoding="utf-8")
            (seme / "deploy" / "controlli-pr" / "Dockerfile").write_text("FROM ubuntu:24.04\n", encoding="utf-8")
            subprocess.run([*GIT, "init", "-q", "-b", "f/prova", str(seme)], check=True)
            subprocess.run([*GIT, "-C", str(seme), "add", "-A"], check=True)
            subprocess.run([*GIT, "-C", str(seme), "commit", "-q", "-m", "ramo"], check=True)
            subprocess.run([*GIT, "clone", "-q", str(seme), str(copia)], check=True, capture_output=True)
            ambiente = {**os.environ, "CONTROLLI_COPIA": str(copia), "CONTROLLI_STATO": str(stato), "CONTROLLI_RAMO": "f/prova"}
            risultato = subprocess.run([str(ROOT / "deploy" / "controlli-pr.sh")], env=ambiente, capture_output=True, text=True, timeout=60, check=False)
            return risultato.returncode, risultato.stdout

    def test_the_exit_code_is_the_first_nonzero_one_and_a_branch_without_the_catture_runner_is_fine(self):
        self.assertEqual(self.prova(0, 7), (7, "PRINCIPALE\nCATTURE\n"))
        self.assertEqual(self.prova(0, 0), (0, "PRINCIPALE\nCATTURE\n"))
        self.assertEqual(self.prova(0, None), (0, "PRINCIPALE\n"))
        self.assertEqual(self.prova(3, 7), (3, "PRINCIPALE\nCATTURE\n"))

    def test_the_deploy_script_runs_the_catture_step_after_the_main_one_and_keeps_the_exit_code_of_the_first(self):
        with tempfile.TemporaryDirectory() as cartella:
            base = Path(cartella)
            seme, copia, stato = base / "seme", base / "copia", base / "stato"
            (seme / "tools").mkdir(parents=True)
            (seme / "deploy" / "controlli-pr").mkdir(parents=True)
            (seme / "tools" / "controlli_pr.py").write_text("#!/usr/bin/env python3\nimport sys\nprint('PRINCIPALE', *sys.argv[1:])\nsys.exit(3)\n", encoding="utf-8")
            (seme / "tools" / "controlli_catture_pr.py").write_text("#!/usr/bin/env python3\nimport sys\nprint('CATTURE', *sys.argv[1:])\n", encoding="utf-8")
            (seme / "deploy" / "controlli-pr" / "Dockerfile").write_text("FROM ubuntu:24.04\n", encoding="utf-8")
            subprocess.run([*GIT, "init", "-q", "-b", "f/prova", str(seme)], check=True)
            subprocess.run([*GIT, "-C", str(seme), "add", "-A"], check=True)
            subprocess.run([*GIT, "-C", str(seme), "commit", "-q", "-m", "ramo"], check=True)
            subprocess.run([*GIT, "clone", "-q", str(seme), str(copia)], check=True, capture_output=True)
            ambiente = {**os.environ, "CONTROLLI_COPIA": str(copia), "CONTROLLI_STATO": str(stato), "CONTROLLI_RAMO": "f/prova"}
            risultato = subprocess.run([str(ROOT / "deploy" / "controlli-pr.sh"), "--solo", "80", "--dry-run"], env=ambiente, capture_output=True, text=True, timeout=60, check=False)
            self.assertEqual(risultato.returncode, 3, risultato.stderr)
            self.assertIn("PRINCIPALE", risultato.stdout)
            self.assertIn("CATTURE --repo pampa-stack/shiftanything --copia", risultato.stdout)
            self.assertIn("--solo 80 --dry-run", risultato.stdout.split("CATTURE")[1])


if __name__ == "__main__":
    unittest.main()
