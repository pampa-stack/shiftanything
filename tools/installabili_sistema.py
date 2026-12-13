"""Le app con «Installa» per ogni sistema (macOS arm64, Linux x64, Windows x64), dai dati del catalogo.

Stesso conteggio dell'app (`Active::offered_ids`): le provate, quelle con un controllo automatico fresco e, su Apple
Silicon, le ricette di consenso. La sezione App mostra solo queste (Tauri e web). Il file `installabili.json` accanto
alle pagine serve alla pagina web, che non ha il launcher dietro; la Tauri usa l'elenco vivo del launcher.

    python3 tools/installabili_sistema.py             # riscrive frontend/installabili.json
    python3 tools/installabili_sistema.py --check     # fallisce se il file non è aggiornato
    python3 tools/installabili_sistema.py --numeri    # conteggi per sistema
"""

import argparse
import json
import sys
from datetime import date
from pathlib import Path

import controllo_automatico as auto

ROOT = Path(__file__).resolve().parents[1]
APP = ROOT / "apps" / "shiftanything-tauri-proof"
CURATED = ROOT / "crates" / "core" / "curated.json"
OUTPUT = APP / "frontend" / "installabili.json"
FORMAT = "shift-installabili-v1"
# chiave del sistema nella pagina (`snapshot.platform.os` in minuscolo) -> (sistema, architettura) del catalogo
SYSTEMS = {"macos": ("macos", "arm64"), "linux": ("linux", "x64"), "windows": ("windows", "x64")}


def sets(today, verified=None, checked=None, consent=None):
    """{'macos': {id…}, 'linux': {…}, 'windows': {…}}: le app con «Installa» su ogni sistema."""
    verified = verified if verified is not None else json.loads((APP / "verified-platforms.json").read_text(encoding="utf-8"))
    checked = checked if checked is not None else json.loads((APP / "auto-checked-platforms.json").read_text(encoding="utf-8"))
    consent = consent if consent is not None else auto.consent_ids()
    rows = auto.offered_sets(verified, checked, today, consent)
    return {name: set(rows[f"{system}/{arch}"][1]) for name, (system, arch) in SYSTEMS.items()}


def anywhere(offered):
    """Le app con «Installa» su almeno un sistema."""
    return set().union(*offered.values())


def shown_ids():
    """Gli id che la sezione App mostra: quelli con «Installa» su almeno un sistema, dal file committato."""
    doc = json.loads(OUTPUT.read_text(encoding="utf-8"))
    return {app for ids in doc["systems"].values() for app in ids}


def document(today, **sources):
    offered = sets(today, **sources)
    return {"format": FORMAT, "date": today.isoformat(), "systems": {name: sorted(ids) for name, ids in offered.items()}}


def render(doc):
    return json.dumps(doc, ensure_ascii=False, separators=(",", ":"), sort_keys=True) + "\n"


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--numeri", action="store_true")
    parser.add_argument("--today", type=date.fromisoformat, default=None, help="data del controllo (di base, quella scritta nel file)")
    args = parser.parse_args(argv)
    previous = json.loads(OUTPUT.read_text(encoding="utf-8")) if OUTPUT.exists() else {}
    today = args.today or (date.fromisoformat(previous["date"]) if previous.get("date") else date.today())
    doc = document(today)
    if args.numeri:
        ids = {card["id"] for card in json.loads(CURATED.read_text(encoding="utf-8"))}
        offered = {name: set(values) for name, values in doc["systems"].items()}
        print(json.dumps({"schede": len(ids), **{name: len(values & ids) for name, values in offered.items()},
                          "con_installa_su_almeno_un_sistema": len(anywhere(offered) & ids),
                          "senza_installa_su_nessun_sistema": len(ids - anywhere(offered))}, indent=1))
        return 0
    text = render(doc)
    if args.check:
        if not OUTPUT.exists() or OUTPUT.read_text(encoding="utf-8") != text:
            print(f"{OUTPUT.name} non è aggiornato: python3 tools/installabili_sistema.py", file=sys.stderr)
            return 1
        return 0
    OUTPUT.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
