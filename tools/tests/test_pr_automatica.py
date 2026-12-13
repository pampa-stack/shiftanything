"""PR automatica dei giri (#208): ramo, commit, push, `gh`, e i due giri che la usano. Git vero in cartelle temporanee, `gh` finto."""
import io
import json
import os
import signal
import shutil
import subprocess
import sys
import tempfile
import time
import unittest
from datetime import datetime, timezone
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import isola_git  # noqa: E402,F401  (git isolato dalla configurazione dell'utente, #144)
import app_nuove_trending as nuove
import controllo_automatico_mensile as mensile
import pr_automatica

RADICE = Path(__file__).resolve().parents[2]
SUBPROCESS_VERO = subprocess.run  # i test sostituiscono subprocess.run: i comandi veri di git passano da qui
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
        return SUBPROCESS_VERO(comando, **{**opzioni, "env": GIT_ENV})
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


FILE_CONTROLLO = mensile.FILE_DEL_CONTROLLO


class Copia:
    """Una copia pulita vera (origine bare + clone) con i file del controllo, in cui `pr_automatica.ROOT` punta: i giri girano qui, non nel repo vero."""

    def __init__(self, tmp):
        self.tmp = Path(tmp)
        file = {f: json.dumps({"file": f}) + "\n" for f in FILE_CONTROLLO}
        file["crates/core/curated.json"] = "[]\n"
        self.origine, self.copia = repo_con_origine(tmp, file)
        self.cache = self.tmp / "cache"
        self.patch = mock.patch.object(pr_automatica, "ROOT", self.copia)

    def __enter__(self):
        self.patch.start()
        return self

    def __exit__(self, *a):
        self.patch.stop()

    def stato(self):
        return git(self.copia, "status", "--porcelain")


PROPOSTA = {"id": "x", "name": "X", "repo": "https://github.com/o/x", "stars": 5000, "license": "MIT", "fonte": "trending",
            "proposta": {"sistemi": {"windows/x64": {"asset": "x.exe"}}}}
RAPPORTO = {"giorno": "2026-12-09", "fonti_totali": 4, "fonti_fallite": 0, "letti_dalle_fonti": 10, "gia_in_catalogo": 0, "gia_valutati": 0,
            "valutati_oggi": 1, "ancora_da_valutare": 0, "proposte": 1, "scartati_perche": {}, "errori": []}


def giro_app_nuove(c, *args, esegui=None):
    out = io.StringIO()
    with mock.patch.object(nuove, "CARDS", c.copia / "crates/core/curated.json"), mock.patch.object(nuove, "USCITA", c.copia / "docs/proposte/app-nuove"), \
            mock.patch.object(nuove, "esegui", esegui or (lambda *a, **k: ([PROPOSTA], RAPPORTO))), mock.patch("sys.stderr", out), mock.patch("sys.stdout", io.StringIO()):
        codice = nuove.main(["--cache", str(c.cache), *args])
    return codice, out.getvalue()


def giro_mensile(c, giro, *args, mac=True):
    out = io.StringIO()
    with mock.patch.object(mensile, "giro", giro), mock.patch.object(mensile.platform, "system", return_value="Darwin" if mac else "Linux"), \
            mock.patch("sys.stderr", out), mock.patch("sys.stdout", io.StringIO()):
        codice = mensile.main(["--cache", str(c.cache), *args])
    return codice, out.getvalue()


def manda_sigterm():
    """SIGTERM a se stessi, ma solo se il giro ha installato il suo gestore: senza, il segnale ucciderebbe il test runner e il test non direbbe niente."""
    if not callable(signal.getsignal(signal.SIGTERM)):
        raise AssertionError("il giro non ha installato il gestore di SIGTERM")
    os.kill(os.getpid(), signal.SIGTERM)


def giro_che_modifica(copia, *, segnale=False):
    """Un `giro` finto che fa quello che fa il vero: riscrive i file del controllo nella copia (e, se si vuole, riceve SIGTERM a metà)."""
    def giro(*a, **k):
        for f in FILE_CONTROLLO:
            (Path(copia) / f).write_text(json.dumps({"file": f, "rinnovato": True}) + "\n", encoding="utf-8")
        if segnale:
            manda_sigterm()
            raise AssertionError("il SIGTERM doveva interrompere il giro")
        return {"macos/arm64": {"dopo": 1}}, {"macos/arm64": {"dopo": 2}}, []
    return giro


class TestGiriAllaProva(unittest.TestCase):
    def test_senza_pr_la_copia_resta_pulita_e_il_risultato_sta_nella_cache(self):
        with tempfile.TemporaryDirectory() as t, Copia(t) as c:
            codice, errori = giro_app_nuove(c)
            self.assertEqual((codice, c.stato()), (0, ""), errori)
            self.assertEqual(len(list((c.cache / "proposte").glob("*.json"))), 1)
            self.assertFalse((c.copia / "docs" / "proposte").exists())
            codice, errori = giro_mensile(c, giro_che_modifica(c.copia), mac=False)
            self.assertEqual((codice, c.stato()), (0, ""), errori)
            self.assertIn('"rinnovato": true', (c.cache / "risultato" / FILE_CONTROLLO[0]).read_text(encoding="utf-8"))
            # Il giorno dopo la copia è pulita: il wrapper non esce 5.
            self.assertEqual(giro_app_nuove(c)[0], 0)

    def test_un_commit_che_fallisce_non_lascia_file_nuovi_nell_indice(self):
        with tempfile.TemporaryDirectory() as t, Copia(t) as c:
            hook = c.copia / ".git" / "hooks" / "pre-commit"
            hook.parent.mkdir(exist_ok=True)
            hook.write_text("#!/bin/sh\necho 'hook: no' >&2\nexit 1\n", encoding="utf-8")
            os.chmod(hook, 0o755)
            codice, errori = giro_app_nuove(c, "--apri-pr")
            self.assertEqual(codice, 1)
            self.assertIn("RIFIUTATO", errori)
            self.assertEqual(c.stato(), "")  # niente `A` nell'indice, niente file nuovo
            self.assertEqual([p for p in (c.copia / "docs").rglob("*") if p.is_file() and "proposte" in p.parts], [])  # nessun file del giorno (una cartella vuota non sporca git)
            # Il retry (senza l'hook) parte e arriva in fondo.
            hook.unlink()
            run, _ = con_gh(lambda cmd: (0, "https://github.com/o/r/pull/1\n", ""))
            with mock.patch.object(pr_automatica.subprocess, "run", run):
                codice, errori = giro_app_nuove(c, "--apri-pr")
            self.assertEqual((codice, c.stato()), (0, ""), errori)

    def test_sigterm_di_systemd_riporta_i_file_com_erano(self):
        with tempfile.TemporaryDirectory() as t, Copia(t) as c:
            codice, errori = giro_mensile(c, giro_che_modifica(c.copia, segnale=True), "--apri-pr")
            self.assertEqual(codice, 1)
            self.assertIn("SIGTERM", errori)
            self.assertEqual(c.stato(), "")
            self.assertEqual(json.loads((c.copia / FILE_CONTROLLO[0]).read_text(encoding="utf-8")), {"file": FILE_CONTROLLO[0]})
            # Lo stesso per il giornaliero: i file del giorno, già scritti, spariscono.
            def interrotto(*a, **k):
                manda_sigterm()
                raise AssertionError("il SIGTERM doveva interrompere il giro")
            codice, errori = giro_app_nuove(c, "--apri-pr", esegui=interrotto)
            self.assertEqual((codice, c.stato()), (1, ""))
            # E il gestore del segnale è tornato quello di prima.
            self.assertEqual(signal.getsignal(signal.SIGTERM), signal.SIG_DFL)

    def test_una_copia_gia_modificata_si_ferma_senza_toccare_niente(self):
        with tempfile.TemporaryDirectory() as t, Copia(t) as c:
            lavoro = c.copia / FILE_CONTROLLO[1]
            lavoro.write_text('{"lavoro": "non committato di una persona"}\n', encoding="utf-8")
            (c.copia / "docs").mkdir(exist_ok=True)
            (c.copia / "docs" / "appunti.md").write_text("miei", encoding="utf-8")
            chiamate = []
            for apri in ([], ["--apri-pr"]):
                codice, errori = giro_mensile(c, lambda *a, **k: chiamate.append("giro"), *apri)
                self.assertEqual(codice, 1, apri)
                self.assertIn("modifiche non salvate", errori)
                codice, errori = giro_app_nuove(c, *apri, esegui=lambda *a, **k: chiamate.append("esegui") or ([], RAPPORTO))
                self.assertEqual(codice, 1, apri)
            self.assertEqual(chiamate, [])  # il giro non è nemmeno partito
            self.assertEqual(lavoro.read_text(encoding="utf-8"), '{"lavoro": "non committato di una persona"}\n')
            self.assertEqual((c.copia / "docs" / "appunti.md").read_text(encoding="utf-8"), "miei")

    def test_il_rinnovo_con_pr_non_gira_da_una_macchina_senza_mac(self):
        with tempfile.TemporaryDirectory() as t, Copia(t) as c:
            chiamate = []
            codice, errori = giro_mensile(c, lambda *a, **k: chiamate.append("giro"), "--apri-pr", mac=False)
            self.assertEqual((codice, chiamate), (1, []))
            self.assertIn("gira su un Mac", errori)
            self.assertEqual(c.stato(), "")
            # Senza PR si prova ovunque; con --consenti-senza-mac si forza.
            self.assertEqual(giro_mensile(c, giro_che_modifica(c.copia), mac=False)[0], 0)
            run, _ = con_gh(lambda cmd: (0, "https://github.com/o/r/pull/2\n", ""))
            with mock.patch.object(pr_automatica.subprocess, "run", run):
                codice, errori = giro_mensile(c, giro_che_modifica(c.copia), "--apri-pr", "--consenti-senza-mac", mac=False)
            self.assertEqual(codice, 0, errori)

    def test_gh_che_fallisce_o_il_ramo_di_oggi_gia_online(self):
        with tempfile.TemporaryDirectory() as t, Copia(t) as c:
            run, visti = con_gh(lambda cmd: (1, "", "token scaduto") if cmd[2] == "create" else (0, "", ""))
            with mock.patch.object(pr_automatica.subprocess, "run", run):
                codice, errori = giro_app_nuove(c, "--apri-pr")
            self.assertEqual(codice, 1)
            self.assertIn("NON aperta", errori)
            self.assertEqual(c.stato(), "")
            # Il giro dopo (stesso giorno): il ramo è online, niente PR → si apre solo la PR, con il testo di prima (i conteggi).
            git(c.copia, "switch", "-q", "--detach", "origin/main")
            corpi = []

            def gh(cmd):
                if cmd[2] == "create":
                    corpi.append(Path(cmd[cmd.index("--body-file") + 1]).read_text(encoding="utf-8"))
                    return 0, "https://github.com/o/r/pull/3\n", ""
                return 0, "", ""
            run, visti = con_gh(gh)
            with mock.patch.object(pr_automatica.subprocess, "run", run):
                codice, _ = giro_app_nuove(c, "--apri-pr", esegui=lambda *a, **k: self.fail("non deve rifare il giro"))
            self.assertEqual(codice, 0)
            self.assertIn("App nuove", corpi[0])  # il testo vero con il rapporto, non la frase generica
            self.assertNotIn("era già online", corpi[0])
            lista = [c_ for c_ in visti if c_[:3] == ["gh", "pr", "list"]][0]
            filtro = lista[lista.index("--jq") + 1]
            self.assertIn("OPEN", filtro)
            self.assertIn("MERGED", filtro)
            self.assertNotIn("CLOSED", filtro)  # una PR chiusa senza unire non vale «già fatto»

    def test_gh_senza_indirizzo_in_uscita_non_fa_cadere_il_giro(self):
        with tempfile.TemporaryDirectory() as t:
            _, copia = repo_con_origine(t)
            git(copia, "switch", "-q", "-c", "f/x")
            (copia / "dato.json").write_text('{"n": 1}\n', encoding="utf-8")
            run, _ = con_gh(lambda cmd: (0, "\n", ""))
            esito = pr_automatica.pubblica("f/x", "T", "C", [Path("dato.json")], "m", Path(t) / "pr", copia, run, apri_pr=True)
            self.assertEqual((esito["errore"], esito["pr"]), (False, None))

    def test_se_nessuna_fonte_risponde_il_giornaliero_esce_1_con_il_vero_esegui(self):
        with tempfile.TemporaryDirectory() as t, Copia(t) as c:
            def giu(url):
                raise OSError("rete giù")
            out = io.StringIO()
            with mock.patch.object(nuove, "CARDS", c.copia / "crates/core/curated.json"), mock.patch.object(nuove, "scarica", giu), \
                    mock.patch("sys.stderr", out), mock.patch("sys.stdout", io.StringIO()):
                codice = nuove.main(["--cache", str(c.cache)])
            self.assertEqual(codice, 1)
            self.assertIn("nessuna fonte ha risposto", out.getvalue())
            self.assertEqual(c.stato(), "")
            # Una fonte che risponde (anche vuota) non è «giù»: esce 0.
            def poche(url):
                if "trending" in url:
                    return "", url
                raise OSError("giù")
            with mock.patch.object(nuove, "CARDS", c.copia / "crates/core/curated.json"), mock.patch.object(nuove, "scarica", poche), \
                    mock.patch("sys.stderr", io.StringIO()), mock.patch("sys.stdout", io.StringIO()):
                self.assertEqual(nuove.main(["--cache", str(c.cache)]), 0)


STRUMENTI_DI_SISTEMA = ("bash", "env", "id", "dirname", "git", "python3", "mkdir", "cat", "rm", "kill", "sleep", "uname", "sed", "tr", "ps", "ln", "readlink")


def bin_controllato(cartella, senza=()):
    """Una cartella che è TUTTO il PATH del wrapper: gli strumenti di sistema che servono (senza flock: su macOS non c'è) e uno stub per gh e cargo.
    `senza` toglie degli strumenti: il test li vede mancare davvero, senza dipendere da cosa ha installato la macchina."""
    cartella.mkdir(parents=True)
    for nome in STRUMENTI_DI_SISTEMA:
        trovato = shutil.which(nome)
        if trovato and nome not in senza:
            (cartella / nome).symlink_to(trovato)
    for nome in ("gh", "cargo"):
        if nome not in senza:
            (cartella / nome).write_text("#!/bin/sh\nexit 0\n", encoding="utf-8")
            (cartella / nome).chmod(0o755)
    return cartella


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
            bin_dir = bin_controllato(Path(t) / "bin")
            ambiente = {"PATH": str(bin_dir), "HOME": str(Path(t) / "casa"), "SHIFT_PATH_EXTRA": "", "SHIFT_COPIA_AUTOMATICA": str(copia),
                        "SHIFT_CACHE_AUTOMATICA": str(Path(t) / "cache")}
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
            (copia / "tools" / "app_nuove_trending.py").write_text("# a mano\n", encoding="utf-8")
            self.assertEqual(giro("app-nuove").returncode, 5)
            git(copia, "checkout", "--", "tools/app_nuove_trending.py")
            self.assertEqual(giro("boh").returncode, 64)

    def test_se_manca_uno_strumento_il_wrapper_esce_7_e_lo_nomina(self):
        with tempfile.TemporaryDirectory() as t:
            _, copia = repo_con_origine(t, {"tools/app_nuove_trending.py": "pass\n", "tools/controllo_automatico_mensile.py": "pass\n"})
            for n, (nome_giro, mancante) in enumerate([("app-nuove", "gh"), ("app-nuove", "git"), ("app-nuove", "python3"),
                                                        ("controllo-mensile", "cargo"), ("controllo-mensile", "gh")]):
                bin_dir = bin_controllato(Path(t) / f"bin{n}", senza=(mancante,))
                giro = subprocess.run([str(bin_dir / "bash"), str(RADICE / "deploy" / "giro-con-pr.sh"), nome_giro],
                                      env={"PATH": str(bin_dir), "HOME": str(Path(t) / "casa"), "SHIFT_PATH_EXTRA": "", "SHIFT_COPIA_AUTOMATICA": str(copia),
                                           "SHIFT_CACHE_AUTOMATICA": str(Path(t) / "cache")}, capture_output=True, text=True, check=False)
                self.assertEqual(giro.returncode, 7, (nome_giro, mancante, giro.stderr))
                self.assertIn(mancante, giro.stderr.split("Mancano questi strumenti")[1].split(".")[0])
            # Il rinnovo mensile vuole cargo, il giro delle app nuove no.
            bin_dir = bin_controllato(Path(t) / "bin-senza-cargo", senza=("cargo",))
            giro = subprocess.run([str(bin_dir / "bash"), str(RADICE / "deploy" / "giro-con-pr.sh"), "app-nuove"],
                                  env={"PATH": str(bin_dir), "HOME": str(Path(t) / "casa"), "SHIFT_PATH_EXTRA": "", "SHIFT_COPIA_AUTOMATICA": str(copia),
                                       "SHIFT_CACHE_AUTOMATICA": str(Path(t) / "cache")}, capture_output=True, text=True, check=False)
            self.assertEqual(giro.returncode, 0, giro.stderr)

    def test_il_lucchetto_non_usa_flock_tiene_fuori_il_secondo_giro_e_si_riprende_se_il_primo_e_morto(self):
        finto = "import os, sys, time\nif os.environ.get('FINTO_ATTENDI'):\n    open(os.environ['FINTO_ATTENDI'], 'w').close()\n    time.sleep(30)\n"
        with tempfile.TemporaryDirectory() as t:
            _, copia = repo_con_origine(t, {"tools/app_nuove_trending.py": finto, "tools/controllo_automatico_mensile.py": finto})
            bin_dir = bin_controllato(Path(t) / "bin")
            self.assertFalse((bin_dir / "flock").exists())
            ambiente = {"PATH": str(bin_dir), "HOME": str(Path(t) / "casa"), "SHIFT_PATH_EXTRA": "", "SHIFT_COPIA_AUTOMATICA": str(copia),
                        "SHIFT_CACHE_AUTOMATICA": str(Path(t) / "cache")}
            wrapper = [str(bin_dir / "bash"), str(RADICE / "deploy" / "giro-con-pr.sh"), "app-nuove"]
            avviato = Path(t) / "avviato"
            primo = subprocess.Popen(wrapper, env={**ambiente, "FINTO_ATTENDI": str(avviato)}, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                                       start_new_session=True)
            try:
                for _ in range(100):
                    if avviato.exists():
                        break
                    time.sleep(0.1)
                self.assertTrue(avviato.exists(), "il primo giro non è partito")
                secondo = subprocess.run(wrapper, env=ambiente, capture_output=True, text=True, check=False)
                self.assertEqual(secondo.returncode, 3, secondo.stderr)
            finally:
                os.killpg(primo.pid, signal.SIGTERM)  # come systemd: il wrapper e il suo giro
                primo.wait(timeout=20)
            # Il primo è finito: il lucchetto non resta, e un giro dopo parte.
            self.assertEqual(subprocess.run(wrapper, env=ambiente, capture_output=True, text=True, check=False).returncode, 0)
            # Un lucchetto rimasto da un giro morto male (pid che non esiste) si riprende.
            lucchetto = Path(git(copia, "rev-parse", "--absolute-git-dir")) / "giro-automatico.lock"
            lucchetto.symlink_to("999999999|Mon Jan  1 00:00:00 2001")
            self.assertEqual(subprocess.run(wrapper, env=ambiente, capture_output=True, text=True, check=False).returncode, 0)
            self.assertFalse(lucchetto.is_symlink())

    def test_un_pid_riusato_dopo_un_riavvio_non_tiene_il_lucchetto(self):
        with tempfile.TemporaryDirectory() as t:
            _, copia = repo_con_origine(t, {"tools/app_nuove_trending.py": "pass\n", "tools/controllo_automatico_mensile.py": "pass\n"})
            bin_dir = bin_controllato(Path(t) / "bin")
            ambiente = {"PATH": str(bin_dir), "HOME": str(Path(t) / "casa"), "SHIFT_PATH_EXTRA": "", "SHIFT_COPIA_AUTOMATICA": str(copia),
                        "SHIFT_CACHE_AUTOMATICA": str(Path(t) / "cache")}
            lucchetto = Path(git(copia, "rev-parse", "--absolute-git-dir")) / "giro-automatico.lock"
            # Il pid del lucchetto è di un processo VIVO (questo), ma partito a un'ora diversa da quella scritta: è un altro processo, non il giro.
            lucchetto.symlink_to(f"{os.getpid()}|Mon Jan  1 00:00:00 2001")
            giro = subprocess.run([str(bin_dir / "bash"), str(RADICE / "deploy" / "giro-con-pr.sh"), "app-nuove"], env=ambiente,
                                  capture_output=True, text=True, check=False)
            self.assertEqual(giro.returncode, 0, giro.stderr)

    def test_identita_non_disponibile_non_ruba_un_lucchetto_vivo(self):
        with tempfile.TemporaryDirectory() as t:
            _, copia = repo_con_origine(t, {"tools/app_nuove_trending.py": "pass\n"})
            bin_dir = bin_controllato(Path(t) / "bin")
            ps = bin_dir / "ps"
            ps.unlink()
            ps.write_text(f"#!/bin/sh\nif [ \"$4\" = {os.getpid()} ]; then exit 0; fi\nexec {shutil.which('ps')} \"$@\"\n", encoding="utf-8")
            ps.chmod(0o755)
            lock = Path(git(copia, "rev-parse", "--absolute-git-dir")) / "giro-automatico.lock"
            lock.symlink_to(f"{os.getpid()}|Mon Jan  1 00:00:00 2001")
            env = {"PATH": str(bin_dir), "HOME": t, "SHIFT_PATH_EXTRA": "", "SHIFT_COPIA_AUTOMATICA": str(copia)}
            result = subprocess.run([str(bin_dir / "bash"), str(RADICE / "deploy" / "giro-con-pr.sh"), "app-nuove"], env=env, capture_output=True, text=True, check=False)
            self.assertEqual(result.returncode, 3, result.stderr)
            self.assertTrue(lock.is_symlink())

    def test_uscita_non_cancella_un_lucchetto_sostituito(self):
        finto = "import os\nfrom pathlib import Path\np = Path(os.environ['LOCK'])\np.unlink()\np.symlink_to('altro|proprietario')\n"
        with tempfile.TemporaryDirectory() as t:
            _, copia = repo_con_origine(t, {"tools/app_nuove_trending.py": finto})
            bin_dir = bin_controllato(Path(t) / "bin")
            lock = Path(git(copia, "rev-parse", "--absolute-git-dir")) / "giro-automatico.lock"
            env = {"PATH": str(bin_dir), "HOME": t, "SHIFT_PATH_EXTRA": "", "SHIFT_COPIA_AUTOMATICA": str(copia), "LOCK": str(lock)}
            result = subprocess.run([str(bin_dir / "bash"), str(RADICE / "deploy" / "giro-con-pr.sh"), "app-nuove"], env=env, capture_output=True, text=True, check=False)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(os.readlink(lock), "altro|proprietario")

    def test_otto_giri_che_partono_insieme_ne_passa_uno(self):
        finto = "import time\ntime.sleep(3)\n"
        with tempfile.TemporaryDirectory() as t:
            _, copia = repo_con_origine(t, {"tools/app_nuove_trending.py": finto, "tools/controllo_automatico_mensile.py": finto})
            bin_dir = bin_controllato(Path(t) / "bin")
            ambiente = {"PATH": str(bin_dir), "HOME": str(Path(t) / "casa"), "SHIFT_PATH_EXTRA": "", "SHIFT_COPIA_AUTOMATICA": str(copia),
                        "SHIFT_CACHE_AUTOMATICA": str(Path(t) / "cache")}
            wrapper = [str(bin_dir / "bash"), str(RADICE / "deploy" / "giro-con-pr.sh"), "app-nuove"]
            processi = [subprocess.Popen(wrapper, env=ambiente, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL) for _ in range(8)]
            codici = sorted(p.wait(timeout=60) for p in processi)
            self.assertEqual(codici, [0] + [3] * 7)

    def test_il_path_aggiunto_dal_wrapper_serve_davvero(self):
        with tempfile.TemporaryDirectory() as t:
            _, copia = repo_con_origine(t, {"tools/app_nuove_trending.py": "pass\n", "tools/controllo_automatico_mensile.py": "pass\n"})
            bin_dir = bin_controllato(Path(t) / "bin", senza=("gh", "cargo"))  # il PATH di launchd: né gh né cargo
            extra = Path(t) / "brew"
            extra.mkdir()
            for nome in ("gh", "cargo"):
                (extra / nome).write_text("#!/bin/sh\nexit 0\n", encoding="utf-8")
                (extra / nome).chmod(0o755)
            base = {"PATH": str(bin_dir), "HOME": str(Path(t) / "casa"), "SHIFT_COPIA_AUTOMATICA": str(copia), "SHIFT_CACHE_AUTOMATICA": str(Path(t) / "cache")}
            wrapper = [str(bin_dir / "bash"), str(RADICE / "deploy" / "giro-con-pr.sh"), "controllo-mensile"]
            senza = subprocess.run(wrapper, env={**base, "SHIFT_PATH_EXTRA": ""}, capture_output=True, text=True, check=False)
            self.assertEqual(senza.returncode, 7, senza.stderr)
            con = subprocess.run(wrapper, env={**base, "SHIFT_PATH_EXTRA": str(extra)}, capture_output=True, text=True, check=False)
            self.assertEqual(con.returncode, 0, con.stderr)  # senza l'`export PATH` del wrapper questo resta 7
            # Il valore predefinito (nessuna variabile) è quello di Homebrew e di cargo, che il plist ripete.
            testo = (RADICE / "deploy" / "giro-con-pr.sh").read_text(encoding="utf-8")
            for cartella in ("$HOME/.cargo/bin", "/opt/homebrew/bin", "/usr/local/bin"):
                self.assertIn(cartella, testo.split("SHIFT_PATH_EXTRA-")[1].split("}")[0])

    def test_il_plist_ha_un_path(self):
        plist = (RADICE / "deploy" / "it.promptica.shiftanything-controllo-mensile.plist").read_text(encoding="utf-8")
        self.assertRegex(plist, r"<key>PATH</key><string>[^<]*/opt/homebrew/bin[^<]*</string>")


if __name__ == "__main__":
    unittest.main()
