"""SHIFTER, Trova app e Kit di lavoro nascono dal catalogo (#15).

`crates/core/curated.json` dice a quali funzioni appartiene ogni app (campo `functions`);
`crates/core/funzioni.json` tiene le definizioni che non descrivono un'app (prodotti a pagamento con le
loro funzioni e fonti, kit e fasi, domande di Trova app, classifiche). I tre file letti dal programma
(`shifter.json`, `kit-di-lavoro.json`, `trova-app.json`) si generano da questi due, mai a mano.

    python3 tools/funzioni_catalogo.py genera            # riscrive i tre file
    python3 tools/funzioni_catalogo.py verifica          # esce 1 se un file non coincide col catalogo
    python3 tools/funzioni_catalogo.py migra --from-git REV   # una volta: porta i tre file di REV nelle schede (rifiuta se ci sono già)
    python3 tools/funzioni_catalogo.py assorbi SHIFTER   # porta nelle schede le evidenze di uno shifter.json (snapshot di aggiorna_release.py)
    python3 tools/funzioni_catalogo.py confronta REV     # prima/dopo: cosa cambia rispetto ai file di REV
    python3 tools/funzioni_catalogo.py senza-profilo     # prodotti in `alternatives` senza profilo SHIFTER

Le regole (ricalcolate in modo indipendente dal test Rust `crates/core/src/funzioni.rs`):
- SHIFTER: candidata del profilo P ogni app che nomina P in `alternatives` (nome o alias) o che ha
  `functions.compare` per P. Senza evidenze, le funzioni restano «non verificato».
- Kit: l'app sta nella fase se la sua scheda ha `functions.kit` per quella fase E almeno una funzione
  della fase è `supported` (stato nel profilo del prodotto a pagamento di quella fase). Ordine: `rank`, poi id.
- Trova app: l'app sta nella domanda se la sua scheda ha `functions.find` per quella domanda. Ordine: `rank`, poi id.
"""

import argparse
import json
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from shifter import normalize  # noqa: E402

ROOT = Path(__file__).resolve().parents[1]
CORE = ROOT / "crates/core"
CATALOG = CORE / "curated.json"
DEFS = CORE / "funzioni.json"
OUTPUTS = {"shifter": "shifter.json", "kits": "kit-di-lavoro.json", "find": "trova-app.json"}
LATE_RANK = 10_000

# Funzioni di ogni fase del Kit, per i prodotti con più di una funzione. Scelte dal nome della fase, non dalle
# evidenze. Un profilo con una sola funzione la usa da solo. Servono solo a `migra`: poi vivono in funzioni.json.
PHASES = {
    ("designer", "photo", "photoshop"): ["layers", "reversible"],
    ("designer", "vector", "illustrator"): ["bezier", "svg"],
    ("designer", "prototype", "figma"): ["canvas", "auto_layout", "components", "tokens", "prototypes"],
    ("designer", "review", "acrobat"): ["annotate"],
    ("video-production", "capture", "loom"): ["screen_voice"],
    ("video-production", "dialogue", "audition"): ["audio_multitrack", "audio_mixdown"],
    ("video-production", "editing", "premiere"): ["timeline", "avc"],
    ("video-production", "captions", "premiere"): ["captions"],
    ("video-production", "motion", "adobe-after-effects"): ["motion"],
    ("video-production", "composite", "adobe-after-effects"): ["composite"],
    ("video-production", "proxy", "premiere"): ["proxy"],
    ("photography", "ingest", "lightroom"): ["color_labels", "face_groups", "tethered_capture"],
    ("photography", "raw", "lightroom"): ["raw_edit", "lens_profiles"],
    ("photography", "retouch", "photoshop"): ["layers", "reversible"],
    ("photography", "batch", "lightroom"): ["batch_photo"],
    ("photography", "backup", "arq"): ["backup_local", "backup_restore_file", "backup_retention"],
    ("podcasting", "transcribe", "granola"): ["transcript"],
    ("podcasting", "edit", "audition"): ["audio_multitrack", "audio_noise_profile"],
    ("podcasting", "mix", "audition"): ["audio_multitrack", "audio_mixdown"],
    ("podcasting", "archive", "arq"): ["backup_local", "backup_retention"],
    ("music-production", "master", "audition"): ["audio_spectrogram", "audio_mixdown"],
    ("game-creation", "prototype", "unity"): ["prototype"],
    ("game-creation", "textures", "photoshop"): ["layers", "reversible"],
    ("game-creation", "audio", "audition"): ["audio_multitrack", "audio_noise_profile"],
    ("game-creation", "delivery", "unity"): ["delivery"],
    ("development", "virtual", "parallels"): ["vm", "windows", "linux"],
    ("development", "tracking", "linear"): ["issues", "cycles", "board"],
    ("marketing", "assets", "photoshop"): ["layers", "psd"],
    ("marketing", "assets", "illustrator"): ["svg", "vector_pdf"],
    ("business-office", "write", "microsoft-word"): ["docx", "track-changes"],
    ("business-office", "sheets", "microsoft-excel"): ["xlsx", "csv", "pivot", "charts"],
    ("business-office", "pdf", "acrobat"): ["merge_pdf", "split_pdf"],
    ("business-office", "backup", "arq"): ["backup_local", "backup_schedule_ui", "backup_restore_file"],
    ("project-management", "issues", "linear"): ["issues", "cycles"],
    ("project-management", "meeting", "granola"): ["transcript", "summary"],
    ("project-management", "notes", "notion"): ["rich-text", "structured-table", "backlinks"],
    ("research-study", "read", "acrobat"): ["annotate"],
    ("research-study", "notes", "notion"): ["rich-text", "backlinks"],
    ("research-study", "write", "microsoft-word"): ["docx", "pdf-export", "table-of-contents"],
    ("fabrication", "parametric", "autodesk-fusion"): ["parametric"],
    ("fabrication", "mechanism-motion", "autodesk-fusion"): ["mechanism-motion"],
    ("fabrication", "mesh", "autodesk-fusion"): ["mesh"],
    ("computer-support", "remote", "teamviewer"): ["remote-desktop", "file-transfer"],
    ("computer-support", "system", "istat-menus"): ["system", "processes"],
    ("computer-support", "backup", "arq"): ["backup_restore_file", "backup_schedule_ui"],
    ("mac-setup", "menu", "bartender"): ["hide", "shortcuts"],
    ("mac-setup", "clipboard", "paste"): ["history", "search"],
    ("server-operations", "docker-stacks", "portainer-business-edition"): ["docker-stacks"],
    ("server-operations", "kubernetes", "portainer-business-edition"): ["kubernetes"],
    ("server-operations", "availability", "site24x7"): ["uptime"],
    ("server-operations", "server-metrics", "site24x7"): ["metrics"],
    ("server-operations", "scheduled-jobs", "site24x7"): ["cron"],
    ("server-operations", "restore", "arq"): ["backup_restore_file"],
    ("data-analysis", "clean", "microsoft-excel"): ["power-query"],
    ("data-analysis", "charts", "microsoft-excel"): ["charts"],
    ("data-analysis", "dashboard", "power-bi"): ["dashboard", "visualizations", "filters"],
    ("data-analysis", "report", "microsoft-word"): ["docx", "pdf-export"],
    ("training-documentation", "notes", "notion"): ["rich-text", "structured-table"],
    ("training-documentation", "annotate", "acrobat"): ["annotate"],
    ("training-documentation", "record", "loom"): ["screen_voice", "video_mp4"],
}


def read(path):
    return json.loads(Path(path).read_text(encoding="utf-8"))


def dump(value):
    return json.dumps(value, ensure_ascii=False, indent=2) + "\n"


def by_rank(items, key):
    return sorted(items, key=lambda item: (item[1].get("rank", LATE_RANK), item[0][key]))


class Rules:
    """Le regole di appartenenza, lette solo dal catalogo e dalle definizioni."""

    def __init__(self, cards, defs):
        self.cards = cards
        self.defs = defs
        self.profiles = {profile["id"]: profile for profile in defs["shifter"]["profiles"]}
        self.names = {}
        for profile in defs["shifter"]["profiles"]:
            for name in [profile["name"], *profile["aliases"]]:
                self.names.setdefault(normalize(name), set()).add(profile["id"])
        self.compare = {card["id"]: {entry["profile"]: entry["evidence"] for entry in card["functions"]["compare"]} for card in cards}

    def profile_of(self, paid):
        ids = self.names.get(normalize(paid), set())
        if len(ids) != 1:
            raise ValueError(f"il prodotto «{paid}» deve avere un solo profilo, ne ha {len(ids)}")
        return next(iter(ids))

    def phase_features(self, step, profile_id):
        listed = step.get("phase", {}).get(profile_id)
        features = [feature["id"] for feature in self.profiles[profile_id]["features"]]
        if listed is None:
            if len(features) != 1:
                raise ValueError(f"fase {step['id']}: il profilo {profile_id} ha {len(features)} funzioni e nessuna è indicata")
            return features
        unknown = [feature for feature in listed if feature not in features]
        if not listed or unknown:
            raise ValueError(f"fase {step['id']}: funzioni sconosciute o vuote per {profile_id}: {unknown}")
        return listed

    def confirmed_on_phase(self, app_id, step):
        for paid in step["paid"]:
            profile_id = self.profile_of(paid)
            evidence = self.compare[app_id].get(profile_id, {})
            if any(evidence.get(feature, {}).get("state") == "supported" for feature in self.phase_features(step, profile_id)):
                return True
        return False

    def shifter_candidates(self, card):
        ids = []
        for alternative in card["alternatives"]:
            for profile_id in sorted(self.names.get(normalize(alternative), ())):
                if profile_id not in ids:
                    ids.append(profile_id)
        ids += [profile_id for profile_id in self.compare[card["id"]] if profile_id not in ids]
        return ids


def genera_shifter(rules):
    section = rules.defs["shifter"]
    candidates = {profile_id: [] for profile_id in rules.profiles}
    for card in rules.cards:
        for profile_id in rules.shifter_candidates(card):
            candidates[profile_id].append({"app_id": card["id"], "evidence": rules.compare[card["id"]].get(profile_id, {})})
    return {
        "schema_version": section["schema_version"],
        "checked_on": section["checked_on"],
        "suggested_software": section["suggested_software"],
        "profiles": [{**profile, "candidates": candidates[profile["id"]]} for profile in section["profiles"]],
    }


def genera_kits(rules):
    section = rules.defs["kits"]
    labelled = {}
    for card in rules.cards:
        for entry in card["functions"]["kit"]:
            labelled.setdefault((entry["kit"], entry["step"]), []).append(({"id": card["id"]}, entry))
    kits = []
    for kit in section["kits"]:
        steps = []
        for step in kit["steps"]:
            shown = [(app, entry) for app, entry in labelled.get((kit["id"], step["id"]), []) if rules.confirmed_on_phase(app["id"], step)]
            options = [{"app": app["id"], "use": entry["use"], "source": entry["source"]} for app, entry in by_rank(shown, "id")]
            steps.append({"id": step["id"], "name": step["name"], "paid": step["paid"], "options": options})
        kits.append({**{key: kit[key] for key in ("id", "name", "description")}, "steps": steps})
    return {"checked_on": section["checked_on"], "kits": kits, "rankings": section["rankings"]}


def genera_find(rules):
    section = rules.defs["find"]
    labelled = {}
    for card in rules.cards:
        for entry in card["functions"]["find"]:
            labelled.setdefault(entry["intent"], []).append(({"id": card["id"]}, entry))
    intents = []
    for intent in section["intents"]:
        apps = [{"id": app["id"], "reason": entry["reason"], "source": entry["source"]} for app, entry in by_rank(labelled.get(intent["id"], []), "id")]
        intents.append({**intent, "apps": apps})
    return {"schema_version": section["schema_version"], "intents": intents}


def genera(cards, defs):
    rules = Rules(cards, defs)
    return {"shifter": genera_shifter(rules), "kits": genera_kits(rules), "find": genera_find(rules)}


def cmd_genera(args):
    generated = genera(read(args.catalog), read(args.defs))
    for key, name in OUTPUTS.items():
        (args.out_dir / name).write_text(dump(generated[key]), encoding="utf-8")
    print("scritti", ", ".join(OUTPUTS.values()))
    return 0


def cmd_verifica(args):
    generated = genera(read(args.catalog), read(args.defs))
    stale = [name for key, name in OUTPUTS.items() if (args.out_dir / name).read_text(encoding="utf-8") != dump(generated[key])]
    if stale:
        print("non coincidono col catalogo:", ", ".join(stale), "- esegui: python3 tools/funzioni_catalogo.py genera", file=sys.stderr)
        return 1
    print("i tre file coincidono col catalogo")
    return 0


def git_json(rev, name):
    return json.loads(subprocess.run(["git", "show", f"{rev}:crates/core/{name}"], cwd=ROOT, check=True, capture_output=True, text=True).stdout)


def old_files(args):
    if args.from_git:
        return {key: git_json(args.from_git, name) for key, name in OUTPUTS.items()}
    return {key: read(args.from_dir / name) for key, name in OUTPUTS.items()}


def cmd_migra(args):
    old = old_files(args)
    cards = read(args.catalog)
    if not args.force and (args.defs.exists() or any("functions" in card for card in cards)):
        print("migra riscrive `functions` di tutte le schede e funzioni.json da zero: il catalogo li ha già. "
              "Per portare evidenze nuove usa `assorbi`; se vuoi davvero ripartire dai vecchi file, aggiungi --force.", file=sys.stderr)
        return 2
    index = {card["id"]: card for card in cards}
    functions = {card["id"]: {"compare": [], "kit": [], "find": []} for card in cards}

    def card_of(app_id, where):
        if app_id not in index:
            raise ValueError(f"{where}: l'app {app_id} non è nel catalogo")
        return functions[app_id]

    profiles = []
    for profile in old["shifter"]["profiles"]:
        profiles.append({key: profile[key] for key in ("id", "name", "aliases", "features")})
        for candidate in profile["candidates"]:
            entries = card_of(candidate["app_id"], f"SHIFTER {profile['id']}")["compare"]
            if any(entry["profile"] == profile["id"] for entry in entries):
                continue  # il motore legge la prima riga: la seconda non ha mai contato
            entries.append({"profile": profile["id"], "evidence": candidate["evidence"]})
    kits = []
    for kit in old["kits"]["kits"]:
        steps = []
        for step in kit["steps"]:
            for rank, option in enumerate(step["options"], 1):
                card_of(option["app"], f"Kit {kit['id']}/{step['id']}")["kit"].append(
                    {"kit": kit["id"], "step": step["id"], "rank": rank, "use": option["use"], "source": option["source"]})
            steps.append({"id": step["id"], "name": step["name"], "paid": step["paid"]})
        kits.append({**{key: kit[key] for key in ("id", "name", "description")}, "steps": steps})
    intents = []
    for intent in old["find"]["intents"]:
        intents.append({key: value for key, value in intent.items() if key != "apps"})
        for rank, app in enumerate(intent["apps"], 1):
            card_of(app["id"], f"Trova app {intent['id']}")["find"].append(
                {"intent": intent["id"], "rank": rank, "reason": app["reason"], "source": app["source"]})
    defs = {
        "shifter": {"schema_version": old["shifter"]["schema_version"], "checked_on": old["shifter"]["checked_on"],
                    "suggested_software": old["shifter"]["suggested_software"], "profiles": profiles},
        "kits": {"checked_on": old["kits"]["checked_on"], "kits": kits, "rankings": old["kits"]["rankings"]},
        "find": {"schema_version": old["find"]["schema_version"], "intents": intents},
    }
    rules = Rules([{"id": card["id"], "functions": functions[card["id"]]} for card in cards], defs)
    for kit in defs["kits"]["kits"]:
        for step in kit["steps"]:
            phase = {}
            for paid in step["paid"]:
                profile_id = rules.profile_of(paid)
                if len(rules.profiles[profile_id]["features"]) > 1:
                    if (kit["id"], step["id"], profile_id) not in PHASES:
                        raise ValueError(f"fase {kit['id']}/{step['id']}: scegli le funzioni di {profile_id} in PHASES")
                    phase[profile_id] = PHASES[(kit["id"], step["id"], profile_id)]
            if phase:
                step["phase"] = phase
    for card in cards:
        position = list(card).index("agent") + 1 if "agent" in card else len(card)
        rest = {key: value for key, value in card.items() if key != "functions"}
        items = list(rest.items())
        card.clear()
        card.update(items[:position] + [("functions", functions[rest["id"]])] + items[position:])
    args.catalog.write_text(dump(cards), encoding="utf-8")
    args.defs.write_text(dump(defs), encoding="utf-8")
    counts = {key: sum(len(functions[card][key]) for card in functions) for key in ("compare", "kit", "find")}
    print(f"schede {len(cards)}; voci scritte nelle schede: {counts}")
    return 0


def cmd_assorbi(args):
    """Porta nelle schede le evidenze di un `shifter.json` (profili e funzioni già nelle definizioni), funzione per funzione: non toglie mai quelle che la scheda ha già."""
    cards = read(args.catalog)
    index = {card["id"]: card for card in cards}
    defs = read(args.defs)
    profiles = {profile["id"]: {feature["id"] for feature in profile["features"]} for profile in defs["shifter"]["profiles"]}
    changed = []
    for profile in read(args.shifter)["profiles"]:
        if profile["id"] not in profiles:
            raise ValueError(f"profilo sconosciuto {profile['id']}: va prima in funzioni.json")
        for candidate in profile["candidates"]:
            if candidate["app_id"] not in index:
                raise ValueError(f"l'app {candidate['app_id']} non è nel catalogo")
            unknown = set(candidate["evidence"]) - profiles[profile["id"]]
            if unknown:
                raise ValueError(f"{profile['id']}/{candidate['app_id']}: funzioni sconosciute {sorted(unknown)}")
            for feature, item in candidate["evidence"].items():
                bad = item.get("state") not in ("supported", "partial", "unsupported", "unverified") or not str(item.get("source", "")).startswith("https://") \
                    or not {"it", "en"} <= set(item.get("note", {}))
                if bad:
                    raise ValueError(f"{profile['id']}/{candidate['app_id']}/{feature}: evidenza malformata (state, source https, note it/en)")
            entries = index[candidate["app_id"]]["functions"]["compare"]
            entry = next((item for item in entries if item["profile"] == profile["id"]), None)
            if entry is None and candidate["evidence"]:
                entries.append({"profile": profile["id"], "evidence": candidate["evidence"]})
                changed.append((profile["id"], candidate["app_id"]))
            elif entry is not None:
                # Per funzione: una snapshot più vecchia o più corta non toglie evidenze che la scheda ha già.
                merged = {**entry["evidence"], **candidate["evidence"]}
                if merged != entry["evidence"]:
                    entry["evidence"] = merged
                    changed.append((profile["id"], candidate["app_id"]))
    args.catalog.write_text(dump(cards), encoding="utf-8")
    print(f"evidenze portate nelle schede: {len(changed)}", *[f"  {profile}/{app}" for profile, app in changed], sep="\n")
    return 0


def pairs_of(files):
    shifter = {(profile["id"], candidate["app_id"]): candidate["evidence"] for profile in files["shifter"]["profiles"] for candidate in profile["candidates"]}
    kits = {(kit["id"], step["id"], option["app"]): option for kit in files["kits"]["kits"] for step in kit["steps"] for option in step["options"]}
    find = {(intent["id"], app["id"]): app for intent in files["find"]["intents"] for app in intent["apps"]}
    return shifter, kits, find


def cmd_confronta(args):
    before = {key: git_json(args.rev, name) for key, name in OUTPUTS.items()}
    after = {key: read(args.out_dir / name) for key, name in OUTPUTS.items()}
    (b_shifter, b_kits, b_find), (a_shifter, a_kits, a_find) = pairs_of(before), pairs_of(after)
    cards = {card["id"]: card for card in read(args.catalog)}
    report = {
        "shifter": {"coppie_prima": len(b_shifter), "coppie_dopo": len(a_shifter), "perse": sorted(map(list, b_shifter.keys() - a_shifter.keys())),
                    "nuove_senza_evidenze": len([key for key in a_shifter.keys() - b_shifter.keys() if not a_shifter[key]]),
                    "nuove_con_evidenze": len([key for key in a_shifter.keys() - b_shifter.keys() if a_shifter[key]]),
                    "evidenze_cambiate": len([key for key in b_shifter.keys() & a_shifter.keys() if b_shifter[key] != a_shifter[key]])},
        "trova_app": {"coppie_prima": len(b_find), "coppie_dopo": len(a_find), "perse": sorted(map(list, b_find.keys() - a_find.keys())),
                      "nuove": sorted(map(list, a_find.keys() - b_find.keys())),
                      "testi_cambiati": len([key for key in b_find.keys() & a_find.keys() if b_find[key] != a_find[key]])},
        "kit": {"opzioni_prima": len(b_kits), "opzioni_dopo": len(a_kits), "nuove": sorted(map(list, a_kits.keys() - b_kits.keys())),
                "testi_cambiati": len([key for key in b_kits.keys() & a_kits.keys() if b_kits[key] != a_kits[key]]), "uscite": []},
    }
    for key in sorted(b_kits.keys() - a_kits.keys()):
        kept = [entry for entry in cards[key[2]]["functions"]["kit"] if (entry["kit"], entry["step"]) == key[:2]]
        report["kit"]["uscite"].append({"fase": f"{key[0]}/{key[1]}", "app": key[2], "testo_nella_scheda": bool(kept) and kept[0]["use"] == b_kits[key]["use"] and kept[0]["source"] == b_kits[key]["source"]})
    steps = {}
    for kit in before["kits"]["kits"]:
        for step in kit["steps"]:
            steps[(kit["id"], step["id"])] = [len(step["options"]), 0]
    for kit in after["kits"]["kits"]:
        for step in kit["steps"]:
            steps[(kit["id"], step["id"])][1] = len(step["options"])
    report["kit"]["fasi_cambiate"] = [{"fase": "/".join(key), "prima": value[0], "dopo": value[1]} for key, value in steps.items() if value[0] != value[1]]
    report["kit"]["fasi_vuote_o_con_una_opzione_dopo"] = [{"fase": "/".join(key), "prima": value[0], "dopo": value[1]} for key, value in steps.items() if value[1] <= 1 < value[0]]
    for part in ("kits", "shifter", "find"):
        other_before = {key: value for key, value in before[part].items() if key not in ("kits", "profiles", "intents")}
        other_after = {key: value for key, value in after[part].items() if key not in ("kits", "profiles", "intents")}
        report.setdefault("altro_invariato", {})[part] = other_before == other_after
    print(json.dumps(report, ensure_ascii=False, indent=2))
    return 0


def cmd_senza_profilo(args):
    """I prodotti in `alternatives` senza profilo SHIFTER, con le app che li nominano: da qui parte chi scrive i profili nuovi."""
    cards = read(args.catalog)
    rules = Rules(cards, read(args.defs))
    products = {}
    for card in cards:
        for alternative in card["alternatives"]:
            if normalize(alternative) not in rules.names:
                entry = products.setdefault(normalize(alternative), {"product": alternative, "apps": []})
                entry["apps"].append(card["id"])
    without = [card["id"] for card in cards if card["alternatives"] and not any(normalize(a) in rules.names for a in card["alternatives"])]
    report = {"apps_con_alternative": sum(1 for card in cards if card["alternatives"]), "apps_solo_prodotti_senza_profilo": len(without),
              "prodotti_senza_profilo": len(products), "prodotti": sorted(products.values(), key=lambda item: (-len(item["apps"]), item["product"].lower()))}
    print(json.dumps(report, ensure_ascii=False, indent=2))
    return 0


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--catalog", type=Path, default=CATALOG)
    parser.add_argument("--defs", type=Path, default=DEFS)
    parser.add_argument("--out-dir", type=Path, default=CORE)
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("genera").set_defaults(run=cmd_genera)
    sub.add_parser("verifica").set_defaults(run=cmd_verifica)
    migra = sub.add_parser("migra")
    where = migra.add_mutually_exclusive_group(required=True)
    where.add_argument("--from-git")
    where.add_argument("--from-dir", type=Path)
    migra.add_argument("--force", action="store_true")
    migra.set_defaults(run=cmd_migra)
    assorbi = sub.add_parser("assorbi", help="porta nelle schede le evidenze di uno shifter.json (per esempio quello di una snapshot di aggiorna_release.py)")
    assorbi.add_argument("shifter", type=Path)
    assorbi.set_defaults(run=cmd_assorbi)
    sub.add_parser("senza-profilo").set_defaults(run=cmd_senza_profilo)
    confronta = sub.add_parser("confronta")
    confronta.add_argument("rev")
    confronta.set_defaults(run=cmd_confronta)
    args = parser.parse_args(argv)
    return args.run(args)


if __name__ == "__main__":
    sys.exit(main())
