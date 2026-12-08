"""Trova le schede del catalogo senza nessuna app da installare e le segna come «repo».

Una scheda «repo» (`"delivery": "repo"`) mostra il link al repository, le stelle e la descrizione, mai «Installa».
Una scheda con `"repo_on": ["macos", ...]` è «repo» solo su quei sistemi (un server che il launcher avvia su Linux è
solo un repository su un Mac): l'altra metà della scheda e le prove per sistema restano com'erano.

    python3 tools/schede_repo.py propose [--json]   # elenca le proposte con il motivo; non scrive nulla
    python3 tools/schede_repo.py apply              # applica solo quelle con motivo chiaro (`clear`) e quelle dell'elenco scritto a mano
    python3 tools/schede_repo.py check              # esce 1 se una scheda con motivo chiaro non è ancora «repo», o se una «repo» ha una prova

Motivi (codice → cosa si è letto nei dati della scheda, mai un giudizio):
- `server_senza_pacchetto` (chiaro): consegna `self-hosted`, rilascio letto con zero pacchetti per ogni sistema,
  nessun canale (Flathub, winget, brew…), nessuna verifica in `verified-platforms.json`, nessun sistema documentato.
- `app_senza_pacchetto` (solo proposta): consegna `desktop` con rilascio letto e zero pacchetti. Può avere una finestra
  (Ghidra, Shutter Encoder): non è un repository, manca solo la ricetta.
- `server_con_sistema_documentato` (solo proposta): come `server_senza_pacchetto` ma con un sistema documentato dal progetto.
- `rilascio_non_letto` (solo proposta): nessun dato sul rilascio, non si può dire che non ci sia un pacchetto.
Le schede dell'elenco `A_MANO` hanno il motivo scritto con la ricevuta che lo prova.
"""

import argparse
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CARDS = ROOT / "crates" / "core" / "curated.json"
VERIFIED = ROOT / "apps" / "shiftanything-tauri-proof" / "verified-platforms.json"
SYSTEMS = ("macos", "windows", "linux", "freebsd")

# Schede decise a mano, sistema per sistema, con la ricevuta (relativa alla radice) che dice cosa c'è su ogni sistema.
A_MANO = {
    "adguard-home": {
        "delivery": "repo",
        "reason": "Il pacchetto di ogni sistema è un programma da riga di comando senza finestra e la prima partenza chiede l'amministratore: "
        "il launcher non lo avvia (mai come amministratore). Nessuna verifica su nessun sistema.",
        "receipt": "docs/verification/cicli-mac-026/parte-5/candidate-residue.tsv",
    },
    "syncthing": {
        "delivery": "repo",
        "reason": "Gli archivi di ogni sistema contengono solo il programma da riga di comando, senza app. L'app per Mac è un'altra scheda "
        "(syncthing-macos). Nessuna verifica su nessun sistema.",
        "receipt": "docs/verification/cicli-mac-026/parte-4/receipts/syncthing.json",
    },
    "vibe-kanban": {
        "delivery": "repo",
        "reason": "Gli archivi sono un programma da riga di comando che apre una pagina locale, senza app (nessun bundle sul Mac). Nessuna verifica.",
        "receipt": "docs/verification/cicli-mac-026/parte-4/receipts/vibe-kanban.json",
    },
    "certimate": {
        "repo_on": ["macos", "windows"],
        "reason": "Verificata su Linux x64 come servizio (il launcher lo avvia su 127.0.0.1): quella prova resta. Su Mac e Windows il pacchetto è un "
        "programma da riga di comando senza app e il launcher avvia servizi solo su Linux.",
        "receipt": "docs/verification/cicli-linux-linux-e-2/certimate",
    },
    "silverbullet": {
        "repo_on": ["macos", "windows"],
        "reason": "Verificata su Linux x64 come servizio (127.0.0.1): quella prova resta. Su Mac il pacchetto è un programma da riga di comando "
        "senza app (nessun bundle); su Windows il launcher non avvia servizi.",
        "receipt": "docs/verification/cicli-mac-026/parte-4/receipts/silverbullet.json",
    },
}
# Controllate e lasciate come sono: sul Mac hanno un'app, manca la firma, non il pacchetto.
LASCIATE = {
    "linux-command-library": "Il pacchetto Mac ha LinuxCommandLibrary.app; manca la firma Developer ID valida (receipts/linux-command-library.json). Verificata su Linux e Windows.",
    "textgen": "Il pacchetto Mac ha Electron.app; manca la firma Developer ID valida (receipts/textgen.json). Verificata su Linux.",
}


def verified_ids():
    data = json.loads(VERIFIED.read_text(encoding="utf-8"))
    return {i for archs in data.values() for ids in archs.values() for i in ids}


def classify(card, verified):
    """(codice, chiaro) per una scheda che oggi non è repo e non ha nessun pacchetto installabile; altrimenti None."""
    if card["delivery"] == "repo" or card["id"] in verified or card.get("distribution"):
        return None
    release = card.get("release")
    if release is None:
        return ("rilascio_non_letto", False)
    if release.get("packages"):
        return None
    if card["delivery"] == "desktop":
        return ("app_senza_pacchetto", False)
    if card["delivery"] != "self-hosted":
        return None
    if card.get("platform_support"):
        return ("server_con_sistema_documentato", False)
    return ("server_senza_pacchetto", True)


REASONS = {
    "server_senza_pacchetto": "server: rilascio letto con zero pacchetti per ogni sistema, nessun canale, nessuna verifica",
    "app_senza_pacchetto": "app desktop senza pacchetto: la ricetta manca, ma l'app può avere una finestra",
    "server_con_sistema_documentato": "server senza pacchetto, ma il progetto documenta almeno un sistema",
    "rilascio_non_letto": "nessun dato sul rilascio: non si può dire che non ci sia un pacchetto",
}


def proposals(cards, verified):
    out = []
    for card in cards:
        manual = A_MANO.get(card["id"])
        if manual:
            done = ("delivery" in manual and card["delivery"] == "repo") or ("repo_on" in manual and card.get("repo_on") == manual["repo_on"])
            out.append({"id": card["id"], "code": "a_mano", "clear": True, "applied": done, "reason": manual["reason"]})
            continue
        found = classify(card, verified)
        if found:
            out.append({"id": card["id"], "code": found[0], "clear": found[1], "applied": False, "reason": REASONS[found[0]]})
    return out


def with_repo_on(card, systems):
    """La scheda con `repo_on` subito dopo `delivery`, come le altre chiavi della sua famiglia."""
    out = {}
    for key, value in card.items():
        if key == "repo_on":
            continue
        out[key] = value
        if key == "delivery":
            out["repo_on"] = systems
    return out


def apply(cards, verified):
    changed = []
    for at, card in enumerate(cards):
        manual = A_MANO.get(card["id"])
        if manual and "delivery" in manual:
            if card["delivery"] != "repo":
                cards[at] = card = {**card, "delivery": "repo"}
                changed.append(card["id"])
        elif manual:
            if card.get("repo_on") != manual["repo_on"]:
                cards[at] = with_repo_on(card, manual["repo_on"])
                changed.append(card["id"])
        else:
            found = classify(card, verified)
            if found and found[1]:
                cards[at] = {**card, "delivery": "repo"}
                changed.append(card["id"])
    return changed


def problems(cards, verified):
    """Cosa non torna: una scheda chiara non ancora repo; una repo con una prova; un sistema sbagliato in `repo_on`."""
    bad = []
    proven = json.loads(VERIFIED.read_text(encoding="utf-8"))
    for card in cards:
        found = classify(card, verified)
        if found and found[1]:
            bad.append(f"{card['id']}: {REASONS[found[0]]}, ma non è «repo»")
        if card["delivery"] == "repo" and (card["id"] in verified):
            bad.append(f"{card['id']}: è «repo» ma ha una verifica")
        for system in card.get("repo_on", []):
            if system not in SYSTEMS:
                bad.append(f"{card['id']}: sistema sconosciuto in repo_on: {system}")
            if card["id"] in {i for ids in proven.get(system, {}).values() for i in ids}:
                bad.append(f"{card['id']}: è «repo» su {system} ma lì ha una verifica")
        if card.get("repo_on") and card["delivery"] == "repo":
            bad.append(f"{card['id']}: ha `repo_on` ma è già «repo» ovunque")
    for known in A_MANO.keys() | LASCIATE.keys():
        if known not in {card["id"] for card in cards}:
            bad.append(f"{known}: nell'elenco a mano ma non nel catalogo")
    return bad


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("command", choices=["propose", "apply", "check"])
    parser.add_argument("--json", action="store_true")
    parser.add_argument("--cards", type=Path, default=CARDS)
    args = parser.parse_args(argv)
    cards = json.loads(args.cards.read_text(encoding="utf-8"))
    verified = verified_ids()
    if args.command == "propose":
        found = proposals(cards, verified)
        if args.json:
            print(json.dumps(found, ensure_ascii=False, indent=2))
        else:
            for item in found:
                state = "applicata" if item["applied"] else ("da applicare" if item["clear"] else "solo proposta")
                print(f"{item['id']}\t{item['code']}\t{state}\t{item['reason']}")
        return 0
    if args.command == "apply":
        changed = apply(cards, verified)
        args.cards.write_text(json.dumps(cards, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        print(f"{len(changed)} schede cambiate")
        for card_id in changed:
            print(card_id)
        return 0
    bad = problems(cards, verified)
    for line in bad:
        print(line, file=sys.stderr)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
