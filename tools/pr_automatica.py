"""Ramo, commit, push e PR per gli script che girano da soli (timer): app nuove (#208) e controllo automatico mensile.

Il testo della PR si scrive sempre in `rapporti/pr.md` (cartella fuori da git). La PR la apre `gh pr create` solo
se lo script è lanciato con `--apri-pr`: dove un controllo di sicurezza blocca `gh pr create` (VPS1) il comando fallisce,
lo script lo dice, lascia il ramo pushato e il testo in `rapporti/pr.md`, e finisce senza errore. Non c'è nessun merge:
la PR resta aperta per una persona. Niente token nuovi: usa il login di `gh` già presente sulla macchina.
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


def prepara_ramo(nome, radice=ROOT, run=subprocess.run, base="origin/main"):
    """Un ramo nuovo da origin/main, solo se la cartella è pulita: lo script non mescola il suo lavoro con quello di altri."""
    if git(["status", "--porcelain"], radice, run):
        raise Errore("la cartella ha modifiche non salvate: lo script gira da una copia pulita")
    git(["fetch", "origin", "main"], radice, run)
    git(["switch", "-c", nome, base], radice, run)


def scrivi_testo_pr(titolo, corpo, radice=ROOT):
    cartella = Path(radice) / "rapporti"
    cartella.mkdir(parents=True, exist_ok=True)
    (cartella / "pr.md").write_text(f"# Titolo\n{titolo}\n\n# Corpo\n{corpo}\n", encoding="utf-8")
    (cartella / "pr-corpo.md").write_text(corpo + "\n", encoding="utf-8")  # solo il corpo, per `gh pr create --body-file`


def pubblica(ramo, titolo, corpo, file, messaggio, radice=ROOT, run=subprocess.run, apri_pr=False, base="main"):
    """Commit dei `file`, push del ramo e, con `apri_pr`, la PR. Torna `{"pr": url|None, "nota": str}`."""
    scrivi_testo_pr(titolo, corpo, radice)
    if not apri_pr:
        return {"pr": None, "nota": "senza --apri-pr: testo in rapporti/pr.md, niente commit"}
    git(["add", "--", *[str(f) for f in file]], radice, run)
    if not git(["diff", "--cached", "--name-only"], radice, run):
        return {"pr": None, "nota": "nessun file cambiato: niente commit"}
    git(["commit", "-m", messaggio], radice, run)
    git(["push", "-u", "origin", ramo], radice, run)
    risultato = run(["gh", "pr", "create", "--base", base, "--head", ramo, "--title", titolo, "--body-file",
                     str(Path(radice) / "rapporti" / "pr-corpo.md")], cwd=radice, capture_output=True, text=True, check=False)
    if risultato.returncode:
        return {"pr": None, "nota": f"ramo {ramo} pushato, PR non aperta ({(risultato.stderr or risultato.stdout).strip()[-200:]}): "
                                    "il testo è in rapporti/pr.md"}
    return {"pr": risultato.stdout.strip().splitlines()[-1], "nota": "PR aperta"}
