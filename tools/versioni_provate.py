#!/usr/bin/env python3
"""La versione su cui ogni app verificata è stata provata (#385).

`apps/shiftanything-tauri-proof/verified-platforms.json` dice quali app hanno un ciclo di pacchetto verificato per sistema;
`verified-versions.json` (stessa forma, un id → una versione) dice su quale versione. Se la scheda passa a una versione mai
provata, l'app resta verificata e contata (decisione di Pampa, 8 dicembre 2026, #387): la versione provata è solo un'informazione
(«verificata sulla 1.2») e nessuna app esce dal conteggio.

    versioni_provate.py check                              le due liste hanno le stesse app e le versioni non sono vuote
    versioni_provate.py set SISTEMA ARCH ID VERSIONE       scrive la versione provata di un'app (nello stesso commit del ciclo)
    versioni_provate.py show SISTEMA ARCH                  quante app: provate sulla versione attuale, su una precedente, sconosciute

Una versione che i referti non dicono si scrive `sconosciuta`: l'app resta verificata e non si dice nulla sulla versione.
Si lancia dalla radice del repository."""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TAURI = "apps/shiftanything-tauri-proof"
VERIFIED = f"{TAURI}/verified-platforms.json"
VERSIONS = f"{TAURI}/verified-versions.json"
CARDS = "crates/core/curated.json"
UNKNOWN = "sconosciuta"
CURRENT, EARLIER = "current", "earlier"


class Refused(Exception):
    pass


def normalize(version):
    return version.strip().lstrip("vV").lower()


def classify(proven, current):
    """`current` (provata su questa versione), `earlier` (provata su un'altra) o `unknown` (versione provata non nota,
    o la scheda non ne mostra una). Stessa regola di `verified_versions::judge` in crates/core."""
    proven = (proven or "").strip()
    current = (current or "").strip()
    if not proven or proven == UNKNOWN or not current:
        return "unknown"
    return CURRENT if normalize(proven) == normalize(current) else EARLIER


def check(verified, versions):
    """Le due liste hanno gli stessi sistemi, architetture e id; ogni versione è testo non vuoto."""
    if set(verified) != set(versions):
        raise Refused(f"sistemi diversi: {sorted(verified)} contro {sorted(versions)}")
    for system, architectures in verified.items():
        if set(architectures) != set(versions[system]):
            raise Refused(f"{system}: architetture diverse")
        for architecture, ids in architectures.items():
            rows = versions[system][architecture]
            if len(set(ids)) != len(ids):
                raise Refused(f"{system} {architecture}: id doppi in verified-platforms.json")
            if set(ids) != set(rows):
                missing, extra = sorted(set(ids) - set(rows)), sorted(set(rows) - set(ids))
                raise Refused(
                    f"{system} {architecture}: app verificate senza riga in verified-versions.json {missing[:20]}, "
                    f"righe senza app verificata {extra[:20]}. Chi aggiunge un'app a verified-platforms.json scrive anche la sua riga, "
                    f"con la versione che il ciclo ha provato (dal referto): "
                    f"python3 tools/versioni_provate.py set {system} {architecture} ID VERSIONE")
            for app_id, version in rows.items():
                if not isinstance(version, str) or not version.strip():
                    raise Refused(f"{system} {architecture} {app_id}: versione vuota")


def summarize(verified, versions, cards):
    """sistema → architettura → {current, earlier, unknown}: gli id nelle tre colonne, contro la versione che la scheda mostra."""
    current = {card["id"]: (card.get("release") or {}).get("version") for card in cards}
    out = {}
    for system, architectures in verified.items():
        for architecture, ids in architectures.items():
            rows = versions.get(system, {}).get(architecture, {})
            sets = {"current": set(), "earlier": set(), "unknown": set()}
            for app_id in ids:
                sets[classify(rows.get(app_id), current.get(app_id))].add(app_id)
            out[(system, architecture)] = sets
    return out


def read(path):
    return json.loads((ROOT / path).read_text(encoding="utf-8"))


def write(path, data):
    (ROOT / path).write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def set_version(system, architecture, app_id, version):
    verified, versions = read(VERIFIED), read(VERSIONS)
    if app_id not in verified.get(system, {}).get(architecture, []):
        raise Refused(f"{app_id} non è verificata su {system} {architecture}: prima va in verified-platforms.json")
    if not version.strip():
        raise Refused("versione vuota")
    versions.setdefault(system, {}).setdefault(architecture, {})[app_id] = version.strip()
    versions[system][architecture] = dict(sorted(versions[system][architecture].items()))
    write(VERSIONS, versions)


def main(argv):
    try:
        if argv[:1] == ["check"] and len(argv) == 1:
            check(read(VERIFIED), read(VERSIONS))
            print("verified-versions.json e verified-platforms.json elencano le stesse app")
        elif argv[:1] == ["set"] and len(argv) == 5:
            set_version(*argv[1:])
            print(f"{argv[3]}: provata su {argv[4]} ({argv[1]} {argv[2]})")
        elif argv[:1] == ["show"] and len(argv) == 3:
            sets = summarize(read(VERIFIED), read(VERSIONS), read(CARDS))[(argv[1], argv[2])]
            print(" · ".join(f"{name} {len(ids)}" for name, ids in sets.items()))
        else:
            print(__doc__)
            return 2
    except (Refused, KeyError, OSError, ValueError) as why:
        print(f"versioni_provate: {why}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
