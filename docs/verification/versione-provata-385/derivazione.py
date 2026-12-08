#!/usr/bin/env python3
"""Ricava la versione provata di ogni voce di verified-platforms.json (#385) dalla storia e dai referti.

Per ogni (sistema, architettura, app): il commit che ha messo l'app nell'elenco (in modo continuo fino a oggi) →
la versione che la scheda aveva in quel commit (`crates/core/curated.json`) → la conferma nei referti di
`docs/verification/`:
  - `commit`  : una RIGA di un file di referto cambiato in quello stesso commit nomina l'app e la versione;
  - `referti` : una riga di un referto di oggi nomina l'app e la versione e parla di un ciclo (→, installa, aggiorna, verificat…);
    per i nomi comuni (nomi corti o parole di tutti i giorni: free, orca, element…) vale solo `commit`;
  in tutti e due i casi la riga deve anche: valere per QUEL sistema (lo nomina la riga, oppure, se la riga non nomina
  nessun sistema, la cartella o il nome del file del referto), non nominare un'altra architettura, dire un ESITO
  positivo (pass, riuscito, ok, ✓… oppure un aggiornamento «A → B» che arriva proprio alla versione cercata) e nessun esito negativo (fail, ko, errore, fallit…);
  - altrimenti la voce è `sconosciuta` (non si indovina).
Uso: derivazione.py [--tsv FILE] > verified-versions.json   (da lanciare nella radice del repo, con la storia completa)
"""
import argparse, collections, json, os, re, subprocess, sys

VERIFIED = "apps/shiftanything-tauri-proof/verified-platforms.json"
CARDS = "crates/core/curated.json"
UNKNOWN = "sconosciuta"
EXTS = (".md", ".txt", ".csv", ".tsv", ".log", ".json")


# Righe scritte a mano da chi ha aggiunto l'app (tools/versioni_provate.py set), dal referto: la versione a cui il ciclo è arrivato
# non è quella della scheda in quel commit. La derivazione le tiene, non le indovina.
MANUALI = {
    ("linux", "x64", "yubico-authenticator"): "7.4.1",  # cicli-linux-linux-f/README.md: «7.4.0 → 7.4.1» (Flatpak)
    ("windows", "x64", "orca"): "1.4.297",  # cicli-windows-w2-026/orca/cycle.log: «PASS update: Orca updated to 1.4.297»
    ("linux", "x64", "duplicati"): "v2.4.1.2_stable_2026-11-30",  # cicli-linux-linux-e-2/duplicati/lifecycle.log: «updated to 2.4.1.2»
}


def git(*args):
    done = subprocess.run(["git", *args], capture_output=True, text=True)
    return done.stdout if done.returncode == 0 else None


def first_commits():
    added, previous = {}, set()
    for commit in git("log", "--reverse", "--format=%H", "--", VERIFIED).split():
        text = git("show", f"{commit}:{VERIFIED}")
        if text is None:
            continue
        now = {(s, a, i) for s, d in json.loads(text).items() for a, ids in d.items() for i in ids}
        for key in now - previous:
            added[key] = commit
        for key in previous - now:
            added.pop(key, None)
        previous = now
    return added


SYSTEMS = {
    "macos": re.compile(r"(?<![\w-])(macos|mac|darwin|dmg|apple)(?![\w-])"),
    "linux": re.compile(r"(?<![\w-])(linux|appimage|deb|flatpak|snap|ubuntu)(?![\w-])"),
    "windows": re.compile(r"(?<![\w-])(windows|win|msi|exe)(?![\w-])|c:\\"),
}
ARCHS = {
    "arm64": re.compile(r"(?<![\w-])(arm64|aarch64|apple silicon)(?![\w-])"),
    "x64": re.compile(r"(?<![\w-])(x64|x86_64|x86-64|amd64)(?![\w-])"),
}
PASSED = re.compile(r"(?<![\w-])(pass|passed|passato|passati|riuscit[oaie]|ok|verde|completat[oaie])(?![\w-])|✓|✅")
FAILED = re.compile(r"(?<![\w-])(fail|failed|fallit[oaie]|ko|errore|errori|error|bloccat[oaie]|non riuscit[oaie])(?![\w-])|❌")


_COVER = {}


def cover(path):
    """L'inizio del README della cartella del referto (le prime 4000 lettere): dice su quale macchina è stato fatto il ciclo."""
    parts = path.replace("\\", "/").split("/")
    folder = "/".join(parts[:3])
    if folder not in _COVER:
        try:
            _COVER[folder] = open(os.path.join(folder, "README.md"), encoding="utf-8", errors="ignore").read(4000).lower()
        except OSError:
            _COVER[folder] = ""
    return _COVER[folder]


ARROW_ANY = re.compile(r"(→|->)")


def spaced(path):
    """Il percorso di un referto con - _ / . come spazi: «pro-371-macos-overnight» nomina macos."""
    return re.sub(r"[-_/.]+", " ", path.lower())


def arrow_to(version):
    """«0.25.0 → 0.26.0»: la riga descrive un aggiornamento che ARRIVA a questa versione (non uno che parte da lei)."""
    return re.compile(r"(→|->)\s*v?" + re.escape(version.lstrip("vV").lower()) + r"(?![\d]|\.\d)")


def valid_for(line, path, system, arch, version):
    """La riga vale per questo sistema e architettura, e dice un esito positivo per QUESTA versione."""
    named = {name for name, found in SYSTEMS.items() if found.search(line)}
    if named:
        if system not in named:
            return False
    elif not SYSTEMS[system].search(spaced(path)):
        return False
    # L'architettura va nominata, dalla riga o (se la riga tace) dal nome del file/cartella del referto, e deve essere questa:
    # senza nome non vale (la voce resta sconosciuta).
    for text in (line, spaced(path), cover(path)):
        archs = {name for name, found in ARCHS.items() if found.search(text)}
        if archs:
            if arch not in archs:
                return False
            break
    else:
        return False
    # «A → B» prova solo B: se la riga è un aggiornamento, la versione cercata dev'essere quella a cui arriva.
    if ARROW_ANY.search(line):
        positive = arrow_to(version).search(line)
    else:
        positive = PASSED.search(line)
    return bool(positive) and not FAILED.search(line)


CYCLE = re.compile(r"→|->|install|aggiorn|update|ciclo|cycle|verific|verified|proven|prova")
GENERIC = {"free", "builder", "drawing", "element", "orca", "paseo", "zen", "kate", "ice", "stats", "ark", "koko", "workbench",
           "fragments", "bazaar", "evolution", "apostrophe", "alpaca", "actual", "cutter", "doop", "handy", "kap", "kando"}


def generic(card):
    return card["id"] in GENERIC or len(card["id"]) <= 4


def version_pattern(version):
    return re.compile(r"(?<![\d.])v?" + re.escape(version.lstrip("vV").lower()) + r"(?![\d]|\.\d)")


def today_lines(cards):
    names = {}
    for card in cards.values():
        for name in {card["id"], card["name"].lower()}:
            names.setdefault(name, set()).add(card["id"])
    word = re.compile(r"(?<![\w-])(" + "|".join(sorted(map(re.escape, names), key=len, reverse=True)) + r")(?![\w-])")
    hits = collections.defaultdict(list)
    for root, _, files in os.walk("docs/verification"):
        for name in files:
            if not name.endswith(EXTS):
                continue
            try:
                lines = open(os.path.join(root, name), encoding="utf-8", errors="ignore").read().lower().split("\n")
            except OSError:
                continue
            for line in lines:
                if len(line) > 2000 or not re.search(r"\d", line):
                    continue
                for found in set(word.findall(line)):
                    for app_id in names[found]:
                        hits[app_id].append((os.path.join(root, name), line))
    return hits


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tsv", help="scrive qui come è stata ricavata ogni voce")
    args = parser.parse_args()
    added = first_commits()
    now_cards = {c["id"]: c for c in json.loads(open(CARDS, encoding="utf-8").read())}
    hits = today_lines(now_cards)
    by_commit = collections.defaultdict(list)
    for key, commit in added.items():
        by_commit[commit].append(key)
    out, how = {}, []
    for commit, keys in by_commit.items():
        text = git("show", f"{commit}:{CARDS}")
        cards = {c["id"]: c for c in json.loads(text)} if text else {}
        changed = (git("diff-tree", "--no-commit-id", "--name-only", "-r", "-m", "--first-parent", commit) or "").split("\n")
        docs = {f: (git("show", f"{commit}:{f}") or "").lower() for f in changed if f.startswith("docs/verification/") and f.endswith(EXTS)}
        for system, arch, app_id in keys:
            card = cards.get(app_id)
            version = ((card or {}).get("release") or {}).get("version")
            result, proof = UNKNOWN, "nessuna"
            if version:
                pattern = version_pattern(version)
                name = card["name"].lower()
                word = re.compile(r"(?<![\w-])(" + re.escape(app_id) + "|" + re.escape(name) + r")(?![\w-])")
                if any(
                    pattern.search(line) and word.search(line) and valid_for(line, path, system, arch, version)
                    for path, text in docs.items()
                    for line in text.split("\n")
                    if len(line) < 2000
                ):
                    result, proof = version, "commit"
                elif not generic(card) and any(
                    pattern.search(line) and CYCLE.search(line) and valid_for(line, path, system, arch, version) for path, line in hits.get(app_id, [])
                ):
                    result, proof = version, "referti"
            if (system, arch, app_id) in MANUALI:
                result, proof = MANUALI[(system, arch, app_id)], "manuale"
            out.setdefault(system, {}).setdefault(arch, {})[app_id] = result
            how.append((system, arch, app_id, result, proof, commit[:8]))
    ordered = {s: {a: dict(sorted(ids.items())) for a, ids in sorted(archs.items())} for s, archs in sorted(out.items())}
    json.dump(ordered, sys.stdout, indent=2, ensure_ascii=False)
    print()
    if args.tsv:
        with open(args.tsv, "w", encoding="utf-8") as f:
            f.write("sistema\tarchitettura\tapp\tversione provata\tconferma\tcommit dell'elenco\n")
            for row in sorted(how):
                f.write("\t".join(row) + "\n")
    count = collections.Counter(r[4] for r in how)
    print(dict(count), file=sys.stderr)


if __name__ == "__main__":
    main()
