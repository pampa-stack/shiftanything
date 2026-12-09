#!/usr/bin/env python3
"""Controllo: nei file che finiscono nell'app o nella release non c'è un percorso locale né un nome di persona.

Uso:
  python3 tools/controllo_percorsi_personali.py                       # i file del repo che entrano nell'app
  python3 tools/controllo_percorsi_personali.py --assets DIR          # + i file della cartella di release, prima dell'upload
  SHIFT_NOMI_PERSONE="Nome Uno,Nome Due" python3 tools/controllo_percorsi_personali.py

Cerca /Users/<nome>, /home/<nome> e C:\\Users\\<nome> (anche con le barre raddoppiate dei file JSON) e,
se la variabile d'ambiente SHIFT_NOMI_PERSONE c'è (nomi separati da virgola o a capo), ognuno di quei nomi come
parola intera, senza distinguere maiuscole. L'elenco dei nomi sta solo nell'ambiente, mai nel repo, e il rapporto
non lo ripete: scrive file, riga e il tipo di ritrovamento, con i percorsi come /Users/<nome>.

File del repo: crates/core/*.json, apps/shiftanything-tauri-proof/*.json, apps/shiftanything-tauri-proof/frontend/*.html e *.js,
packaging/*.json. File della cartella di release (--assets): latest*.json, counts.json, SHA256SUMS.txt e i cataloghi
firmati (*.signed). Esce con 1 se trova qualcosa, con 2 se la cartella non esiste.
"""
from __future__ import annotations

import argparse
import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
VARIABILE_NOMI = "SHIFT_NOMI_PERSONE"

# Nomi finti dei test e dei runner: non sono persone.
NOMI_FINTI = {"testuser", "a", "a b", "runner"}

SEP = r"(?:\\\\|\\|/)+"  # barra, barra rovesciata o la coppia raddoppiata dei file JSON
NOME = r"[A-Za-z0-9._-]+"
PERCORSI = [
    ("percorso /Users/<nome>", re.compile(rf"(?<![\w.\-/])/Users/({NOME})(?=[/\\\"'\s,;)\]}}<>]|$)")),
    ("percorso /home/<nome>", re.compile(rf"(?<![\w.\-/])/home/({NOME})(?=[/\\\"'\s,;)\]}}<>]|$)")),
    ("percorso C:\\Users\\<nome>", re.compile(rf"(?<![\w])[A-Za-z]:{SEP}Users{SEP}({NOME}(?: [A-Z](?![\w]))?)")),
]
ESTENSIONI = re.compile(r"\.(?:webp|png|jpe?g|svg|gif|ico|html?|js|json|css|mp4|webm|txt|md)$", re.IGNORECASE)


def nomi_da_ambiente(ambiente=None) -> list[str]:
    grezzo = (os.environ if ambiente is None else ambiente).get(VARIABILE_NOMI, "")
    return [n.strip() for n in re.split(r"[,\n]", grezzo) if n.strip()]


def file_del_repo(radice: Path) -> list[Path]:
    trovati: list[Path] = []
    for modello in ("crates/core/*.json", "apps/shiftanything-tauri-proof/*.json",
                    "apps/shiftanything-tauri-proof/frontend/*.html", "apps/shiftanything-tauri-proof/frontend/*.js",
                    "packaging/*.json"):
        trovati += sorted(p for p in radice.glob(modello) if p.is_file())
    return trovati


def file_della_release(cartella: Path) -> list[Path]:
    trovati: list[Path] = []
    for modello in ("latest*.json", "counts.json", "SHA256SUMS.txt", "*.signed"):
        trovati += sorted(p for p in cartella.glob(modello) if p.is_file())
    return trovati


def e_nome_finto(nome: str) -> bool:
    return nome.casefold() in NOMI_FINTI or ESTENSIONI.search(nome) is not None


def cerca(testo: str, nomi: list[str]) -> list[tuple[int, str]]:
    """(riga, tipo) di ogni ritrovamento; mai il nome trovato."""
    trovati: list[tuple[int, str]] = []
    modelli_nomi = [re.compile(r"(?<![\w])" + re.escape(n) + r"(?![\w])", re.IGNORECASE) for n in nomi]
    for numero, riga in enumerate(testo.splitlines(), 1):
        for tipo, modello in PERCORSI:
            for m in modello.finditer(riga):
                nome = m.group(1).strip()
                if not e_nome_finto(nome):
                    trovati.append((numero, tipo))
        if any(m.search(riga) for m in modelli_nomi):
            trovati.append((numero, f"nome di persona dall'elenco {VARIABILE_NOMI}"))
    return trovati


def controlla(file: list[Path], radice: Path, nomi: list[str]) -> list[str]:
    problemi: list[str] = []
    for percorso in file:
        try:
            testo = percorso.read_text(encoding="utf-8", errors="replace")
        except OSError as errore:
            problemi.append(f"{percorso}: illeggibile ({errore.__class__.__name__})")
            continue
        try:
            nome_file = percorso.relative_to(radice)
        except ValueError:
            nome_file = percorso
        for riga, tipo in cerca(testo, nomi):
            problemi.append(f"{nome_file}:{riga}: {tipo}")
    return problemi


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--assets", help="cartella di release da controllare prima dell'upload")
    parser.add_argument("--solo-assets", action="store_true", help="con --assets: non controllare anche i file del repo")
    parser.add_argument("--repo", default=str(ROOT), help="radice del repo (per i test)")
    argomenti = parser.parse_args(argv)
    radice = Path(argomenti.repo)
    nomi = nomi_da_ambiente()
    file: list[Path] = [] if argomenti.solo_assets else file_del_repo(radice)
    base = radice
    if argomenti.assets:
        cartella = Path(argomenti.assets)
        if not cartella.is_dir():
            print(f"La cartella di release {cartella} non esiste.", file=sys.stderr)
            return 2
        file += file_della_release(cartella)
        if not file_della_release(cartella):
            print(f"Nessun file da controllare in {cartella} (latest*.json, counts.json, SHA256SUMS.txt, *.signed).", file=sys.stderr)
            return 2
    problemi = controlla(file, base, nomi)
    if problemi:
        print("CONTROLLO KO: percorso locale o nome di persona nei file che escono dal repo:", file=sys.stderr)
        print("\n".join(problemi[:50]), file=sys.stderr)
        return 1
    print(f"CONTROLLO OK: {len(file)} file senza percorsi locali"
          f"{' né nomi di persona' if nomi else ' (elenco dei nomi non impostato: ' + VARIABILE_NOMI + ')'}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
