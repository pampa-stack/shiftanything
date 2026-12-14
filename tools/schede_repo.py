"""Seleziona progetti GitHub attivi e prepara le schede per catalogo_repo.py."""

import argparse
import hashlib
import json
import re
from collections import Counter
from datetime import date
from itertools import chain
from pathlib import Path
from urllib.error import HTTPError, URLError
from urllib.parse import quote

import catalogo_repo
import controllo_github
import importatore_fonti
import schede_importate
import standard_installabile as standard
from agente_schema import write_atomic

ROOT = catalogo_repo.ROOT
METADATA = """nameWithOwner name description pushedAt isArchived isFork
stargazerCount licenseInfo{spdxId} primaryLanguage{name}
repositoryTopics(first:20){nodes{topic{name}}}"""
SEARCH = ("repositoryCount pageInfo {hasNextPage endCursor} "
          "nodes {... on Repository {" + METADATA + "}}")
# La licenza riguarda il codice del repository, non servizi o edizioni esterne.
FREE = {
    "0BSD", "AGPL-3.0", "AGPL-3.0-only", "Apache-2.0", "Artistic-2.0", "BSD-2-Clause",
    "BSD-3-Clause", "BSL-1.0", "CC0-1.0", "EPL-1.0", "EPL-2.0", "GPL-2.0", "GPL-2.0-only",
    "GPL-3.0", "GPL-3.0-only", "ISC", "LGPL-2.1", "LGPL-2.1-only", "LGPL-3.0",
    "LGPL-3.0-only", "MIT", "MPL-2.0", "Unlicense", "Zlib",
}
AWESOME = re.compile(r"(?:^|[-_])awesome(?:[-_]|$)", re.I)
README_FIELDS = ("README.md", "README.rst", "README", "readme.md", ".github/README.md", "docs/README.md")
COLLECTION = re.compile(r"\b(?:curated list|collection of (?:links|resources|papers)|list of awesome|"
                        r"documents,\s*papers and codes?|penetration testing|exploitation framework|exploit collection)\b", re.I)


def cutoff(today):
    return today.replace(year=today.year - 2, day=28 if (today.month, today.day) == (2, 29) else today.day)


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def taxa():
    """Regole di classificazione; le righe di riserva (categoria con «~») valgono solo se nessuna regola primaria combacia."""
    tsv = Path(__file__).with_suffix(".tsv")
    for path in (tsv, *sorted(tsv.parent.glob(tsv.stem + "_*.tsv"))):
        for line in path.read_text(encoding="utf-8").splitlines():
            if line and not line.startswith("#"):
                category, pattern, it, en, who_it, who_en = line.split("\t")
                tier = category.startswith("~")
                yield (re.compile(rf"\b(?:{pattern})\b" if pattern.isascii() else pattern, re.I), category.lstrip("~"), (it, en), (who_it, who_en), tier)


def reviewed_copy():
    path = ROOT / "data/repo/revisione.tsv"
    copy = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        if line and not line.startswith("#"):
            repo, category, it, en, who_it, who_en = line.split("\t")
            copy[repo.lower()] = category, (it, en), (who_it, who_en)
    return copy


def search_page(client, directory, today, low, high, page, cursor):
    path = directory / f"search-{low}-{high}-{page}.json"
    if not path.exists():
        query = json.dumps(f"stars:{low}..{high} pushed:>={cutoff(today)} archived:false sort:stars-desc")
        data, errors = client._read([f"search(type:REPOSITORY, query:{query}, first:100, "
                                     f"after:{json.dumps(cursor)}) {{{SEARCH}}}"])
        if errors or not data.get("search"):
            raise ValueError(f"ricerca GitHub incompleta per {low}–{high}, pagina {page + 1}")
        standard.write_json(path, data["search"])
    return read(path)


def search_index(client, directory, today, low, high):
    first = search_page(client, directory, today, low, high, 0, None)
    if first["repositoryCount"] > 1000:
        if low == high:
            raise ValueError(f"più di 1.000 risultati con {low} stelle")
        middle = (low + high) // 2
        yield from search_index(client, directory, today, middle + 1, high)
        yield from search_index(client, directory, today, low, middle)
        return
    result = first
    for page in range(10):
        yield from result["nodes"]
        info = result["pageInfo"]
        if not info["hasNextPage"]:
            return
        if page < 9:
            result = search_page(client, directory, today, low, high, page + 1, info["endCursor"])
    raise ValueError(f"risultati GitHub troncati per {low}–{high}")


def ecos_index(cache, today, pages):
    base = importatore_fonti.ECOS.format("repos") + "hosts/GitHub/repositories"
    url = f"{base}?sort=stargazers_count&order=desc&fork=false&archived=false"
    for row in importatore_fonti.pagine(cache, url, pages):
        if (row.get("stargazers_count", 0) > 1000
                and cutoff(today).isoformat() <= (row.get("pushed_at") or "")[:10] <= today.isoformat()
                and (candidate := importatore_fonti.da_repo("ecosyste-repos", row))):
            yield candidate["repo"].removeprefix("https://github.com/")


def github_meta(client, names):
    names = list(dict.fromkeys(names))
    for start in range(0, len(names), 50):
        group = names[start:start + 50]
        fields = []
        for i, repo in enumerate(group):
            owner, name = map(json.dumps, repo.split("/"))
            fields.append(f"r{i}:repository(owner:{owner},name:{name}) {{{METADATA}}}")
        data, errors = client._read(fields)
        if any(not e.get("path") or e.get("type") != "NOT_FOUND" for e in errors):
            raise ValueError("metadati GitHub incompleti")
        for node in data.values():
            if isinstance(node, dict) and "nameWithOwner" in node:
                yield node


def matching_ecos(cache, entry):
    repo = quote(entry["id_fonte"], safe="")
    url = importatore_fonti.ECOS.format("repos") + "hosts/GitHub/repositories/" + repo
    try:
        row = cache.opzionale(cache.json, url)
    except (HTTPError, URLError, TimeoutError, ValueError):
        return {"url": url, "status": "unavailable"}
    if not row or (row.get("full_name") or "").lower() != entry["id_fonte"].lower():
        return {"url": url, "status": "different_identity" if row else "missing"}
    return {"url": url, "status": "matched", "stars": row.get("stargazers_count"),
            "pushed": (row.get("pushed_at") or "")[:10]}


def selected(node, today, installed, taxonomy, review=None):
    repo = "https://github.com/" + node["nameWithOwner"]
    license_id = (node.get("licenseInfo") or {}).get("spdxId")
    topics = [row["topic"]["name"] for row in node["repositoryTopics"]["nodes"]]
    description = node.get("description") or ""
    if (not catalogo_repo.REPO.fullmatch(repo) or repo.lower() in installed
            or node["isArchived"] or node["isFork"] or license_id not in FREE
            or node["stargazerCount"] <= 1000 or not cutoff(today).isoformat() <= (node["pushedAt"] or "")[:10] <= today.isoformat()
            or AWESOME.search(node["name"]) or "awesome-list" in topics
            or COLLECTION.search(description)
            or controllo_github.adult_reason({**node, "topics": topics})
            or controllo_github.harmful_reason({**node, "topics": topics})):
        return None
    if review and (copy := review.get(node["nameWithOwner"].lower())):
        return repo, license_id, *copy
    return classify(description, topics, taxonomy) and (repo, license_id, *classify(description, topics, taxonomy))


# Che cosa «è» il progetto secondo le prime parole della descrizione: una libreria si colloca con il codice anche quando
# nomina il dominio (un client Redis, un template per Python), un sistema operativo o un driver con il sistema.
HEAD_KINDS = (
    ("sviluppo", re.compile(
        r"\b(?:librar(?:y|ies)|framework|sdk|toolkit|wrappers?|bindings?|packages?|modules?|crates?|gems?|"
        r"generators?|parsers?|middleware|implementation|abstraction|helpers?|boilerplate|starter|linters?|"
        r"formatters?|compiler|transpiler|bundler|orm|decoder|encoder|runtime|testing|engine|(?:job|task|message) queue|"
        r"cli (?:helper|framework)|command[- ]line (?:interfaces?|parsers?)|"
        r"(?:php|python|node(?:\.js)?|java|\.net|c#|go|rust|ruby|dart|swift|kotlin) (?:object[- ]oriented )?drivers?)s?$", re.I)),
    ("sistema", re.compile(
        r"\b(?:firmware|bootloader|kernel|compositor|window manager|kernel drivers?|hypervisor|distro|"
        r"operating system|filesystem|file system)s?$", re.I)),
)
FOR_LANGUAGE = re.compile(
    r"\b(?:for|in|with) (?:(?:the )?(?:modern |pure )?)(?:go|golang|python|node\.?js|rust|java|\.net|ruby|swift|kotlin|"
    r"c\+\+|php|javascript|typescript|dart|flutter|react|vue|android|jvm|elixir|scala|lua)\b(?! (?:app|apps|users?|devices?|phones?|tv))", re.I)
HEAD_CUT = re.compile(r"[,;:|—–(]|\s[-–—]\s|\.(?:\s|$)|\s(?:for|to|that|which|with|built|based|written|using|on|in|of|by|from|and|"
                      r"powered|made|designed|running|enabling|providing|allows?|lets?|helps?)\s", re.I)
# Peso di una regola nella descrizione secondo la posizione della frase che la nomina, e negli argomenti GitHub.
EARLY, MIDDLE = 40, 100
POINTS = {"early": 4.0, "middle": 3.0, "late": 2.0, "fallback": 1.5}
TOPIC, FALLBACK_TOPIC, TOPICS_CAP, KIND, LANGUAGE, BREADTH = 2.0, 1.0, 3.5, 1.5, 1.0, 0.1
# Gli argomenti su queste categorie spesso nominano lo strumento usato (react, docker), non lo scopo del progetto.
STACK = {"sviluppo": 0.5}
# Accessibilità e backup sono spesso una funzione in più (un'API di accessibilità usata, un backup dei dati): da soli, senza la
# descrizione, gli argomenti non bastano.
FEATURE_TOPICS = {"accessibilita", "backup"}


def topic_support(strong, weak):
    """Il primo argomento che nomina la categoria vale TOPIC, ognuno dei successivi metà; quelli delle regole di riserva poco."""
    return min(TOPICS_CAP, (TOPIC + 0.5 * (strong - 1) if strong else 0.0) + 0.5 * min(weak, 2))


def head_phrase(description):
    text = re.sub(r"^[\W_]+", "", description.strip())
    text = re.sub(r"^(?:an?|the|this|our|my)\s+", "", text, flags=re.I)
    return HEAD_CUT.split(text, maxsplit=1)[0].strip()


def classify(description, topics, taxonomy):
    """Sceglie la categoria che il progetto dichiara di più, non la prima parola che combacia.

    Una regola nella prima frase della descrizione pesa più di una citata in fondo a un elenco di funzioni; ogni argomento
    GitHub che nomina la categoria aggiunge sostegno (le regole di riserva, troppo generiche, valgono metà); chi si
    presenta come libreria, SDK o plugin per un linguaggio va fra gli strumenti per sviluppare e un driver o un firmware nel
    sistema, a meno che altre categorie siano nominate più chiaramente. A parità vince la categoria citata prima.
    """
    spaced = [topic.replace("-", " ") for topic in topics]
    desc_points, strong, weak, order, rules, rules_hit = {}, {}, {}, {}, {}, {}
    for pattern, category, what, who, *tier in taxonomy:
        fallback = bool(tier and tier[0])
        points, position = 0.0, None
        if match := pattern.search(description):
            position = match.start()
            points = POINTS["fallback"] if fallback else POINTS["early" if position < EARLY else "middle" if position < MIDDLE else "late"]
        hits = {i for i, (raw, plain) in enumerate(zip(topics, spaced)) if pattern.search(raw) or pattern.search(plain)}
        if not points and not hits:
            continue
        desc_points[category] = max(desc_points.get(category, 0.0), points)
        if not fallback:
            rules_hit.setdefault(category, set()).add(pattern.pattern)
        (weak if fallback else strong).setdefault(category, set()).update(hits)
        order[category] = min(order.get(category, 10**6), position if position is not None else 10**5)
        if (points, len(hits)) > rules.get(category, ((0, 0), None))[0]:
            rules[category] = (points, len(hits)), (what, who)
    parts = {}
    for category in desc_points:
        # Gli argomenti diversi che nominano la categoria contano una volta ciascuno, con un peso che cala: dieci argomenti
        # sulla tecnologia usata (docker, python) non devono battere lo scopo dichiarato nella descrizione.
        support = topic_support(len(strong.get(category, ())), len(weak.get(category, set()) - strong.get(category, set())))
        parts[category] = [desc_points[category], support * STACK.get(category, 1.0) * (0.5 if category in FEATURE_TOPICS and not desc_points[category] else 1.0), 0.0]
    phrase = head_phrase(description)
    for category, kind in HEAD_KINDS:
        if phrase and kind.search(phrase):
            parts.setdefault(category, [0.0, 0.0, 0.0])[2] = KIND
            order.setdefault(category, 0)
    if FOR_LANGUAGE.search(description):
        row = parts.setdefault("sviluppo", [0.0, 0.0, 0.0])
        row[2] = max(row[2], LANGUAGE)
        order.setdefault("sviluppo", 0)
    if not parts:
        return None
    category = max(parts, key=lambda c: (round(sum(parts[c]) + BREADTH * min(len(rules_hit.get(c, ())), 5), 3), -order[c]))
    if category not in rules:
        rules[category] = next(((0, 0), (what, who)) for _, c, what, who, *_ in taxonomy if c == category)
    return category, *rules[category][1]


def readmes(client, directory, repos):
    pending = []
    for repo in repos:
        path = directory / (repo.lower() + ".json")
        if path.exists():
            yield repo, read(path)
        else:
            pending.append(repo)
    for start in range(0, len(pending), 15):
        group = pending[start:start + 15]
        fields = " ".join(
            f'b{i}:object(expression:{json.dumps("HEAD:" + file)}) {{oid ... on Blob {{text}}}}'
            for i, file in enumerate(README_FIELDS)
        )
        queries = [
            f'r{i}:repository(owner:{json.dumps(repo.split("/")[0])},name:{json.dumps(repo.split("/")[1])})'
            f' {{ {fields} }}' for i, repo in enumerate(group)
        ]
        data, errors = client._read(queries)
        for i, repo in enumerate(group):
            alias = f"r{i}"
            if any(not e.get("path") or e["path"][0] == alias for e in errors) or not data.get(alias):
                continue
            blobs = {name: data[alias][f"b{j}"] for j, name in enumerate(README_FIELDS)}
            if any(blob and not isinstance(blob.get("text"), str) for blob in blobs.values()):
                continue
            standard.write_json(directory / (repo.lower() + ".json"), blobs)
            yield repo, blobs


def make_card(node, chosen, release, today, blobs):
    repo, license_id, category, what, who = chosen
    if release.get("missing"):
        why = ("GitHub non indica una release del progetto.", "GitHub lists no release for the project.")
    else:
        why = ("La release di riferimento non offre un pacchetto conforme per i sistemi del launcher.",
               "The reference release has no qualifying package for the launcher's systems.")
    description = tuple(f"{a} {b} {c}" for a, b, c in zip(
        what, ("Il codice è disponibile gratis.", "The code is available free of charge."), why, strict=True))
    sources = [blob["text"] for blob in blobs.values() if blob]
    schede_importate.prevent_copy((*description, *who), [node.get("description"), *sources])
    entry = {
        "fonte": "github-graphql", "id_fonte": node["nameWithOwner"], "repo": repo,
        "nome": node["name"], "licenza": license_id, "stelle": node["stargazerCount"],
        "category": category, "language": (node.get("primaryLanguage") or {}).get("name") or "—",
        "updated": node["pushedAt"][:10], "description": schede_importate.localized(*description),
        "audience": schede_importate.localized(*who),
    }
    catalogo_repo.card(entry)
    evidence = {
        "repo": repo, "as_of": today.isoformat(), "tag": release.get("tag_name"),
        "readme_blobs": {name: blob["oid"] for name, blob in blobs.items() if blob},
    }
    return entry, evidence


def priority_text(node):
    topics = [row["topic"]["name"] for row in node["repositoryTopics"]["nodes"]]
    return " ".join([node["name"], node.get("description") or "", *topics])


def project_cards(nodes, directory, today, count, github=None, *, exclude=(), rank=False, first=None):
    apps = read(ROOT / "crates/core/curated.json")
    installed = {app["repo"].lower().rstrip("/") for app in apps}
    installed.update(repo.lower().rstrip("/") for repo in standard.flathub_verificati().values())
    installed.update(repo.lower().rstrip("/") for repo in exclude)
    taxonomy = list(taxa())
    review = reviewed_copy()
    github = github or controllo_github.Releases()
    releases = standard.BatchReleaseCache(directory / "releases", today)
    seen, entries, evidence = set(), [], []
    stats = Counter()
    batch = []

    def candidates():
        for node in nodes:
            if not node or node["nameWithOwner"].lower() in seen:
                continue
            seen.add(node["nameWithOwner"].lower())
            stats["read"] += 1
            if chosen := selected(node, today, installed, taxonomy, review):
                yield node, chosen

    eligible = candidates()
    if rank:
        eligible = sorted(eligible, key=lambda item: (
            not (first and first.search(priority_text(item[0]))),
            *catalogo_repo.utility_order(item[1][2], item[0]["stargazerCount"], item[1][0])))
    for candidate in eligible:
        batch.append(candidate)
        if len(batch) == 60:
            assess(batch, github, releases, directory, today, entries, evidence, stats)
            batch.clear()
            print(dict(stats), flush=True)
            if len(entries) >= count:
                break
    if batch and len(entries) < count:
        assess(batch, github, releases, directory, today, entries, evidence, stats)
    print(f"{dict(stats)}; GraphQL: {github.calls} richieste, {github.points} punti", flush=True)
    return entries[:count], evidence[:count]


def assess(batch, github, releases, directory, today, entries, evidence, stats):
    found, failed = releases.batch([node["nameWithOwner"] for node, _ in batch], github.read)
    stats["release_error"] += len(failed)
    accepted = {}
    for node, chosen in batch:
        repo = node["nameWithOwner"]
        release = found.get(repo.lower())
        if not release or release.get("unavailable") or release.get("excluded"):
            continue
        probe = {"id": node["name"], "name": node["name"], "repo": chosen[0]}
        systems = {system: standard.evaluate(probe, node["stargazerCount"], release, system, today)
                   for system in standard.SYSTEMS}
        if any(result["passes"] for result in systems.values()):
            stats["package"] += 1
            continue
        accepted[repo] = node, chosen, release, systems
    references = dict(readmes(github, directory / "readmes", accepted))
    for repo, (node, chosen, release, systems) in accepted.items():
        if repo not in references:
            stats["readme_error"] += 1
            continue
        try:
            entry, source = make_card(node, chosen, release, today, references[repo])
        except ValueError:
            stats["text_rejected"] += 1
            continue
        entries.append(entry)
        evidence.append({**source, "systems": {system: value["why"] for system, value in systems.items()}})
        stats["cards"] += 1


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, type=date.fromisoformat)
    parser.add_argument("--cache", required=True, type=Path)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--count", type=int, default=1000, choices=range(1, catalogo_repo.MAX_ENTRIES + 1), metavar="N")
    parser.add_argument("--ecos-pages", type=int, default=10, metavar="N",
                        help="pagine ecosyste.ms da leggere (0 per saltare anche il confronto)")
    parser.add_argument("--github-pages", nargs="+", type=Path, help="pagine GraphQL Search già raccolte")
    parser.add_argument("--prima", type=re.compile, help="espressione: i progetti che combaciano precedono gli altri nel lotto")
    parser.add_argument("--exclude-existing", type=Path, help="lotto JSONL già incluso nel catalogo")
    args = parser.parse_args()
    exclude = []
    if args.exclude_existing:
        with args.exclude_existing.open(encoding="utf-8") as source:
            exclude = [json.loads(line)["repo"] for line in source if line.strip()]
    directory = args.cache / args.date.isoformat()
    directory.mkdir(parents=True, exist_ok=True)
    github = controllo_github.Releases()
    ecos = importatore_fonti.Cache(directory / "ecosyste", "ShiftAnything-Catalog/1.0")
    try:
        seed = list(ecos_index(ecos, args.date, args.ecos_pages)) if args.ecos_pages > 0 else []
    except (HTTPError, URLError, TimeoutError, ValueError) as error:
        print(f"Indice ecosyste.ms indisponibile: {error}", flush=True)
        seed = []
    print(f"{len(seed)} righe idonee nell'indice ecosyste.ms", flush=True)
    extra = github_meta(github, seed)
    if args.github_pages:
        rows = [node for path in args.github_pages for node in read(path)["nodes"] if node]
        rows.extend(extra)
        nodes = rows
    else:
        nodes = chain(extra, search_index(github, directory, args.date, 1001, 2**31 - 1))
    entries, evidence = project_cards(
        nodes, directory, args.date, args.count, github, exclude=exclude, rank=bool(args.github_pages or args.exclude_existing), first=args.prima)
    if len(entries) != args.count:
        parser.exit(1, f"Solo {len(entries)} schede pubblicabili su {args.count} richieste\n")
    args.out.mkdir(parents=True, exist_ok=True)
    by_repo = {entry["repo"]: entry for entry in entries}
    sample = sorted(evidence, key=lambda row: hashlib.sha256(row["repo"].lower().encode()).digest())[:20]
    if args.ecos_pages > 0:
        for row in sample:
            row["ecosyste"] = matching_ecos(ecos, by_repo[row["repo"]])
    write_atomic(args.out / "repo-verificati.jsonl", schede_importate.jsonl(entries))
    write_atomic(args.out / "campione.jsonl", schede_importate.jsonl(sample))


if __name__ == "__main__":
    main()
