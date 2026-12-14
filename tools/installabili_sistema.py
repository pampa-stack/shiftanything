"""Le app con «Installa» per ogni sistema (macOS arm64, Linux x64, Windows x64): un involucro del comando Rust.

La regola non è qui. `cargo run -p artcraft-launcher-native --example installabili` (crates/native/examples/installabili.rs)
calcola l'elenco con le stesse funzioni del launcher: `Active::offered_ids` (provate, controlli automatici freschi, ricette di
consenso su Apple Silicon) e, dal file `shift-releases-v1`, la release di oggi di ogni app con `has_package_for` (e la
ricerca di una release più vecchia con un pacchetto, #105). Un'app che né la release di oggi né una più vecchia ha un pacchetto
per quel sistema non ha «Installa» (nella scheda: «non ha ancora un pacchetto per questo sistema»). La sezione App mostra solo
le app di questo elenco. Il file `installabili.json` accanto alle pagine serve alla pagina web, che non ha il launcher
dietro; la Tauri usa l'elenco vivo del launcher.

    python3 tools/installabili_sistema.py --feed shift-releases-v1.json   # riscrive frontend/installabili.json
    python3 tools/installabili_sistema.py --no-feed                       # solo l'elenco, senza la release di oggi
    python3 tools/installabili_sistema.py --check --feed FILE             # fallisce se il file non coincide con l'elenco di OGGI
    python3 tools/installabili_sistema.py --check                         # senza feed: il file è contenuto nell'elenco di oggi
    python3 tools/installabili_sistema.py --numeri [--feed FILE]          # conteggi per sistema
    python3 tools/installabili_sistema.py --scadenza                      # il file ha più di 30 giorni?
    python3 tools/installabili_sistema.py --today 2026-12-13              # data storica, solo se esplicita
    python3 tools/installabili_sistema.py --feed FILE --report R.json     # con le app tolte per sistema e perché

`FILE` è il `shift-releases-v1.json` del generatore (`tools/feed_rilasci.py build`) o il `.signed` pubblicato (firma controllata).
"""

import argparse
import json
import os
import subprocess
import sys
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
APP = ROOT / "apps" / "shiftanything-tauri-proof"
CURATED = ROOT / "crates" / "core" / "curated.json"
OUTPUT = APP / "frontend" / "installabili.json"
FORMAT = "shift-installabili-v1"
# chiave del sistema nella pagina (`snapshot.platform.os` in minuscolo) -> (sistema, architettura) del catalogo
SYSTEMS = {"macos": ("macos", "arm64"), "linux": ("linux", "x64"), "windows": ("windows", "x64")}
MAX_AGE_DAYS = 30
COMMAND = ["cargo", "run", "-q", "-p", "artcraft-launcher-native", "--example", "installabili", "--"]


def run(today, feed=None, report=None):
    """Il documento del comando Rust per `today`: con `feed` anche la release di oggi, senza solo l'elenco."""
    # `SHIFT_INSTALLABILI_BIN`: l'esempio già compilato, per non passare da cargo a ogni chiamata.
    base = [os.environ["SHIFT_INSTALLABILI_BIN"]] if os.environ.get("SHIFT_INSTALLABILI_BIN") else COMMAND
    args = [*base, "--today", today.isoformat(), *(["--feed", str(feed)] if feed else ["--no-feed"])]
    if report:
        args += ["--report", str(report)]
    done = subprocess.run(args, cwd=ROOT, capture_output=True, text=True, check=False)
    if done.returncode:
        raise RuntimeError(f"il comando Rust è fallito: {done.stderr.strip()}")
    return json.loads(done.stdout)


def sets(today, feed=None):
    """{'macos': {id…}, 'linux': {…}, 'windows': {…}}: le app con «Installa» su ogni sistema."""
    return {name: set(ids) for name, ids in run(today, feed)["systems"].items()}


def committed_sets():
    """Gli insiemi del file committato."""
    return {name: set(ids) for name, ids in json.loads(OUTPUT.read_text(encoding="utf-8"))["systems"].items()}


def anywhere(offered):
    """Le app con «Installa» su almeno un sistema."""
    return set().union(*offered.values())


def shown_ids():
    """Gli id che la sezione App mostra: quelli con «Installa» su almeno un sistema, dal file committato."""
    doc = json.loads(OUTPUT.read_text(encoding="utf-8"))
    return {app for ids in doc["systems"].values() for app in ids}


def document(today, feed=None):
    offered = sets(today, feed)
    return {"format": FORMAT, "date": today.isoformat(), "systems": {name: sorted(ids) for name, ids in offered.items()}}


def render(doc):
    return json.dumps(doc, ensure_ascii=False, separators=(",", ":"), sort_keys=True) + "\n"


def age_days(doc, today):
    """I giorni tra la data scritta nel file e `today`, o None se la data manca o non è una data."""
    try:
        return (today - date.fromisoformat(doc["date"])).days
    except (KeyError, TypeError, ValueError):
        return None


def problem(doc, today, catalog_ids=None):
    """Perché `doc` (il contenuto di installabili.json) non va bene come «le app con Installa di oggi», o None se va bene:
    formato, data, scadenza di 30 giorni (la regola di `--scadenza`) e, con `catalog_ids`, id che il catalogo non ha."""
    if not isinstance(doc, dict) or doc.get("format") != FORMAT:
        return f"format is not {FORMAT}"
    age = age_days(doc, today)
    if age is None:
        return "date is missing or not a date"
    if age > MAX_AGE_DAYS:
        return f"date {doc['date']} is {age} days old, more than {MAX_AGE_DAYS}"
    systems = doc.get("systems")
    if not isinstance(systems, dict):
        return "systems is missing"
    for name in SYSTEMS:
        ids = systems.get(name)
        if not isinstance(ids, list) or len(set(ids)) != len(ids):
            return f"{name}: expected a list of unique app IDs"
        unknown = sorted(set(ids) - set(catalog_ids)) if catalog_ids is not None else []
        if unknown:
            return f"{name}: IDs not in the catalog of this edition: {', '.join(unknown[:5])}"
    return None


def day(explicit, now):
    """La data del calcolo: oggi, salvo una data storica chiesta con --today. Vale anche per `--check`: un file i cui esiti sono
    scaduti (30 giorni) non coincide più con l'elenco di oggi e il controllo fallisce."""
    return explicit or now


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--numeri", action="store_true")
    parser.add_argument("--today", type=date.fromisoformat, default=None, help="data storica del calcolo (di base: oggi, anche con --check)")
    parser.add_argument("--scadenza", action="store_true", help="fallisce se la data scritta nel file ha più di 30 giorni")
    parser.add_argument("--feed", type=Path, default=None, help="shift-releases-v1.json (o .signed): la release di oggi di ogni app")
    parser.add_argument("--no-feed", action="store_true", help="solo l'elenco del launcher, senza guardare le release")
    parser.add_argument("--report", type=Path, default=None, help="scrive per sistema le app tolte, con la release e perché")
    args = parser.parse_args(argv)
    previous = json.loads(OUTPUT.read_text(encoding="utf-8")) if OUTPUT.exists() else {}
    if args.scadenza:
        age = age_days(previous, date.today())
        print(json.dumps({"data_del_file": previous.get("date"), "giorni": age}))
        return 0 if age is not None and age <= MAX_AGE_DAYS else 1
    feed = args.feed or (Path(os.environ["SHIFT_RELEASES_FEED"]) if os.environ.get("SHIFT_RELEASES_FEED") else None)
    if args.no_feed:
        feed = None
    today = day(args.today, date.today())
    if args.check and feed is None:
        # Senza il file delle release si può dire solo che ogni app del file è ancora nell'elenco di oggi.
        now = {name: set(ids) for name, ids in document(today)["systems"].items()}
        stale = {name: sorted(set(previous.get("systems", {}).get(name, [])) - ids) for name, ids in now.items()}
        if not OUTPUT.exists() or any(stale.values()):
            print(f"{OUTPUT.name} ha app che l'elenco di oggi non ha più: { {name: len(ids) for name, ids in stale.items()} } (primi: { {name: ids[:5] for name, ids in stale.items()} })", file=sys.stderr)
            return 1
        return 0
    if feed is None and not args.no_feed and not args.numeri:
        print("serve --feed FILE (shift-releases-v1.json), oppure --no-feed per il solo elenco", file=sys.stderr)
        return 2
    doc = run(today, feed, args.report)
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
            print(f"{OUTPUT.name} non è aggiornato: python3 tools/installabili_sistema.py --feed {feed}", file=sys.stderr)
            return 1
        return 0
    OUTPUT.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
