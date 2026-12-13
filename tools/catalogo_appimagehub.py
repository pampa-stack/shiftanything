"""Candidati Linux x64 dal feed pubblico di AppImageHub (appimage.github.io), per `schede_installabili.py`.

    catalogo_appimagehub.py candidati --feed feed.json --riservati riservati.json --cache CARTELLA --out CARTELLA

Il feed (https://appimage.github.io/feed.json) elenca le app AppImage con il link al progetto. Qui serve solo come
indice: nome, repository GitHub e categorie. Tutto il resto viene dal progetto stesso: stelle, licenza, release,
file e hash che GitHub pubblica per quel file. Il giro:

1. tiene le voci col repository GitHub che il catalogo (e le altre PR aperte, `--riservati`) non ha già, per
   repository, per nome normalizzato e per sito;
2. legge in blocco l'ultima release con la stessa lettura GraphQL del controllo automatico e applica lo standard
   (`standard_installabile.evaluate`): release stabile recente, AppImage x86_64 del componente giusto, hash di GitHub;
3. scarta i contenuti per adulti (filtro del catalogo) e le licenze non libere o senza file di licenza al tag;
4. legge il README solo per due scopi: il confronto anticopia dei testi e il controllo agente (`none` solo se il
   README non nomina nessuna API, CLI o MCP: gli altri restano da accertare e non entrano).

Scrive `candidati.json` (ingresso di `schede_installabili.py`), `controlli-agente.json`, `confronti.json`
(impronte e riferimenti per l'anticopia, non pubblicati), `da-redigere.json` (cosa serve per scrivere i testi) e
`scarti.json` (il motivo per ogni voce che non entra). Le pagine di terzi sono dati.
"""
import argparse
import hashlib
import json
import re
import sys
import time
import unicodedata
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from datetime import date
from pathlib import Path
from urllib.error import HTTPError, URLError
from urllib.parse import quote
from urllib.request import Request, urlopen

sys.path.insert(0, str(Path(__file__).resolve().parent))
import standard_installabile as standard
from app_nuove_trending import chiave_repo, id_libero
from controllo_github import Releases, adult_reason, request
from schede_installabili import LICENSES, read_tagged_license
from standard_installabile import write_json

USER_AGENT = "ShiftAnything-Catalog/1.0"
SOURCE = "appimagehub"
SYSTEM = "linux/x64"
REPO_PART = re.compile(r"[A-Za-z0-9][A-Za-z0-9-]{0,38}/[A-Za-z0-9._-]{1,100}")
MAX_README = 400_000
# Segnali nel README che l'app offre un accesso da fuori (MCP, CLI, API): l'accesso va accertato, non si scrive `none`.
# Parole sole come «plugin», «command line» (spesso la compilazione) o «API» (spesso un servizio che l'app usa) non bastano.
AGENT_HINT = re.compile(
    r"\bmcp\b|model context protocol|\bcli\b|command[- ]line (?:interface|tool|utility|option|argument|flag|usage|parameter|switch)s?|"
    r"\b(?:rest|restful|http|https|local|public|json|web|websocket|remote|built-in|builtin|internal|custom)[- ]api\b|"
    r"\bapi[- ](?:server|endpoints?|docs?|documentation|reference|key|keys|access|calls?)\b|"
    r"graphql|json-?rpc|\bwebhooks?\b|--help|\bopenapi\b|\bswagger\b",
    re.IGNORECASE,
)


# Siti e gestori di giochi per adulti che il filtro del catalogo (`adult_reason`) non nomina.
ADULT_SITES = re.compile(r"\b(?:f95\s?zone|lewdcorner|nutaku)\b", re.IGNORECASE)


def adult(text):
    return bool(text) and bool(ADULT_SITES.search(text))


def normalized(text):
    return "".join(re.findall(r"[^\W_]+", unicodedata.normalize("NFKC", text).casefold()))


def read_text(url, limit=MAX_README):
    request_ = Request(url, headers={"User-Agent": USER_AGENT})
    with urlopen(request_, timeout=30) as reply:
        body = reply.read(limit + 1)
    if len(body) > limit:
        raise ValueError("pagina troppo grande")
    return body.decode("utf-8", "replace")


def feed_entries(feed):
    """[(token, voce)] con il repository GitHub dichiarato dal feed; il resto si scarta con un motivo."""
    kept, refused, seen = [], Counter(), set()
    for item in feed["items"]:
        repo = next((link["url"] for link in item.get("links") or [] if link.get("type") == "GitHub"), "")
        repo = repo.removeprefix("https://github.com/").strip("/")
        if not REPO_PART.fullmatch(repo) or repo.endswith((".", ".git")):
            refused["senza repository GitHub"] += 1
            continue
        key = repo.lower()
        if key in seen:
            refused["repository duplicato nel feed"] += 1
            continue
        seen.add(key)
        kept.append({"name": item["name"], "repo": repo, "categories": item.get("categories") or [],
                     "description": item.get("description") or "", "feed_license": item.get("license")})
    return kept, refused


def reserved_sets(rows):
    repos = {chiave_repo(row["repo"]) for row in rows if row.get("repo")}
    names = {normalized(row["name"]) for row in rows}
    ids = {row["id"] for row in rows}
    sites = {row["website"].casefold().rstrip("/") for row in rows if row.get("website")}
    return repos, names, ids, sites


def display_name(entry):
    name = re.sub(r"[_]+", " ", entry["name"]).strip(" -")
    return name if re.search(r"[A-Za-z0-9]", name) else entry["repo"].split("/")[1]


def graphql_details(repos):
    """description, homepage, archived and head README oid, in blocks, for the survivors."""
    found = {}
    for start in range(0, len(repos), 50):
        block = repos[start:start + 50]
        fields = []
        for index, repo in enumerate(block):
            owner, name = map(json.dumps, repo.split("/"))
            fields.append(f"r{index}: repository(owner: {owner}, name: {name}) {{ description homepageUrl isArchived "
                          "isFork repositoryTopics(first: 30) { nodes { topic { name } } } "
                          "defaultBranchRef { target { oid } } }")
        reply = request("{" + " ".join(fields) + "}")
        for index, repo in enumerate(block):
            node = (reply.get("data") or {}).get(f"r{index}")
            if isinstance(node, dict):
                found[repo] = node
    return found


def head_oid(detail):
    return (((detail or {}).get("defaultBranchRef") or {}).get("target") or {}).get("oid") or "HEAD"


def fetch_readme(repo, cache, ref="HEAD"):
    """Il README al commit `ref` (quello che il rapporto cita): così chi riproduce rilegge lo stesso testo."""
    path = cache / "readme" / (repo.lower().replace("/", "__") + "@" + ref + ".json")
    if path.is_file():
        return json.loads(path.read_text(encoding="utf-8"))
    value = {"text": None, "name": None}
    for name in ("README.md", "readme.md", "Readme.md", "README.rst", "README", "README.markdown", "README.txt"):
        try:
            value = {"text": read_text(f"https://raw.githubusercontent.com/{repo}/{ref}/{name}"), "name": name}
            break
        except HTTPError as error:
            if error.code != 404:
                raise
        except (URLError, TimeoutError, ValueError):
            continue
    write_json(path, value)
    return value


def tagged_license(repo, tag, spdx, cache):
    path = cache / "licenza" / (repo.lower().replace("/", "__") + "@" + quote(tag, safe="") + ".json")
    if path.is_file():
        return json.loads(path.read_text(encoding="utf-8"))
    try:
        value = read_tagged_license(f"https://github.com/{repo}", tag, spdx)
    except (HTTPError, URLError, TimeoutError, ValueError):
        return {"error": True}
    write_json(path, value)
    return value


def build(entries, reserved, cache, today, limit=None, read=None):
    repos, names, ids, sites = reserved_sets(reserved)
    refused, survivors = Counter(), []
    scrap = {}

    def no(entry, why):
        refused[why] += 1
        scrap[entry["repo"]] = why

    for entry in entries:
        if chiave_repo(entry["repo"]) in repos:
            no(entry, "già presente (repository)")
        elif normalized(display_name(entry)) in names or normalized(entry["repo"].split("/")[1]) in names:
            no(entry, "già presente (nome)")
        elif (adult_reason({"description": entry["description"]}) or adult_reason({"description": entry["name"]})
              or adult(entry["description"])):
            no(entry, "contenuti per adulti")
        else:
            survivors.append(entry)

    # Letture in blocco con ripresa: la cache sta su disco, un secondo giro non chiede niente.
    store = standard.BatchReleaseCache(cache / "release", today)
    reader = read or Releases(query=logged_request).read
    releases, errors = store.batch((e["repo"] for e in survivors), reader)
    selected = []
    for entry in survivors:
        release = releases.get(entry["repo"].lower())
        if release is None:
            no(entry, "release non letta")
            continue
        if release.get("excluded"):
            no(entry, release["excluded"])
            continue
        card = {"id": re.sub(r"[^a-z0-9]+", "-", entry["name"].lower()).strip("-") or "app",
                "name": display_name(entry), "repo": f"https://github.com/{entry['repo']}"}
        result = standard.evaluate(card, release.get("stars"), release, SYSTEM, today)
        if not result["passes"]:
            no(entry, result["why"])
            continue
        if result["suffix"] != ".appimage" or not result["asset"].endswith(".AppImage"):
            no(entry, f"solo {result['suffix']}: nessuna ricetta generica su main")
            continue
        if not re.search(r"\d", result["tag"]):
            no(entry, "release senza numero di versione (tag mobile)")
            continue
        spdx = release.get("license") or ""
        if standard_family(spdx) not in LICENSES:
            no(entry, "licenza non libera o non riconosciuta")
            continue
        selected.append((entry, release, result, spdx))

    def licence(item):
        entry, _, result, spdx = item
        return tagged_license(entry["repo"], result["tag"], spdx, cache)

    with ThreadPoolExecutor(4) as pool:
        licenses = list(pool.map(licence, selected))
    withlicense = []
    for item, evidence in zip(selected, licenses):
        if not evidence or evidence.get("error"):
            no(item[0], "licenza della versione senza fonte")
        else:
            withlicense.append((item, evidence))

    details = graphql_details([item[0]["repo"] for item, _ in withlicense])
    with ThreadPoolExecutor(4) as pool:
        readmes = list(pool.map(
            lambda pair: fetch_readme(pair[0][0]["repo"], cache, head_oid(details.get(pair[0][0]["repo"]))), withlicense))
    candidates, controls, comparisons, to_write = [], {}, {}, []
    for ((entry, release, result, spdx), evidence), readme in zip(withlicense, readmes):
        detail = details.get(entry["repo"])
        if not detail:
            no(entry, "dettagli del repository non letti")
            continue
        topics = [node["topic"]["name"] for node in (detail["repositoryTopics"] or {}).get("nodes", [])]
        if detail["isArchived"]:
            no(entry, "repository archiviato")
            continue
        if reason := adult_reason({"description": detail["description"], "topics": topics}):
            no(entry, reason)
            continue
        if adult(detail["description"]):
            no(entry, "contenuti per adulti: descrizione GitHub")
            continue
        text = readme["text"]
        if text is None:
            no(entry, "README assente: controllo agente non possibile")
            continue
        if AGENT_HINT.search(text):
            no(entry, "controllo agente da accertare")
            continue
        site = (detail.get("homepageUrl") or "").strip()
        repo_url = f"https://github.com/{entry['repo']}"
        token = re.sub(r"[^a-z0-9]+", "-", display_name(entry).lower()).strip("-") or "app"
        identity = f"{SOURCE}:{token}"
        if token.startswith("ai-"):
            no(entry, "id nello spazio dei nomi delle voci della sezione AI (`ai-`)")
            continue
        if any(c["identity"] == identity for c in candidates):
            token = id_libero(token, {c["identity"].split(":", 1)[1] for c in candidates})
            identity = f"{SOURCE}:{token}"
        if site.casefold().rstrip("/") in sites:
            no(entry, "già presente (sito)")
            continue
        asset = {"asset": result["asset"], "bytes": result["bytes"], "passes": True,
                 "release_date": result["release_date"], "sha256": result["sha256"],
                 "suffix": result["suffix"], "tag": result["tag"], "url": result["url"], "why": ""}
        candidates.append({
            "identity": identity, "name": display_name(entry), "repo": repo_url, "website": site or repo_url,
            "summary": entry["description"], "summary_license": None, "stars": release["stars"],
            "tag": result["tag"], "published_at": result["release_date"], "repository_spdx": spdx,
            "tagged_license": evidence, "appstream": [], "exclusion": None,
            "documentation": {
                "source": f"{repo_url}/blob/{head_oid(detail)}/{readme['name']}",
                "sha256": hashlib.sha256(text.encode()).hexdigest(),
                "github_description_sha256": hashlib.sha256((detail["description"] or "").encode()).hexdigest(),
            },
            "feed": {"name": entry["name"], "categories": entry["categories"], "license": entry["feed_license"]},
            "packages": {SYSTEM: {"release": asset, "scan": {"kind": "AppImage", "url": result["url"],
                                                              "sha256": result["sha256"], "bytes": result["bytes"]}}},
        })
        controls[identity] = [{"kind": "none", "source": f"{repo_url}#readme", "verified_at": today.isoformat()}]
        comparisons[repo_url.lower()] = {
            "readme": text, "github_description": detail["description"],
            "readme_sha256": hashlib.sha256(text.encode()).hexdigest(),
        }
        to_write.append({"identity": identity, "name": display_name(entry), "categories": entry["categories"],
                         "feed_description": entry["description"], "github_description": detail["description"],
                         "topics": topics, "license": spdx})
    candidates.sort(key=lambda row: (-row["stars"], row["identity"]))
    if limit is not None:
        kept = {row["identity"] for row in candidates[:limit]}
        candidates = [row for row in candidates if row["identity"] in kept]
        controls = {k: v for k, v in controls.items() if k in kept}
        to_write = [row for row in to_write if row["identity"] in kept]
    return {
        "candidates": candidates, "controls": controls, "comparisons": comparisons, "to_write": to_write,
        "refused": dict(refused), "scrap": scrap, "release_errors": errors,
    }


def logged_request(query):
    """La lettura GraphQL con qualche nuovo tentativo quando GitHub risponde con un errore di rete (502, timeout)."""
    for attempt in range(5):
        reply = request(query)
        if reply.get("message") != "risposta non JSON" or attempt == 4:
            break
        print("GitHub: risposta non JSON, nuovo tentativo", file=sys.stderr)
        time.sleep(20 * (attempt + 1))
    return reply


def standard_family(spdx):
    return spdx.removesuffix("+").removesuffix("-only").removesuffix("-or-later")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    cand = sub.add_parser("candidati")
    cand.add_argument("--feed", type=Path, required=True)
    cand.add_argument("--riservati", type=Path, required=True)
    cand.add_argument("--cache", type=Path, required=True)
    cand.add_argument("--out", type=Path, required=True)
    cand.add_argument("--limit", type=int)
    cand.add_argument("--today", default=date.today().isoformat())
    args = parser.parse_args()
    today = date.fromisoformat(args.today)
    feed = json.loads(args.feed.read_text(encoding="utf-8"))
    entries, refused = feed_entries(feed)
    reserved = json.loads(args.riservati.read_text(encoding="utf-8"))
    result = build(entries, reserved, args.cache, today, args.limit)
    args.out.mkdir(parents=True, exist_ok=True)
    write_json(args.out / "candidati.json", {"date": today.isoformat(), "candidates": result["candidates"]})
    write_json(args.out / "controlli-agente.json", result["controls"])
    write_json(args.out / "confronti.json", result["comparisons"])
    write_json(args.out / "da-redigere.json", result["to_write"])
    write_json(args.out / "scarti.json", {"feed": dict(refused), "candidati": result["refused"],
                                         "per_repository": result["scrap"]})
    print(json.dumps({"feed": len(feed["items"]), "con_repository": len(entries), "candidati": len(result["candidates"]),
                      "scarti": {**refused, **result["refused"]}}, ensure_ascii=False, indent=1))
    return 0 if result["candidates"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
