"""Ramo, commit, push e PR per gli script che girano da soli (timer): app nuove (#208) e controllo automatico mensile.

Il testo della PR si scrive in una cartella data da chi chiama (la cache dello script), MAI dentro la copia del repo: una copia con
un file in più non è pulita e il giro dopo si fermerebbe. La PR la apre `gh pr create` solo con `--apri-pr`. Se `gh` fallisce
(login scaduto, hook che lo blocca come su VPS1) l'esito è un errore: lo script esce con 1 e systemd lo vede; il ramo resta pushato
e un giro dopo, con lo stesso nome, apre solo la PR che manca. Il nome del ramo ha la data completa (un giro al giorno al massimo);
se il ramo esiste già online il giro non rifà niente. Nessun merge: la PR resta aperta per una persona. Niente token nuovi: usa il
login di `gh` già presente sulla macchina.
"""

import os
import signal
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def _gh():
    """Il comando `gh`, sostituibile nei test come negli script (SHIFT_GH)."""
    return os.environ.get("SHIFT_GH", "gh")


class Errore(RuntimeError):
    pass


def git(argomenti, radice=None, run=None):
    radice = Path(radice) if radice else Path(ROOT)
    run = run or subprocess.run
    risultato = run(["git", *argomenti], cwd=radice, capture_output=True, text=True, check=False)
    if risultato.returncode:
        raise Errore(f"git {' '.join(argomenti[:2])}: {(risultato.stderr or risultato.stdout).strip()[-300:]}")
    return risultato.stdout.strip()


def ramo_online(nome, radice=None, run=None):
    radice = Path(radice) if radice else Path(ROOT)
    run = run or subprocess.run
    return bool(git(["ls-remote", "--heads", "origin", nome], radice, run))


def prepara_ramo(nome, radice=None, run=None, base="origin/main"):
    """True: ramo nuovo da origin/main, pronto. False: il ramo esiste già online (un giro di oggi c'è già stato).

    Solo da una cartella pulita: lo script non mescola il suo lavoro con quello di altri. Un ramo locale con lo stesso nome (un giro
    fallito prima del push) si riparte da zero con `switch -C`."""
    radice = Path(radice) if radice else Path(ROOT)
    run = run or subprocess.run
    if git(["status", "--porcelain"], radice, run):
        raise Errore("la cartella ha modifiche non salvate: lo script gira da una copia pulita")
    git(["fetch", "origin", "main"], radice, run)
    if ramo_online(nome, radice, run):
        return False
    git(["switch", "-C", nome, base], radice, run)
    return True


def verifica_pulita(radice=None, run=None):
    """Una copia con modifiche non si tocca: lo script si ferma prima di fare qualunque cosa, e non ripristina niente."""
    radice = Path(radice) if radice else Path(ROOT)
    run = run or subprocess.run
    if git(["status", "--porcelain"], radice, run):
        raise Errore("la cartella ha modifiche non salvate: lo script gira da una copia pulita")


def ripristina(file, radice=None, run=None):
    """Dopo un giro fallito la copia torna com'era in HEAD: i file che c'erano tornano com'erano (indice e cartella), quelli nuovi del
    giro si tolgono (anche dall'indice, se un `git add` era già partito). Solo i `file` indicati; chiamarla solo se la copia era pulita."""
    radice = Path(radice) if radice else Path(ROOT)
    run = run or subprocess.run
    for percorso in file:
        percorso = Path(percorso)
        assoluto = percorso if percorso.is_absolute() else Path(radice) / percorso
        in_head = run(["git", "cat-file", "-e", f"HEAD:{assoluto.relative_to(radice).as_posix() if assoluto.is_relative_to(radice) else percorso.as_posix()}"],
                      cwd=radice, capture_output=True, text=True, check=False)
        if in_head.returncode == 0:
            git(["checkout", "HEAD", "--", str(percorso)], radice, run)
        else:
            run(["git", "rm", "--cached", "-q", "--ignore-unmatch", "--", str(percorso)], cwd=radice, capture_output=True, text=True, check=False)
            assoluto.unlink(missing_ok=True)


class Interrotto(Exception):
    """systemd ha mandato SIGTERM (il tempo massimo è scaduto) o qualcuno ha premuto Ctrl-C."""


class Guardia:
    """Attorno a un giro che sporca la copia: se il giro non arriva in fondo (errore, SIGTERM, Ctrl-C) la copia torna pulita.

        with Guardia(radice) as guardia:
            verifica_pulita(...)        # prima: se è sporca, niente da ripristinare e niente viene toccato
            guardia.attiva(lambda: file) # da qui in poi, se il giro fallisce, i `file` tornano com'erano
            ...
            guardia.finito()             # il giro è riuscito: niente da ripristinare

    systemd ferma un servizio che sfora `TimeoutStartSec` con SIGTERM: qui diventa `Interrotto` e il `finally` gira."""

    SEGNALI = ("SIGTERM", "SIGINT", "SIGHUP")

    def __init__(self, radice=None, run=None):
        radice = Path(radice) if radice else Path(ROOT)
        run = run or subprocess.run
        self.radice, self.run, self.elenco, self.riuscito, self.vecchi = radice, run, None, False, {}

    def attiva(self, elenco):
        self.elenco = elenco

    def finito(self):
        self.riuscito = True

    def __enter__(self):
        def gestore(numero, _frame):
            raise Interrotto(f"segnale {signal.Signals(numero).name}")
        for nome in self.SEGNALI:
            numero = getattr(signal, nome, None)
            if numero is not None:
                try:
                    self.vecchi[numero] = signal.signal(numero, gestore)
                except ValueError:  # non nel thread principale: nessun gestore
                    pass
        return self

    def __exit__(self, tipo, valore, traccia):
        try:
            if not self.riuscito and self.elenco is not None:
                ripristina(self.elenco(), self.radice, self.run)
        finally:
            for numero, vecchio in self.vecchi.items():
                signal.signal(numero, vecchio)
        return False


def scrivi_testo_pr(titolo, corpo, cartella):
    cartella = Path(cartella)
    cartella.mkdir(parents=True, exist_ok=True)
    (cartella / "pr.md").write_text(f"# Titolo\n{titolo}\n\n# Corpo\n{corpo}\n", encoding="utf-8")
    (cartella / "pr-corpo.md").write_text(corpo + "\n", encoding="utf-8")  # solo il corpo, per `gh pr create --body-file`


def _crea_pr(ramo, titolo, cartella, radice, run, base, repo=None):
    radice = Path(radice) if radice else Path(ROOT)
    run = run or subprocess.run
    comando = [_gh(), "pr", "create"]
    if repo:
        comando += ["--repo", repo]
    comando += ["--base", base, "--head", ramo, "--title", titolo, "--body-file",
                str(Path(cartella) / "pr-corpo.md")]
    risultato = run(comando, cwd=radice, capture_output=True, text=True, check=False)
    if risultato.returncode:
        return {"pr": None, "errore": True,
                "nota": f"ramo {ramo} pushato, PR NON aperta ({(risultato.stderr or risultato.stdout).strip()[-200:]}); "
                        f"il testo è in {Path(cartella) / 'pr.md'}: al prossimo giro si apre solo la PR"}
    righe = [r for r in risultato.stdout.splitlines() if r.strip()]
    return {"pr": righe[-1].strip() if righe else None, "errore": False, "nota": "PR aperta" if righe else "PR aperta (gh non ha scritto l'indirizzo)"}


def pubblica(ramo, titolo, corpo, file, messaggio, cartella_testo, radice=None, run=None, apri_pr=False, base="main",
            repo=None):
    """Commit dei `file`, push del ramo e, con `apri_pr`, la PR. Torna `{"pr": url|None, "errore": bool, "nota": str}`.

    Senza `apri_pr` non tocca la copia: i file del giro stanno già in una cartella fuori dalla copia (chi chiama li ha scritti lì)."""
    radice = Path(radice) if radice else Path(ROOT)
    run = run or subprocess.run
    scrivi_testo_pr(titolo, corpo, cartella_testo)
    (Path(cartella_testo) / "ramo.txt").write_text(ramo + "\n", encoding="utf-8")  # il retry riusa questo testo (con i conteggi), non ne scrive uno generico
    if not apri_pr:
        return {"pr": None, "errore": False, "nota": f"senza --apri-pr: testo in {Path(cartella_testo) / 'pr.md'}, niente commit"}
    git(["add", "--", *[str(f) for f in file]], radice, run)
    if not git(["diff", "--cached", "--name-only"], radice, run):
        return {"pr": None, "errore": False, "nota": "nessun file cambiato: niente commit"}
    git(["commit", "-m", messaggio], radice, run)
    git(["push", "-u", "origin", ramo], radice, run)
    return _crea_pr(ramo, titolo, cartella_testo, radice, run, base, repo)


def riprendi(ramo, titolo, cartella_testo, radice=None, run=None, base="main", repo=None):
    """Il ramo è già online: se ha la sua PR (aperta o già unita) il giro è finito; se no (nessuna, o chiusa senza unire) si apre solo la
    PR che mancava, con il testo di prima (i conteggi) se è ancora in cache."""
    radice = Path(radice) if radice else Path(ROOT)
    run = run or subprocess.run
    comando = [_gh(), "pr", "list"]
    if repo:
        comando += ["--repo", repo]
    comando += ["--head", ramo, "--state", "all", "--json", "url,state", "--jq",
                '[.[] | select(.state == "OPEN" or .state == "MERGED")][0].url // empty']
    esistente = run(comando, cwd=radice, capture_output=True, text=True, check=False)
    if esistente.returncode:
        return {"pr": None, "errore": True, "nota": f"gh non risponde sul ramo {ramo}: {(esistente.stderr or '').strip()[-200:]}"}
    if esistente.stdout.strip():
        return {"pr": esistente.stdout.strip(), "errore": False, "nota": "già fatto oggi: la PR c'è"}
    cartella = Path(cartella_testo)
    salvato = cartella / "ramo.txt"
    if not (salvato.is_file() and salvato.read_text(encoding="utf-8").strip() == ramo and (cartella / "pr-corpo.md").is_file()):
        scrivi_testo_pr(titolo, f"Il ramo `{ramo}` era già online, senza la sua PR (un giro precedente si era fermato prima): il contenuto è nei suoi file.",
                        cartella_testo)
    return _crea_pr(ramo, titolo, cartella_testo, radice, run, base, repo)
