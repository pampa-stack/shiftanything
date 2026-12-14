"""Genera schede bilingui di redazione dai candidati JSONL di #575."""
import argparse
import hashlib
import json
import re
import unicodedata
from collections import Counter
from datetime import date
from pathlib import Path
from urllib.parse import quote, urlsplit

from agente_schema import write_atomic
from catalogo_remoto import Refused, no_duplicate_keys

GROUPS = {
    "lavoro-documenti": ("ufficio", "note", "progetti", "comm"),
    "creativita": ("foto", "design", "video", "voce"),
    "ai-sviluppo": ("agenti", "sviluppo", "re"),
    "sistema-infrastruttura": ("sistema", "backup", "rete", "vpn", "infra", "sic"),
    "impresa": ("contabilita", "crm", "marketing", "ecommerce"),
    "tecnica-apprendimento": ("dati", "architettura", "gis", "accessibilita", "didattica"),
}
CATEGORY_GROUP = {category: group for group, categories in GROUPS.items() for category in categories}
REPO = re.compile(r"https://github\.com/[a-zA-Z0-9-]{1,39}/[a-zA-Z0-9._-]{1,100}")
SPDX = re.compile(r"[A-Za-z0-9.+() -]{1,160}")
PROPRIETARY = "LicenseRef-Proprietary"
SYSTEM = re.compile(r"(macos|linux|windows|freebsd)/(arm64|x64)")
SOURCES = {
    "homebrew": ("BSD-2-Clause", "https://formulae.brew.sh/cask/"),
    "winget": ("MIT", "https://github.com/microsoft/winget-pkgs/tree/HEAD/manifests/"),
    "flathub": ("CC0-1.0", "https://flathub.org/apps/"),
}
LANGUAGES = ("it", "en")
PRICE = {
    "free": ("Gratuita.", "Free of charge."),
    "freemium": ("Piano gratuito disponibile.", "A free plan is available."),
    "paid": ("A pagamento.", "Paid software."),
    "unknown": ("Prezzo da verificare.", "Pricing needs verification."),
}


def localized(it, en):
    return {"it": it, "en": en}


def clean_text(value, limit):
    if (
        not isinstance(value, str) or not value.strip() or len(value.encode()) > limit
        or any(unicodedata.category(char).startswith("C") or char in "<>\u2028\u2029" for char in value)
    ):
        raise ValueError("testo assente, troppo lungo o non valido")
    return value.strip()


def https(value):
    if not isinstance(value, str) or len(value) > 300 or re.search(r'[^A-Za-z0-9._~:/?#=&+%\-]', value):
        return None
    try:
        parsed = urlsplit(value)
    except ValueError:
        return None
    if parsed.scheme == "https" and re.fullmatch(r"[a-zA-Z0-9.-]+\.[a-zA-Z]{2,63}", parsed.netloc):
        return value
    return None


def rules():
    for line in Path(__file__).with_suffix(".tsv").read_text(encoding="utf-8").splitlines():
        if line and not line.startswith("#"):
            category, pattern, it, en, audience_it, audience_en = line.split("\t")
            yield re.compile(rf"\b(?:{pattern})\b", re.IGNORECASE), {
                "category": category, "description": localized(it, en), "audience": localized(audience_it, audience_en)
            }


def source_copy(candidate, source, source_id, taxonomy):
    text = candidate.get("testo_fonte")
    allowed = SOURCES.get(source)
    if not isinstance(text, str) or not text or not allowed or allowed[0] != candidate.get("licenza_metadati"):
        raise ValueError("servono un sommario con licenza ammessa o un testo originale")
    # Le parole dopo queste espressioni descrivono una dipendenza, non l'app.
    subject = re.split(r"\b(?:that works with|compatible with|inspired by)\b", text, maxsplit=1, flags=re.I)[0]
    matches = [copy for pattern, copy in taxonomy if pattern.search(subject)]
    if not matches or len({copy["category"] for copy in matches}) > 1:
        raise ValueError("sommario senza una categoria univoca")
    if source == "winget" and re.fullmatch(r"[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)+", source_id):
        url = allowed[1] + source_id[0].lower() + "/" + source_id.replace(".", "/")
    else:
        url = allowed[1] if source == "winget" else allowed[1] + quote(source_id, safe="")
    return matches[0], {"source": source, "id": source_id, "license": allowed[0], "url": url}


# AppStream uses the freedesktop.org desktop category vocabulary. These
# Italian descriptions are used when the licensed MetaInfo has no Italian summary.
FLATHUB_CATEGORIES = {
    "Audio": ("voce", "Applicazione desktop per lavorare con l’audio."),
    "AudioVideo": ("video", "Applicazione desktop per riprodurre o elaborare contenuti multimediali."),
    "Development": ("sviluppo", "Strumento desktop per lo sviluppo software."),
    "Education": ("didattica", "Applicazione desktop per l’apprendimento."),
    "Game": ("didattica", "Gioco per desktop."),
    "Graphics": ("design", "Applicazione desktop per lavorare con contenuti grafici."),
    "Network": ("rete", "Applicazione desktop per servizi di rete."),
    "Office": ("ufficio", "Applicazione desktop per il lavoro d’ufficio."),
    "Science": ("dati", "Applicazione desktop per attività scientifiche."),
    "Settings": ("sistema", "Strumento desktop per configurare il sistema."),
    "System": ("sistema", "Strumento desktop per la gestione del sistema."),
    "Utility": ("sistema", "Utilità per il desktop."),
    "Video": ("video", "Applicazione desktop per lavorare con i video."),
}


def flathub_copy(candidate, source_id, taxonomy):
    if candidate.get("licenza_metadati") != "CC0-1.0":
        raise ValueError("serve un sommario AppStream CC0")
    english = clean_text(candidate.get("testo_fonte"), 400)
    categories = candidate.get("categorie_appstream", [])
    specific = [item for item in categories if item not in {"AudioVideo", "Utility", "Settings"}]
    category, fallback = next((FLATHUB_CATEGORIES[item] for item in specific + categories
                               if item in FLATHUB_CATEGORIES), (None, None))
    try:
        rewritten, credit = source_copy(candidate, "flathub", source_id, taxonomy)
    except ValueError:
        rewritten = None
        credit = {"source": "flathub", "id": source_id, "license": "CC0-1.0",
                  "url": SOURCES["flathub"][1] + quote(source_id, safe="")}
    if rewritten:
        category = rewritten["category"]
        fallback = rewritten["description"]["it"]
    if not category:
        raise ValueError("sommario senza una categoria univoca")
    italian = candidate.get("sommario_it") or fallback
    return category, localized(clean_text(italian, 400), english), credit


def normalized(text):
    return " ".join(re.findall(r"[^\W_]+", unicodedata.normalize("NFKC", text).casefold()))


def pieces(text):
    yield normalized(text)
    for part in re.split(r"[\n.!?]+", text):
        yield normalized(part)


def prevent_copy(card_text, references):
    originals, reference_parts = [], set()
    for reference in references:
        if isinstance(reference, str) and reference.strip():
            original = re.sub(r"!?\[([^\]]+)\]\([^)]*\)", r"\1", reference)
            originals.append(f" {normalized(original)} ")
            reference_parts.update(pieces(original))
    for text in card_text:
        for part in filter(None, pieces(text)):
            if part in reference_parts or (len(part.split()) >= 3 and any(
                f" {part} " in original for original in originals
            )):
                raise ValueError("testo coincidente con una fonte")


def availability(identity, repo, esiti, licence):
    if licence == PROPRIETARY:
        return {
            "status": "excluded", "checked_systems": [], "install_systems": [],
            "text": localized(
                "La versione distribuita ha una licenza proprietaria. Esclusa dal catalogo e da Solo Repo.",
                "The distributed version has a proprietary license. Excluded from the catalog and Repo.",
            ),
        }
    results = esiti.get("results", {}).get(identity, {}).get("systems", {})
    offered, passed = [], []
    for system, result in results.items():
        if SYSTEM.fullmatch(system) and result and result.get("passes") is True:
            passed.append(system)
            if result.get("offered") is True:
                offered.append(system)
    if passed:
        message = ("Usa Installa su un sistema indicato.", "Use Install on a listed system.") if offered else (
            "Il pacchetto supera i controlli. Apri il sito o il repository per scaricarlo.",
            "The package passed checks. Open the website or repository to download it.",
        )
        status = "catalog"
    elif repo and identity in esiti.get("repo_ids", ()):
        status = "repo"
        message = ("Solo Repo. Nessun pacchetto installabile dal launcher. Apri il repository.",
                   "Repo only. The launcher has no installable package. Open the repository.")
    else:
        status = "pending"
        message = ("Installazione in verifica.", "Installation is pending verification.")
    return {"status": status, "checked_systems": sorted(passed), "install_systems": sorted(offered),
            "text": localized(*message)}


def card(candidate, source, source_id, editorial, esiti, exclusion, taxonomy):
    identity = f"{source}:{source_id}"
    name = clean_text(candidate["nome"], 100)
    repo = candidate.get("repo")
    if not isinstance(repo, str) or not REPO.fullmatch(repo) or repo.rsplit("/", 1)[-1] in (".", ".."):
        repo = None
    homepage = https(candidate.get("homepage"))
    if not (repo or homepage):
        raise ValueError("manca un link HTTPS al progetto")
    entry = editorial.get(identity, {})
    license_evidence = entry.get("release_license")
    licence = candidate.get("licenza")
    if license_evidence is not None:
        tag = clean_text(license_evidence.get("tag"), 160)
        if tag != (candidate.get("ultima_release") or {}).get("tag"):
            raise ValueError("la licenza revisionata non corrisponde alla versione del pacchetto")
        if not https(license_evidence.get("source")):
            raise ValueError("manca la fonte della licenza revisionata")
        licence = license_evidence.get("license")
    if not isinstance(licence, str) or not SPDX.fullmatch(licence) or licence.upper() in {
        "NONE", "NOASSERTION", "UNKNOWN", "UNLICENSED",
    }:
        if license_evidence is not None:
            raise ValueError("licenza revisionata non valida")
        licence = None

    authored = "description" in entry
    copy, credit = (entry, None) if authored else source_copy(candidate, source, source_id, taxonomy)
    refs = exclusion.get(repo.lower(), {}) if repo else {}
    reference_keys = ("readme", "github_description")
    checked = all(key in refs and (refs[key] is None or isinstance(refs[key], str)) for key in reference_keys)
    if repo and authored and not checked:
        raise ValueError("mancano i riferimenti GitHub per il testo originale")
    category = copy["category"]
    fields = {field: {lang: clean_text(copy[field][lang], limit) for lang in LANGUAGES}
              for field, limit in (("description", 400), ("audience", 240))}
    prevent_copy(
        (text for pair in fields.values() for text in pair.values()),
        (candidate.get("testo_fonte"), refs.get("readme"), refs.get("github_description")),
    )
    price = entry.get("price", "free" if licence == "freeware" else "unknown")
    if "price" in entry and not https(entry.get("price_source")):
        raise ValueError("manca la fonte del prezzo")
    updated = copy.get("updated", candidate.get("ultimo_aggiornamento"))
    if updated is not None and date.fromisoformat(updated).isoformat() != updated:
        raise ValueError("data di aggiornamento non valida")
    stars = candidate.get("stelle")
    stars = stars if type(stars) is int and 0 <= stars <= 2**53 - 1 else None
    stage = availability(identity, repo, esiti, licence)
    repo_blockers = []
    if stage["status"] == "repo":
        if stars is None or licence is None or len(licence) > 80:
            repo_blockers.append("licenza o stelle mancanti per il feed Repo")
        if not checked:
            repo_blockers.append("confronto GitHub mancante")
        if price != "free":
            repo_blockers.append("gratuità richiesta dal feed Repo da confermare")
    return {
        "fonte": source, "id_fonte": source_id, "nome": name, "repo": repo, "homepage": homepage,
        "licenza": licence,
        **({"license_evidence": license_evidence} if license_evidence is not None else {}),
        "stelle": stars, "category": category, "category_group": CATEGORY_GROUP[category],
        "language": clean_text(copy.get("language", candidate.get("linguaggio") or "—"), 80), "updated": updated,
        **fields, "attribution": credit,
        "price": {"status": price, "text": localized(*PRICE[price]), "source": entry.get("price_source")},
        "availability": stage, "repo_blockers": repo_blockers,
    }


def jsonl(rows):
    return "".join(json.dumps(row, ensure_ascii=False, sort_keys=True) + "\n" for row in rows)


def run(files, editorial, esiti, exclusion):
    taxonomy = list(rules())
    cards, skipped, seen = [], [], set()
    for path in files:
        with path.open(encoding="utf-8") as handle:
            for number, line in enumerate(handle, 1):
                if not line.strip():
                    continue
                try:
                    candidate = json.loads(line, object_pairs_hook=no_duplicate_keys)
                    source = clean_text(candidate["fonte"], 200)
                    source_id = clean_text(candidate["id_fonte"], 200)
                    identity = f"{source}:{source_id}"
                    if identity in seen:
                        raise ValueError("identificativo candidato duplicato")
                    seen.add(identity)
                    cards.append(card(candidate, source, source_id, editorial, esiti, exclusion, taxonomy))
                except (AttributeError, KeyError, TypeError, ValueError, Refused) as error:
                    skipped.append({"file": path.name, "line": number, "reason": str(error)})
    cards.sort(key=lambda entry: (entry["fonte"], entry["id_fonte"]))
    sample = sorted(cards, key=lambda entry: hashlib.sha256(
        f'{entry["fonte"]}:{entry["id_fonte"]}'.encode()
    ).digest())[:50]
    report = {
        "cards": len(cards), "candidates": len(cards) + len(skipped), "sample": len(sample),
        "sample_sha256": hashlib.sha256(jsonl(sample).encode()).hexdigest(),
        "github_comparisons": sum(all(exclusion.get(entry["repo"].lower(), {}).get(key)
                                      for key in ("readme", "github_description"))
                                  for entry in cards if entry["repo"]),
        "categories": dict(Counter(entry["category_group"] for entry in cards)),
        "availability": dict(Counter(entry["availability"]["status"] for entry in cards)),
        "price": dict(Counter(entry["price"]["status"] for entry in cards)),
        "repo_blocked": sum(bool(entry["repo_blockers"]) for entry in cards),
        "skipped": skipped,
    }
    return cards, sample, report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("candidati", nargs="+", type=Path, help="JSONL del giro #575")
    parser.add_argument("--redazione", type=Path, help="JSON di testi originali per fonte:id_fonte")
    parser.add_argument("--esiti", type=Path, help="referto JSON del controllo #576")
    parser.add_argument("--confronti", type=Path, help="JSON per repo con README e descrizione GitHub da escludere")
    parser.add_argument("--out", type=Path, required=True, help="cartella di staging")
    args = parser.parse_args()
    try:
        inputs = [json.loads(path.read_text(encoding="utf-8"), object_pairs_hook=no_duplicate_keys) if path else {}
                  for path in (args.redazione, args.esiti, args.confronti)]
        cards, sample, report = run(args.candidati, *inputs)
        args.out.mkdir(parents=True, exist_ok=True)
        write_atomic(args.out / "schede.jsonl", jsonl(cards))
        write_atomic(args.out / "campione.jsonl", jsonl(sample))
        write_atomic(args.out / "rapporto.json", json.dumps(report, ensure_ascii=False, indent=2) + "\n")
    except (OSError, ValueError, Refused) as error:
        parser.exit(1, f"{error}\n")
    print(f'{report["cards"]} schede, {len(report["skipped"])} da redigere, {report["sample"]} nel campione')
    return 0 if cards else 1


if __name__ == "__main__":
    raise SystemExit(main())
