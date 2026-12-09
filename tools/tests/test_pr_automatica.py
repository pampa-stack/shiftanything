"""PR automatica dei giri (#208): ramo, commit, push, `gh`, e i due giri che la usano. Git vero in cartelle temporanee, `gh` finto."""
import io
import json
import os
import subprocess
import sys
import tempfile
import unittest
from datetime import datetime, timezone
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import app_nuove_trending as nuove
import controllo_automatico_mensile as mensile
import pr_automatica

RADICE = Path(__file__).resolve().parents[2]
GIT_ENV = {**os.environ, "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.org", "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.org"}


def git(cartella, *argomenti):
    return subprocess.run(["git", *argomenti], cwd=cartella, env=GIT_ENV, capture_output=True, text=True, check=True).stdout.strip()


def repo_con_origine(cartella, file=None):
    """(origine bare, copia clonata) con un commit su main."""
    origine, copia = Path(cartella) / "origine.git", Path(cartella) / "copia"
    subprocess.run(["git", "init", "-q", "--bare", "-b", "main", str(origine)], check=True)
    subprocess.run(["git", "clone", "-q", str(origine), str(copia)], check=True, capture_output=True)
    for nome, contenuto in (file or {"dato.json": "{}\n"}).items():
        (copia / nome).parent.mkdir(parents=True, exist_ok=True)
        (copia / nome).write_text(contenuto, encoding="utf-8")
    git(copia, "add", "-A")
    git(copia, "commit", "-q", "-m", "inizio")
    git(copia, "push", "-q", "-u", "origin", "HEAD:main")
    git(copia, "branch", "-M", "main")
    return origine, copia


def con_gh(gh):
    """Un `run` che manda git a git vero e `gh` a `gh(comando) -> (codice, stdout, stderr)`; ricorda i comandi."""
    visti = []

    def run(comando, **opzioni):
        visti.append(list(comando))
        if comando[0] == "gh":
            codice, out, err = gh(comando)
            return SimpleNamespace(returncode=codice, stdout=out, stderr=err)
        return subprocess.run(comando, **{**opzioni, "env": GIT_ENV})
    return run, visti


class TestRamoETesto(unittest.TestCase):
    def test_il_testo_della_pr_sta_fuori_dalla_copia_che_resta_pulita(self):
        with tempfile.TemporaryDirectory() as t:
            _, copia = repo_con_origine(t)
            run, _ = con_gh(lambda c: (0, "", ""))
            esito = pr_automatica.pubblica("f/x", "Titolo", "Corpo", [Path("dato.json")], "msg", Path(t) / "cache" / "pr", copia, run)
            self.assertFalse(esito["errore"])
            self.assertTrue((Path(t) / "cache" / "pr" / "pr.md").is_file())
            self.assertTrue((Path(t) / "cache" / "pr" / "pr-corpo.md").is_file())
            self.assertFalse((copia / "rapporti").exists())
            self.assertEqual(git(copia, "status", "--porcelain"), "")  # il giro dopo non trova una copia sporca

    def test_il_ramo_locale_di_un_giro_fallito_si_riparte_e_quello_online_no(self):
        with tempfile.TemporaryDirectory() as t:
            _, copia = repo_con_origine(t)
            run = subprocess.run
            self.assertTrue(pr_automatica.prepara_ramo("f/oggi", copia, run))
            (copia / "avanzo.txt").write_text("x", encoding="utf-8")
            git(copia, "add", "-A")
            git(copia, "commit", "-q", "-m", "giro fallito prima del push")
            git(copia, "switch", "-q", "--detach", "origin/main")  # come fa giro-con-pr.sh a ogni giro
            self.assertTrue(pr_automatica.prepara_ramo("f/oggi", copia, run))  # lo stesso nome non muore più
            self.assertFalse((copia / "avanzo.txt").exists())
            git(copia, "push", "-q", "-u", "origin", "f/oggi")
            git(copia, "switch", "-q", "--detach", "origin/main")
            self.assertFalse(pr_automatica.prepara_ramo("f/oggi", copia, run))  # online: il giro di oggi c'è già
            self.assertTrue(pr_automatica.prepara_ramo("f/domani", copia, run))

    def test_una_copia_sporca_non_parte(self):
        with tempfile.TemporaryDirectory() as t:
            _, copia = repo_con_origine(t)
            (copia / "a-mano.txt").write_text("x", encoding="utf-8")
            with self.assertRaises(pr_automatica.Errore):
                pr_automatica.prepara_ramo("f/x", copia, subprocess.run)

    def test_dopo_un_giro_fallito_la_copia_torna_pulita(self):
        with tempfile.TemporaryDirectory() as t:
            _, copia = repo_con_origine(t, {"dato.json": "{}\n", "altro.json": "{}\n"})
            (copia / "dato.json").write_text('{"cambiato": 1}\n', encoding="utf-8")
            (copia / "nuovo.md").write_text("x", encoding="utf-8")
            (copia / "altro.json").write_text('{"non": "mio"}\n', encoding="utf-8")
            pr_automatica.ripristina([Path("dato.json"), copia / "nuovo.md"], copia, subprocess.run)
            self.assertEqual((copia / "dato.json").read_text(encoding="utf-8"), "{}\n")
            self.assertFalse((copia / "nuovo.md").exists())
            self.assertEqual((copia / "altro.json").read_text(encoding="utf-8"), '{"non": "mio"}\n')  # solo i file indicati

    def test_gh_che_fallisce_e_un_errore_e_il_push_va_al_ramo_giusto(self):
        with tempfile.TemporaryDirectory() as t:
            origine, copia = repo_con_origine(t)
            git(copia, "switch", "-q", "-c", "f/oggi")
            (copia / "dato.json").write_text('{"nuovo": 1}\n', encoding="utf-8")
            run, visti = con_gh(lambda c: (1, "", "gh: token scaduto"))
            esito = pr_automatica.pubblica("f/oggi", "T", "C", [Path("dato.json")], "msg", Path(t) / "pr", copia, run, apri_pr=True)
            self.assertTrue(esito["errore"])
            self.assertIn("NON aperta", esito["nota"])
            self.assertIn("token scaduto", esito["nota"])
            self.assertIn(["git", "push", "-u", "origin", "f/oggi"], visti)
            self.assertEqual(git(origine, "rev-parse", "--verify", "refs/heads/f/oggi"), git(copia, "rev-parse", "HEAD"))
            self.assertNotEqual(git(origine, "rev-parse", "refs/heads/main"), git(copia, "rev-parse", "HEAD"))  # main resta dov'era
            crea = [c for c in visti if c[:3] == ["gh", "pr", "create"]][0]
            self.assertEqual((crea[crea.index("--head") + 1], crea[crea.index("--base") + 1]), ("f/oggi", "main"))

    def test_il_giro_dopo_apre_solo_la_pr_che_mancava(self):
        with tempfile.TemporaryDirectory() as t:
            risposte = {"list": (0, "", ""), "create": (0, "https://github.com/o/r/pull/9\n", "")}
            run, visti = con_gh(lambda c: risposte["list" if c[2] == "list" else "create"])
            esito = pr_automatica.riprendi("f/oggi", "T", Path(t), RADICE, run)
            self.assertEqual((esito["errore"], esito["pr"]), (False, "https://github.com/o/r/pull/9"))
            self.assertEqual([c[2] for c in visti], ["list", "create"])
            risposte["list"] = (0, "https://github.com/o/r/pull/8\n", "")
            visti.clear()
            esito = pr_automatica.riprendi("f/oggi", "T", Path(t), RADICE, run)
            self.assertEqual((esito["errore"], esito["pr"], [c[2] for c in visti]), (False, "https://github.com/o/r/pull/8", ["list"]))
            risposte["list"] = (1, "", "non autenticato")
            self.assertTrue(pr_automatica.riprendi("f/oggi", "T", Path(t), RADICE, run)["errore"])


def parametri_giro(tmp, **extra):
    return ["--cache", str(Path(tmp) / "cache"), "--out", str(Path(tmp) / "uscita"), *extra.pop("args", [])]


class TestGiroAppNuove(unittest.TestCase):
    RAPPORTO = {"giorno": "2026-12-09", "fonti_totali": 4, "fonti_fallite": 0, "letti_dalle_fonti": 10, "gia_in_catalogo": 0, "gia_valutati": 0,
                "valutati_oggi": 1, "ancora_da_valutare": 0, "proposte": 1, "scartati_perche": {}, "errori": []}

    def lancia(self, tmp, esegui, args=(), **patch):
        cards = Path(tmp) / "curated.json"
        cards.write_text("[]", encoding="utf-8")
        errori = io.StringIO()
        with mock.patch.object(nuove, "CARDS", cards), mock.patch.object(nuove, "esegui", esegui), \
                mock.patch("sys.stderr", errori), mock.patch("sys.stdout", io.StringIO()):
            for nome, valore in patch.items():
                setattr(nuove.pr_automatica, nome, valore)
            codice = nuove.main(parametri_giro(tmp, args=list(args)))
        return codice, errori.getvalue()

    def test_se_nessuna_fonte_risponde_non_e_un_giro_riuscito(self):
        rapporto = {**self.RAPPORTO, "fonti_fallite": 4, "proposte": 0, "errori": ["https://github.com/trending: OSError"]}
        with tempfile.TemporaryDirectory() as t:
            codice, errori = self.lancia(t, lambda *a, **k: ([], rapporto))
            self.assertEqual(codice, 1)
            self.assertIn("nessuna fonte ha risposto", errori)
            self.assertFalse((Path(t) / "uscita").exists())
            # Una fonte su quattro in errore, nessuna proposta: è «nessuna novità», uscita 0.
            codice, _ = self.lancia(t, lambda *a, **k: ([], {**rapporto, "fonti_fallite": 1}))
            self.assertEqual(codice, 0)

    def test_gh_che_fallisce_fa_uscire_1_e_la_copia_torna_pulita(self):
        proposta = {"id": "x", "name": "X", "repo": "https://github.com/o/x", "stars": 5000, "license": "MIT", "fonte": "trending",
                    "proposta": {"sistemi": {"windows/x64": {"asset": "x.exe"}}}}
        originali = (nuove.pr_automatica.prepara_ramo, nuove.pr_automatica.pubblica, nuove.pr_automatica.ripristina)
        try:
            with tempfile.TemporaryDirectory() as t:
                chiamate = []
                codice, errori = self.lancia(t, lambda *a, **k: ([proposta], self.RAPPORTO), args=["--apri-pr"],
                                             prepara_ramo=lambda nome: True,
                                             pubblica=lambda *a, **k: {"pr": None, "errore": True, "nota": "PR NON aperta"},
                                             ripristina=lambda file: chiamate.append(list(file)))
                self.assertEqual(codice, 1)
                self.assertIn("PR NON aperta", errori)
                codice, _ = self.lancia(t, lambda *a, **k: ([proposta], self.RAPPORTO), args=["--apri-pr"], prepara_ramo=lambda nome: True,
                                        pubblica=lambda *a, **k: {"pr": "https://github.com/o/r/pull/1", "errore": False, "nota": "PR aperta"})
                self.assertEqual(codice, 0)
                # Un errore dopo aver scritto i file: i file del giro si tolgono.
                def rompe(*a, **k):
                    raise pr_automatica.Errore("git push: rifiutato")
                codice, errori = self.lancia(t, lambda *a, **k: ([proposta], self.RAPPORTO), args=["--apri-pr"], prepara_ramo=lambda nome: True,
                                             pubblica=rompe, ripristina=lambda file: chiamate.append([Path(f).name for f in file]))
                self.assertEqual(codice, 1)
                self.assertEqual(len(chiamate[-1]), 2)
                self.assertTrue(all(n.startswith(datetime.now(timezone.utc).date().isoformat()) for n in chiamate[-1]))
        finally:
            nuove.pr_automatica.prepara_ramo, nuove.pr_automatica.pubblica, nuove.pr_automatica.ripristina = originali

    def test_il_ramo_di_oggi_gia_online_apre_solo_la_pr_che_manca(self):
        originali = (nuove.pr_automatica.prepara_ramo, nuove.pr_automatica.riprendi)
        try:
            with tempfile.TemporaryDirectory() as t:
                codice, _ = self.lancia(t, lambda *a, **k: self.fail("non deve rifare il giro"), args=["--apri-pr"], prepara_ramo=lambda nome: False,
                                        riprendi=lambda *a, **k: {"pr": "u", "errore": False, "nota": "già fatto oggi"})
                self.assertEqual(codice, 0)
                codice, _ = self.lancia(t, lambda *a, **k: self.fail("non deve rifare il giro"), args=["--apri-pr"], prepara_ramo=lambda nome: False,
                                        riprendi=lambda *a, **k: {"pr": None, "errore": True, "nota": "gh non risponde"})
                self.assertEqual(codice, 1)
        finally:
            nuove.pr_automatica.prepara_ramo, nuove.pr_automatica.riprendi = originali


class TestGiroMensile(unittest.TestCase):
    def lancia(self, giro, **patch):
        originali = {n: getattr(mensile.pr_automatica, n) for n in patch}
        try:
            for nome, valore in patch.items():
                setattr(mensile.pr_automatica, nome, valore)
            with tempfile.TemporaryDirectory() as t, mock.patch.object(mensile, "giro", giro), \
                    mock.patch("sys.stdout", io.StringIO()), mock.patch("sys.stderr", io.StringIO()):
                return mensile.main(["--cache", t, "--apri-pr"])
        finally:
            for nome, valore in originali.items():
                setattr(mensile.pr_automatica, nome, valore)

    def test_il_ramo_ha_la_data_intera_cosi_il_15_non_muore_sul_ramo_del_1(self):
        visti = []
        oggi = datetime.now(timezone.utc).date().isoformat()
        codice = self.lancia(lambda *a, **k: ({}, {}, []), prepara_ramo=lambda nome: visti.append(nome) or True,
                             pubblica=lambda *a, **k: {"pr": "u", "errore": False, "nota": "PR aperta"})
        self.assertEqual((codice, visti), (0, [f"f/controllo-automatico-{oggi}"]))
        self.assertRegex(visti[0], r"^f/controllo-automatico-\d{4}-\d{2}-\d{2}$")

    def test_gh_che_fallisce_o_un_passo_che_si_ferma_fanno_uscire_1_e_ripuliscono(self):
        pubblicato = {"pr": None, "errore": True, "nota": "PR NON aperta"}
        self.assertEqual(self.lancia(lambda *a, **k: ({}, {}, []), prepara_ramo=lambda n: True, pubblica=lambda *a, **k: pubblicato), 1)
        puliti = []

        def passo_rotto(*a, **k):
            raise mensile.Fermo("build: fallito")
        codice = self.lancia(passo_rotto, prepara_ramo=lambda n: True, ripristina=lambda file: puliti.append(list(file)))
        self.assertEqual((codice, puliti), (1, [mensile.FILE_DEL_CONTROLLO]))

    def test_se_il_ramo_di_oggi_e_gia_online_non_rifa_il_giro(self):
        def mai(*a, **k):
            self.fail("non deve rifare il giro")
        self.assertEqual(self.lancia(mai, prepara_ramo=lambda n: False, riprendi=lambda *a, **k: {"pr": "u", "errore": False, "nota": "ok"}), 0)
        self.assertEqual(self.lancia(mai, prepara_ramo=lambda n: False, riprendi=lambda *a, **k: {"pr": None, "errore": True, "nota": "no"}), 1)


class TestUnitaEWrapper(unittest.TestCase):
    def test_le_unita_non_partono_da_root_e_la_doc_dice_systemctl_user(self):
        for nome in ("shiftanything-app-nuove", "shiftanything-controllo-mensile"):
            servizio = (RADICE / "deploy" / f"{nome}.service").read_text(encoding="utf-8")
            self.assertIn("ConditionUser=!root", servizio)
            self.assertNotRegex(servizio, r"(?m)^User=")
            self.assertIn("6", servizio.split("RestartPreventExitStatus=")[1].splitlines()[0].split())
        doc = (RADICE / "docs" / "giri-automatici.md").read_text(encoding="utf-8")
        self.assertIn("systemctl --user enable --now", doc)
        self.assertNotIn("sudo systemctl", doc)
        self.assertIn('[ "$(id -u)" = 0 ]', (RADICE / "deploy" / "giro-con-pr.sh").read_text(encoding="utf-8"))

    def test_il_wrapper_propaga_l_uscita_e_lascia_la_copia_pulita(self):
        finto = "import os, sys\nprint('giro finto', sys.argv[1:])\nsys.exit(int(os.environ.get('FINTO_USCITA', '0')))\n"
        with tempfile.TemporaryDirectory() as t:
            _, copia = repo_con_origine(t, {"tools/app_nuove_trending.py": finto, "tools/controllo_automatico_mensile.py": finto})
            ambiente = {**os.environ, "SHIFT_COPIA_AUTOMATICA": str(copia), "SHIFT_CACHE_AUTOMATICA": str(Path(t) / "cache")}
            wrapper = str(RADICE / "deploy" / "giro-con-pr.sh")

            def giro(nome, uscita="0", extra=()):
                return subprocess.run([wrapper, nome, *extra], env={**ambiente, "FINTO_USCITA": uscita}, capture_output=True, text=True, check=False)
            for nome in ("app-nuove", "controllo-mensile"):
                self.assertEqual(giro(nome).returncode, 0, nome)
                self.assertEqual(giro(nome, "1").returncode, 1, nome)  # un giro che si ferma non diventa un successo
            self.assertIn("--apri-pr", giro("app-nuove").stdout)
            self.assertNotIn("--apri-pr", giro("app-nuove", extra=["--senza-pr"]).stdout)
            self.assertEqual(git(copia, "status", "--porcelain"), "")
            # Una copia con una modifica a mano si ferma con 5 (e dice quale).
            (copia / "a-mano.txt").write_text("x", encoding="utf-8")
            self.assertEqual(giro("app-nuove").returncode, 5)
            (copia / "a-mano.txt").unlink()
            self.assertEqual(giro("boh").returncode, 64)


if __name__ == "__main__":
    unittest.main()
