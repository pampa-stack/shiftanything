"""Ramo, commit, push e PR per gli script che girano da soli (timer): app nuove (#208) e controllo automatico mensile.

Il testo della PR si scrive in una cartella data da chi chiama (la cache dello script), MAI dentro la copia del repo: una copia con
un file in più non è pulita e il giro dopo si fermerebbe. La PR la apre `gh pr create` solo con `--apri-pr`. Se `gh` fallisce
(login scaduto, hook che lo blocca come su VPS1) l'esito è un errore: lo script esce con 1 e systemd lo vede; il ramo resta pushato
e un giro dopo, con lo stesso nome, apre solo la PR che manca. Il nome del ramo ha la data completa (un giro al giorno al massimo);
se il ramo esiste già online il giro non rifà niente. Nessun merge: la PR resta aperta per una persona. Niente token nuovi: usa il
login di `gh` già presente sulla macchina.
"""

import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


class Errore(RuntimeError):
    pass


def git(argomenti, radice=ROOT, run=subprocess.run):
    risultato = run(["git", *argomenti], cwd=radice, capture_output=True, text=True, check=False)
    if risultato.returncode:
        raise Errore(f"git {' '.join(argomenti[:2])}: {(risultato.stderr or risultato.stdout).strip()[-300:]}")
    return risultato.stdout.strip()


def ramo_online(nome, radice=ROOT, run=subprocess.run):
    return bool(git(["ls-remote", "--heads", "origin", nome], radice, run))


def prepara_ramo(nome, radice=ROOT, run=subprocess.run, base="origin/main"):
    """True: ramo nuovo da origin/main, pronto. False: il ramo esiste già online (un giro di oggi c'è già stato).

    Solo da una cartella pulita: lo script non mescola il suo lavoro con quello di altri. Un ramo locale con lo stesso nome (un giro
    fallito prima del push) si riparte da zero con `switch -C`."""
    if git(["status", "--porcelain"], radice, run):
        raise Errore("la cartella ha modifiche non salvate: lo script gira da una copia pulita")
    git(["fetch", "origin", "main"], radice, run)
    if ramo_online(nome, radice, run):
        return False
    git(["switch", "-C", nome, base], radice, run)
    return True


def ripristina(file, radice=ROOT, run=subprocess.run):
    """Dopo un giro fallito la copia torna pulita: i file già nel repo tornano com'erano, quelli nuovi si tolgono. Solo i `file` indicati."""
    for percorso in file:
        percorso = Path(percorso)
        tracciato = run(["git", "ls-files", "--error-unmatch", "--", str(percorso)], cwd=radice, capture_output=True, text=True, check=False)
        if tracciato.returncode == 0:
            git(["checkout", "--", str(percorso)], radice, run)
        else:
            (percorso if percorso.is_absolute() else Path(radice) / percorso).unlink(missing_ok=True)


def scrivi_testo_pr(titolo, corpo, cartella):
    cartella = Path(cartella)
    cartella.mkdir(parents=True, exist_ok=True)
    (cartella / "pr.md").write_text(f"# Titolo\n{titolo}\n\n# Corpo\n{corpo}\n", encoding="utf-8")
    (cartella / "pr-corpo.md").write_text(corpo + "\n", encoding="utf-8")  # solo il corpo, per `gh pr create --body-file`


def _crea_pr(ramo, titolo, cartella, radice, run, base):
    risultato = run(["gh", "pr", "create", "--base", base, "--head", ramo, "--title", titolo, "--body-file",
                     str(Path(cartella) / "pr-corpo.md")], cwd=radice, capture_output=True, text=True, check=False)
    if risultato.returncode:
        return {"pr": None, "errore": True,
                "nota": f"ramo {ramo} pushato, PR NON aperta ({(risultato.stderr or risultato.stdout).strip()[-200:]}); "
                        f"il testo è in {Path(cartella) / 'pr.md'}: al prossimo giro si apre solo la PR"}
    return {"pr": risultato.stdout.strip().splitlines()[-1], "errore": False, "nota": "PR aperta"}


def pubblica(ramo, titolo, corpo, file, messaggio, cartella_testo, radice=ROOT, run=subprocess.run, apri_pr=False, base="main"):
    """Commit dei `file`, push del ramo e, con `apri_pr`, la PR. Torna `{"pr": url|None, "errore": bool, "nota": str}`."""
    scrivi_testo_pr(titolo, corpo, cartella_testo)
    if not apri_pr:
        return {"pr": None, "errore": False, "nota": f"senza --apri-pr: testo in {Path(cartella_testo) / 'pr.md'}, niente commit"}
    git(["add", "--", *[str(f) for f in file]], radice, run)
    if not git(["diff", "--cached", "--name-only"], radice, run):
        return {"pr": None, "errore": False, "nota": "nessun file cambiato: niente commit"}
    git(["commit", "-m", messaggio], radice, run)
    git(["push", "-u", "origin", ramo], radice, run)
    return _crea_pr(ramo, titolo, cartella_testo, radice, run, base)


def riprendi(ramo, titolo, cartella_testo, radice=ROOT, run=subprocess.run, base="main"):
    """Il ramo è già online: se ha la sua PR il giro è già stato fatto, se no si apre solo la PR che mancava."""
    esistente = run(["gh", "pr", "list", "--head", ramo, "--state", "all", "--json", "url", "--jq", ".[0].url // empty"],
                    cwd=radice, capture_output=True, text=True, check=False)
    if esistente.returncode:
        return {"pr": None, "errore": True, "nota": f"gh non risponde sul ramo {ramo}: {(esistente.stderr or '').strip()[-200:]}"}
    if esistente.stdout.strip():
        return {"pr": esistente.stdout.strip(), "errore": False, "nota": "già fatto oggi: la PR c'è"}
    scrivi_testo_pr(titolo, f"Il ramo `{ramo}` era già online, senza la sua PR (un giro precedente si era fermato prima): il contenuto è nei suoi file.",
                    cartella_testo)
    return _crea_pr(ramo, titolo, cartella_testo, radice, run, base)
