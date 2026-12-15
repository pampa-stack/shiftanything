#!/usr/bin/env python3
"""Ogni giorno cerca app desktop open source nuove e prepara le schede proposte (#208, decisione del 9 dic 2026).

Legge GitHub Trending (giornaliero, settimanale e mensile) e le tre liste awesome già in uso.
Le pagine pubbliche offrono i candidati e i metadati del repository. La cache delle release usa
una chiamata API per repository. Lo standard valuta il pacchetto per ogni sistema e chip.
I repository con release recente e senza pacchetti candidati sono proposti con il solo link.

    python3 tools/app_nuove_trending.py --cache CARTELLA [--out CARTELLA] [--apri-pr]
    python3 tools/app_nuove_trending.py --cache CARTELLA --topic-desktop [--topic-stelle-min 1000]
    python3 tools/app_nuove_trending.py importa --cache CARTELLA

Con `--hacker-news` il giro separato legge Show HN e la prima pagina corrente via Algolia,
più le prime pagine storiche dall'archivio ufficiale. Legge GitHub con GraphQL e cache su disco.
Con `--riproduci-hacker-news` rigenera offline i tre file del rapporto del giro pubblicato.

    python3 tools/app_nuove_trending.py --topic-uso --cache CARTELLA [--stato-precedente FILE] [--out CARTELLA]

Il giro dei topic usa la ricerca GitHub, legge il testo delle licenze e include
anche i repository senza pacchetto. Le risposte ridotte restano nella cache.

Con `--topic-desktop` si cercano solo i topic desktop tramite GitHub, senza tetto giornaliero. Una scheda candidata
richiede una release stabile recente anche quando manca il pacchetto. Le descrizioni, la lettura della licenza e
la decisione finale del controllo automatico restano da completare come indicato nella scheda.

Scrive le proposte in JSON e il rapporto in Markdown. Con --apri-pr prepara il ramo
f/app-nuove-AAAA-MM-GG e apre la PR delle proposte. I testi delle fonti non sono copiati.
"""

import argparse
from collections import Counter
import json
from html import unescape
import re
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from datetime import date, datetime, timedelta, timezone
from pathlib import Path
from urllib.error import HTTPError
from urllib.parse import quote, urlencode, urlsplit
from urllib.request import Request, urlopen

sys.path.insert(0, str(Path(__file__).resolve().parent))
from agente_schema import write_atomic
import aggiorna_release as releases
from controllo_github import adult_reason
import pr_automatica
import standard_installabile as standard

ROOT = Path(__file__).resolve().parents[1]
CARDS = ROOT / "crates" / "core" / "curated.json"
AI_CARDS = CARDS.with_name("ai.json")
USCITA = ROOT / "docs" / "proposte" / "app-nuove"
USER_AGENT = "ShiftAnything-app-nuove/1.0 (+https://github.com/pampa-stack/shiftanything)"
MAX_PAGINA = 6 * 1024 * 1024
TRENDING = tuple(f"https://github.com/trending?since={periodo}" for periodo in ("daily", "weekly", "monthly"))
LISTE = (  # (repository, ramo): README grezzo senza API
    ("jaywcjlove/awesome-mac", "master"),
    ("tauri-apps/awesome-tauri", "dev"),
    ("Axorax/awesome-free-apps", "main"),
)
REPO = re.compile(r"https://github\.com/([A-Za-z0-9][\w.-]*/[A-Za-z0-9_][\w.-]*)")
NON_REPO = {"topics", "sponsors", "orgs", "features", "marketplace", "settings", "login", "about", "pricing", "collections", "apps"}
LICENZE_APERTE = {
    "0BSD", "AGPL-3.0", "Apache-2.0", "Artistic-2.0", "BSD-2-Clause", "BSD-3-Clause",
    "BSL-1.0", "EPL-1.0", "EPL-2.0", "EUPL-1.1", "EUPL-1.2", "GPL-2.0", "GPL-3.0",
    "ISC", "LGPL-2.1", "LGPL-3.0", "MIT", "MPL-2.0", "MS-PL", "PostgreSQL", "Unlicense", "Zlib",
}
SENZA_PACCHETTO = {"nessun pacchetto per questo sistema e chip", "solo pacchetti di un altro componente"}

TOPIC_USO = ("productivity", "self-hosted", "note-taking", "privacy", "developer-tools", "multimedia", "education")
LICENZE_TOPIC = {
    "MIT": "permission is hereby granted, free of charge",
    "Apache-2.0": "apache license version 2.0",
    "BSD-2-Clause": "redistribution and use in source and binary forms",
    "BSD-3-Clause": "neither the name",
    "ISC": "permission to use, copy, modify, and/or distribute",
    "MPL-2.0": "mozilla public license version 2.0",
    "EPL-2.0": "eclipse public license - v 2.0",
    "Unlicense": "free and unencumbered software released into the public domain",
    "Zlib": "the origin of this software must not be misrepresented",
    **{f"{spdx}-{version}": f"{nome} version {version}" for spdx, nome, version in (
        ("GPL", "gnu general public license", "2.0"),
        ("GPL", "gnu general public license", "3.0"),
        ("AGPL", "gnu affero general public license", "3.0"),
        ("LGPL", "gnu lesser general public license", "2.1"),
        ("LGPL", "gnu lesser general public license", "3.0"),
    )},
}
FILE_LICENZA = ("LICENSE", "LICENSE.md", "LICENSE.txt", "COPYING", "COPYING.md", "LICENCE",
                "LICENCE.md", "LICENCE.txt", "license", "license.md", "license.txt", "License.md")

TOPIC_DESKTOP = ("desktop-app", "macos", "windows", "linux", "electron", "tauri", "gtk", "qt")
REPO_INTERO = re.compile(r"[a-zA-Z0-9][a-zA-Z0-9-]*/[a-zA-Z0-9_.-]+")
LICENZE_TOPIC_DESKTOP = frozenset({
    "0BSD", "Apache-2.0", "AGPL-3.0", "Artistic-2.0", "BSD-2-Clause", "BSD-3-Clause", "BSL-1.0",
    "ECL-2.0", "EPL-1.0", "EPL-2.0", "GPL-2.0", "GPL-3.0", "ISC", "LGPL-2.0", "LGPL-2.1",
    "LGPL-3.0", "MIT", "MPL-2.0", "MS-PL", "NCSA", "OSL-3.0", "PostgreSQL", "Unlicense", "Zlib",
})


def ricerca_github(endpoint):
    risposta = subprocess.run(["gh", "api", "--hostname", "github.com", "--method", "GET", endpoint],
                              check=False, capture_output=True, text=True, timeout=30)
    if risposta.returncode:
        if any(f"(HTTP {code})" in risposta.stderr for code in (403, 429)):
            raise LimiteGitHub("GitHub ha limitato la ricerca per topic")
        raise ValueError("ricerca GitHub non disponibile")
    return json.loads(risposta.stdout)


class LimiteGitHub(ValueError):
    pass


def topic_repos(topic, stelle_min, api=ricerca_github):
    """GitHub Search limita ogni ricerca ai primi 1.000 risultati."""
    for page in range(1, 11):
        query = urlencode({"q": f"topic:{topic} stars:>{stelle_min} archived:false fork:false",
                           "sort": "stars", "order": "desc", "per_page": 100, "page": page})
        dati = api(f"search/repositories?{query}")
        if dati.get("incomplete_results"):
            raise ValueError("ricerca GitHub incompleta")
        elementi = dati["items"]
        for item in elementi:
            repo, stelle = item.get("full_name", ""), item.get("stargazers_count")
            if (REPO_INTERO.fullmatch(repo) and repo.split("/")[1] not in {".", ".."}
                    and type(stelle) is int and stelle > stelle_min and not (item.get("archived") or item.get("fork"))):
                yield repo, stelle, (item.get("license") or {}).get("spdx_id")
        if len(elementi) < 100 or page * 100 >= dati["total_count"]:
            break
        if api is ricerca_github:
            time.sleep(2.2)


def esegui_topic_desktop(cards, cache, oggi, stelle_min=standard.MIN_STARS, api=ricerca_github,
                 leggi=releases.github, topic=TOPIC_DESKTOP):
    """Valuta i risultati dei topic in ordine di stelle e conserva su disco la release di ogni repo."""
    cercati, errori = {}, []
    for nome in topic:
        try:
            for repo, stelle, licenza in topic_repos(nome, stelle_min, api):
                cercati.setdefault(repo.lower(), (repo, stelle, licenza, nome))
        except LimiteGitHub:
            raise
        except (OSError, ValueError, subprocess.TimeoutExpired) as errore:
            errori.append(f"topic {nome}: {errore.__class__.__name__}")
        if api is ricerca_github:
            time.sleep(2.2)
    gia = repo_del_catalogo(cards)
    usati = {c["id"] for c in cards}
    valutati = {}
    path = cache / "stato.json"
    if path.is_file():
        valutati = json.loads(path.read_text(encoding="utf-8"))
    cache_release = standard.Cache(cache / "release", leggi)
    da_valutare = sorted((riga for key, riga in cercati.items() if key not in gia and key not in valutati),
                         key=lambda riga: (-riga[1], riga[0].lower()))

    def leggi_e_filtra(riga):
        repo, stelle, licenza, nome = riga
        if licenza not in LICENZE_TOPIC_DESKTOP:
            return None, "nessuna licenza open source riconosciuta", None
        try:
            release = cache_release.release(repo)
        except (OSError, ValueError, subprocess.TimeoutExpired) as errore:
            if any(f"(HTTP {code})" in str(errore) for code in (403, 429)):
                raise ValueError("GitHub ha limitato le richieste per le release") from errore
            return None, None, f"{repo}: {errore.__class__.__name__}"
        if release.get("missing"):
            return None, "nessuna release", None
        if not standard.stable_release(release):
            return None, "ultima release non stabile", None
        eta = standard.age_days(release, oggi)
        if eta is None or not 0 <= eta <= standard.RELEASE_MAX_DAYS:
            return None, "release senza data valida negli ultimi 1095 giorni", None
        return (repo, stelle, licenza, nome, release), None, None

    proposte, scartati = [], {}
    # I worker leggono solo le release. L'ordine delle schede e l'assegnazione degli ID seguono le stelle.
    worker = 4
    with ThreadPoolExecutor(max_workers=worker) as pool:
        letture = (esito for i in range(0, len(da_valutare), worker)
                   for esito in pool.map(leggi_e_filtra, da_valutare[i:i + worker]))
        for dati, motivo, errore in letture:
            if errore:
                errori.append(errore)
            if motivo:
                scartati[motivo] = scartati.get(motivo, 0) + 1
            if dati:
                repo, stelle, licenza, nome, release = dati
                scheda, _ = valuta(repo, {"stars": stelle, "license": licenza, "archived": False},
                                   release, oggi, usati, ammetti_repo=True, licenze=LICENZE_TOPIC_DESKTOP)
                scheda["fonte"] = f"topic {nome}"
                scheda["release"] = {"version": release["tag_name"], "date": release["published_at"][:10],
                                     "source": release["html_url"]}
                usati.add(scheda["id"])
                proposte.append(scheda)
    return proposte, {
        "giorno": oggi.isoformat(), "fonti_totali": len(topic),
        "fonti_fallite": sum(e.startswith("topic ") for e in errori),
        "letti_dalle_fonti": len(cercati), "gia_in_catalogo": len(cercati.keys() & gia),
        "gia_valutati": len(cercati.keys() & (valutati.keys() - gia)),
        "valutati_oggi": len(da_valutare), "ancora_da_valutare": 0, "proposte": len(proposte),
        "scartati_perche": scartati, "errori": errori, "topic_desktop": True,
    }



def cerca_topic(topic, cache, api):
    """Pagine ordinate per stelle. L'API di ricerca espone al massimo mille risultati per query."""
    trovati = []
    for pagina in range(1, 11):
        file = cache / f"{topic}-{pagina}.json"
        if file.is_file():
            risposta = json.loads(file.read_text(encoding="utf-8"))
        else:
            query = urlencode({"q": f"topic:{topic} stars:>{standard.MIN_STARS} archived:false fork:false",
                               "sort": "stars", "order": "desc", "per_page": 100, "page": pagina})
            dati = api(f"search/repositories?{query}")
            if dati.get("incomplete_results"):
                raise ValueError(f"ricerca incompleta per {topic}")
            risposta = {"total_count": dati["total_count"], "items": [
                {"repo": r["full_name"], "stars": r["stargazers_count"],
                 "license": (r.get("license") or {}).get("spdx_id")}
                for r in dati["items"]
            ]}
            write_atomic(file, json.dumps(risposta) + "\n")
        trovati.extend(risposta["items"])
        if len(trovati) >= risposta["total_count"] or len(risposta["items"]) < 100:
            break
    return trovati


def leggi_licenza(repo, spdx, cache, pagina):
    file = cache / (repo.lower().replace("/", "__") + ".json")
    note = json.loads(file.read_text(encoding="utf-8")) if file.is_file() else {}
    if spdx in note:
        return note[spdx]
    firma = LICENZE_TOPIC[spdx.removesuffix("-only").removesuffix("-or-later")]
    for nome in FILE_LICENZA:
        try:
            testo, _ = pagina(f"https://raw.githubusercontent.com/{repo}/HEAD/{nome}")
        except HTTPError as errore:
            if errore.code == 404:
                continue
            raise
        normalizzato = re.sub(r"\s+", " ", testo.lower()).replace("version 2,", "version 2.0,").replace("version 3,", "version 3.0,")
        if firma in normalizzato:
            url = f"https://github.com/{repo}/blob/HEAD/{nome}"
            note[spdx] = url
            write_atomic(file, json.dumps(note) + "\n")
            return url
    note[spdx] = None
    write_atomic(file, json.dumps(note) + "\n")
    return None


def esegui_topic(cards, cache, oggi, esclusi=(), api=releases.github_api, release=releases.github, pagina=None, topics=TOPIC_USO):
    """Ricerca per topic, con una sola lettura API di release per repository nuovo."""
    cache_ricerca, cache_licenza = cache / "search", cache / "licenses"
    for directory in (cache_ricerca, cache_licenza):
        directory.mkdir(parents=True, exist_ok=True)
    letture = standard.Cache(cache / "releases", release)
    fonti, errori, scartati, proposte = {}, [], {}, []
    fonti_fallite = 0
    for topic in topics:
        try:
            for dati in cerca_topic(topic, cache_ricerca, api):
                repo = dati["repo"]
                if REPO_INTERO.fullmatch(repo) and repo.split("/")[1] not in (".", ".."):
                    fonti.setdefault(repo.lower(), {**dati, "fonte": f"topic {topic}"})
        except (OSError, ValueError, subprocess.TimeoutExpired) as errore:
            fonti_fallite += 1
            errori.append(f"{topic}: {errore.__class__.__name__}")
    in_catalogo = repo_del_catalogo(cards)
    usati_id = {c["id"] for c in cards}
    esclusi = set(esclusi)
    gia_in_catalogo, gia_scartati = len(fonti.keys() & in_catalogo), len((fonti.keys() - in_catalogo) & esclusi)
    for chiave, dati in sorted(fonti.items(), key=lambda item: -item[1]["stars"]):
        if chiave in in_catalogo or chiave in esclusi:
            continue
        repo, spdx = dati["repo"], dati["license"] or ""
        try:
            scheda, motivo = valuta_topic(repo, dati, spdx, letture, cache_licenza, pagina or scarica_licenza, oggi, usati_id)
        except (OSError, ValueError, subprocess.TimeoutExpired) as errore:
            if "rate limit" in str(errore).lower():
                raise
            errori.append(f"{repo}: {errore.__class__.__name__}")
            continue
        if scheda:
            usati_id.add(scheda["id"])
            proposte.append(scheda)
        else:
            scartati[motivo] = scartati.get(motivo, 0) + 1
    return proposte, {
        "giorno": oggi.isoformat(), "fonti_totali": len(topics), "fonti_fallite": fonti_fallite,
        "letti_dalle_fonti": len(fonti), "gia_in_catalogo": gia_in_catalogo, "gia_valutati": gia_scartati,
        "valutati_oggi": len(fonti) - gia_in_catalogo - gia_scartati, "ancora_da_valutare": 0,
        "proposte": len(proposte), "scartati_perche": scartati, "errori": errori,
        "richieste_release": letture.calls,
    }


def valuta_topic(repo, dati, spdx, letture, cache_licenza, pagina, oggi, usati_id):
    if dati["stars"] <= standard.MIN_STARS:
        return None, "stelle non oltre 1000"
    if spdx.removesuffix("-only").removesuffix("-or-later") not in LICENZE_TOPIC:
        return None, "licenza open source non riconosciuta"
    release = letture.release(repo)
    if release.get("missing"):
        return None, "nessuna release GitHub stabile"
    if not standard.stable_release(release):
        return None, "release non stabile"
    eta = standard.age_days(release, oggi)
    if eta is None or not 0 <= eta <= standard.RELEASE_MAX_DAYS:
        return None, "release con data mancante, futura o oltre tre anni"
    url = leggi_licenza(repo, spdx, cache_licenza, pagina)
    if not url:
        return None, "testo della licenza non confermato"
    scheda, _ = valuta(repo, dati, release, oggi, usati_id, ammetti_repo=True)
    scheda["license_url"] = url
    scheda["da_completare"].remove("license_url")
    scheda["fonte"] = dati["fonte"]
    return scheda, ""


def scarica_licenza(url):
    """Legge un documento pubblico entro il limite di dimensione."""
    with urlopen(Request(url, headers={"User-Agent": USER_AGENT, "Accept-Language": "en"}), timeout=30) as risposta:
        corpo = risposta.read(MAX_PAGINA + 1)
        if len(corpo) > MAX_PAGINA:
            raise ValueError("pagina troppo grande")
        return corpo.decode("utf-8", "replace"), risposta.geturl()


def scarica(url):
    """(testo, url finale): una pagina web, con una pausa gentile di 1 secondo."""
    time.sleep(1)
    return scarica_licenza(url)


def da_trending(html):
    """[(repo, stelle)] dalla pagina Trending."""
    righe = []
    for riga in html.split('<article class="Box-row">')[1:]:
        trovato = re.search(r'href="/([\w.-]+/[\w.-]+)/stargazers"[^>]*>(.*?)</a>', riga, re.S)
        if not trovato:
            continue
        cifre = re.sub(r"\D", "", re.sub(r"<[^>]+>", "", trovato.group(2)))
        righe.append((trovato.group(1), int(cifre) if cifre else None))
    return righe


def da_lista(markdown):
    """I repository GitHub citati in un README, nell'ordine in cui compaiono, senza doppioni."""
    visti, ordine = set(), []
    for repo in REPO.findall(markdown):
        repo = repo.removesuffix(".git").rstrip(".")
        proprietario = repo.split("/")[0].lower()
        if proprietario in NON_REPO or repo.lower() in visti:
            continue
        visti.add(repo.lower())
        ordine.append(repo)
    return ordine


def repo_hn(url):
    """Accetta solo link diretti a repository GitHub (anche release e documentazione)."""
    try:
        parts = urlsplit(url)
    except ValueError:
        return None
    if parts.scheme != "https" or parts.netloc.lower() != "github.com":
        return None
    trovato = re.fullmatch(r"/([A-Za-z0-9][A-Za-z0-9-]*)/([A-Za-z0-9_.-]+)(?:/.*)?", parts.path)
    if not trovato:
        return None
    owner, name = trovato.groups()
    name = name.removesuffix(".git")
    if owner.lower() in NON_REPO or not name or name in {".", ".."}:
        return None
    return f"{owner}/{name}"


def cache_json(path, leggi):
    if path.exists():
        return json.loads(path.read_text(encoding="utf-8"))
    path.parent.mkdir(parents=True, exist_ok=True)
    dati = leggi()
    with tempfile.NamedTemporaryFile(mode="w", encoding="utf-8", dir=path.parent, delete=False) as file:
        temp = Path(file.name)
        try:
            json.dump(dati, file, ensure_ascii=False)
            file.write("\n")
            file.close()
            temp.replace(path)
        finally:
            temp.unlink(missing_ok=True)
    return dati


def fonti_hacker_news(cache, oggi, scarica_pagina=scarica):
    """Sei mesi di Show HN via Algolia e di prime pagine dall'archivio ufficiale HN.

    Algolia documenta front_page come la prima pagina corrente:
    https://hn.algolia.com/api
    """
    mese = oggi.month - 6
    anno = oggi.year
    if mese <= 0:
        mese += 12
        anno -= 1
    successivo = date(anno + (mese == 12), mese % 12 + 1, 1)
    inizio = date(anno, mese, min(oggi.day, (successivo - timedelta(days=1)).day))
    trovati = {}
    errori = []

    def aggiungi(url, fonte, punti):
        repo = repo_hn(url)
        if repo:
            voce = trovati.setdefault(repo.lower(), {"repo": repo, "fonti": [], "punti": 0})
            if fonte not in voce["fonti"]:
                voce["fonti"].append(fonte)
            voce["punti"] = max(voce["punti"], punti)

    def algolia(da, fino, pagina, tag="show_hn"):
        filtri = ",".join(
            f"created_at_i{operatore}{int(datetime.combine(giorno, datetime.min.time(), timezone.utc).timestamp())}"
            for giorno, operatore in ((da, ">="), (fino, "<"))
        )
        url = "https://hn.algolia.com/api/v1/search?" + urlencode({
            "tags": tag, "query": "github.com", "restrictSearchableAttributes": "url",
            "numericFilters": filtri, "hitsPerPage": 100, "page": pagina,
        })
        dati = json.loads(scarica_pagina(url)[0])
        return {
            "pagine": dati["nbPages"],
            "hits": [[hit["url"], hit["objectID"], hit.get("points") or 0]
                     for hit in dati["hits"] if hit.get("url") and str(hit["objectID"]).isdigit()],
        }

    da = inizio
    while da <= oggi:
        fino = min(da + timedelta(days=7), oggi + timedelta(days=1))
        pagina = 0
        try:
            while True:
                dati = cache_json(cache / "show-hn" / f"{da}-{fino}-{pagina}.json",
                                  lambda: algolia(da, fino, pagina))
                for url, id_storia, punti in dati["hits"]:
                    aggiungi(url, f"https://news.ycombinator.com/item?id={id_storia}", punti)
                pagina += 1
                if pagina >= dati["pagine"]:
                    break
        except (OSError, ValueError, KeyError) as errore:
            errori.append(f"Show HN {da}: {type(errore).__name__}")
        da = fino

    try:
        attuale = cache_json(cache / "prima-pagina-attuale" / f"{oggi}.json",
                            lambda: algolia(inizio, oggi + timedelta(days=1), 0, "front_page"))
        for url, id_storia, punti in attuale["hits"]:
            aggiungi(url, f"https://news.ycombinator.com/item?id={id_storia}", punti)
    except (OSError, ValueError, KeyError) as errore:
        errori.append(f"Prima pagina Algolia {oggi}: {type(errore).__name__}")

    giorno = inizio
    while giorno < oggi:
        url = f"https://news.ycombinator.com/front?day={giorno}"
        try:
            def link_prima_pagina():
                html, _ = scarica_pagina(url)
                link = re.findall(r'<span class="titleline"><a href="([^"]+)"', html)
                if not link:
                    raise ValueError("prima pagina vuota")
                return [link_url for link_url in link if repo_hn(link_url)]

            for link in cache_json(cache / "prima-pagina" / f"{giorno}.json", link_prima_pagina):
                aggiungi(link, url, 0)
        except (OSError, ValueError) as errore:
            errori.append(f"{url}: {type(errore).__name__}")
        giorno += timedelta(days=1)
    return sorted(trovati.values(), key=lambda voce: -voce["punti"]), errori


def github_hn(repos):
    """Una lettura GraphQL per repository, con metadati e asset della stessa release."""
    campi = """
        name nameWithOwner stargazerCount isArchived
        licenseInfo { spdxId }
        description repositoryTopics(first: 100) { nodes { topic { name } } }
        defaultBranchRef { target { oid } }
        object(expression: "HEAD:") { ... on Tree { entries { name type } } }
        latestRelease {
            tagName name isDraft isPrerelease publishedAt url
            releaseAssets(first: 100) {
                nodes { name size digest downloadUrl }
                pageInfo { hasNextPage }
            }
        }
    """
    selezioni = []
    for indice, repo in enumerate(repos):
        owner, name = map(json.dumps, repo.split("/"))
        selezioni.append(f"r{indice}: repository(owner: {owner}, name: {name}) {{ {campi} }}")
    esito = subprocess.run(
        ["gh", "api", "graphql", "--hostname", "github.com", "-f", "query={" + " ".join(selezioni) + "}"],
        capture_output=True, text=True, timeout=60, check=False,
    )
    try:
        risposta = json.loads(esito.stdout)
        dati = risposta["data"]
    except (ValueError, KeyError) as errore:
        raise ValueError("metadati GitHub non disponibili") from errore
    if not isinstance(dati, dict) or any(
        errore.get("type") != "NOT_FOUND" for errore in risposta.get("errors", ())
    ):
        raise ValueError("metadati GitHub incompleti")
    return [dati[f"r{indice}"] for indice in range(len(repos))]


def metadati_hn(candidati, cache, leggi=github_hn):
    directory = cache / "github-con-topic"
    for indice in range(0, len(candidati), 12):
        gruppo = []
        for voce in candidati[indice:indice + 12]:
            repo = voce["repo"]
            owner, name = repo.lower().split("/")
            gruppo.append((voce, directory / owner / f"{name}.json"))
        mancanti = [(voce["repo"], path) for voce, path in gruppo if not path.exists()]
        if mancanti:
            dati = leggi([repo for repo, _ in mancanti])
            for (_, path), dato in zip(mancanti, dati, strict=True):
                cache_json(path, lambda: dato)
        for voce, path in gruppo:
            yield voce, json.loads(path.read_text(encoding="utf-8"))


def release_hn(dato):
    if not dato:
        return {"missing": True}
    return {
        "tag_name": dato["tagName"], "name": dato["name"], "draft": dato["isDraft"],
        "prerelease": dato["isPrerelease"], "published_at": dato["publishedAt"], "html_url": dato["url"],
        "assets_incomplete": dato["releaseAssets"]["pageInfo"]["hasNextPage"],
        "assets": [{"name": asset["name"], "size": asset["size"], "digest": asset["digest"],
                    "browser_download_url": asset["downloadUrl"]} for asset in dato["releaseAssets"]["nodes"]]
        if not dato["releaseAssets"]["pageInfo"]["hasNextPage"] else [],
    }


TESTO_LICENZA = {
    "0BSD": "permission to use, copy, modify, and/or distribute",
    "Apache-2.0": "apache license",
    "AGPL-3.0": "gnu affero general public license",
    "BSD-2-Clause": "redistribution and use in source and binary forms",
    "BSD-3-Clause": "redistribution and use in source and binary forms",
    "BSL-1.0": "boost software license",
    "EPL-1.0": "eclipse public license",
    "EPL-2.0": "eclipse public license",
    "EUPL-1.2": "european union public licence",
    "GPL-2.0": "gnu general public license",
    "GPL-3.0": "gnu general public license",
    "ISC": "permission to use, copy, modify, and/or distribute",
    "LGPL-2.1": "gnu lesser general public license",
    "LGPL-3.0": "gnu lesser general public license",
    "MIT": "permission is hereby granted, free of charge",
    "MPL-2.0": "mozilla public license",
    "MS-PL": "microsoft public license",
    "Unlicense": "free and unencumbered software released into the public domain",
    "Zlib": "this software is provided",
}
NOME_LICENZA = re.compile(r"(?:licen[cs]e|copying)(?:[._-][a-z0-9._-]+)?", re.I)


def filtro_hn(dato, oggi):
    if not dato:
        return "repository non disponibile"
    topics = (dato.get("repositoryTopics") or {}).get("nodes") or []
    motivo = adult_reason({**dato, "topics": [item["topic"]["name"] for item in topics]})
    if motivo:
        return motivo
    if dato["isArchived"]:
        return "repository archiviato"
    if dato["stargazerCount"] <= standard.MIN_STARS:
        return "stelle non oltre 1000"
    if (dato.get("licenseInfo") or {}).get("spdxId") not in TESTO_LICENZA:
        return "licenza open source non riconosciuta"
    release = release_hn(dato.get("latestRelease"))
    if release.get("missing"):
        return "nessuna release"
    if not standard.stable_release(release):
        return "release non stabile"
    anni = standard.age_days(release, oggi)
    if anni is None or not 0 <= anni <= standard.RELEASE_MAX_DAYS:
        return "data della release assente o fuori dal periodo"
    return ""


def licenza_hn(dato, cache, scarica_pagina=scarica):
    repo = dato["nameWithOwner"]
    owner, name = repo.lower().split("/")
    revisione = dato["defaultBranchRef"]["target"]["oid"]
    nomi = sorted(
        (entry["name"] for entry in (dato["object"] or {}).get("entries", [])
         if entry["type"] == "blob" and NOME_LICENZA.fullmatch(entry["name"])),
        key=lambda nome: (len(nome), nome),
    )
    firma = TESTO_LICENZA[dato["licenseInfo"]["spdxId"]]
    for nome in nomi:
        percorso = f"{repo}/{revisione}/{quote(nome)}"
        raw = f"https://raw.githubusercontent.com/{percorso}"
        testo = cache_json(cache / "licenze" / owner / name / f"{revisione}-{nome}.json",
                           lambda: scarica_pagina(raw)[0])
        if len(testo.strip()) >= 200 and firma in " ".join(testo.lower().split()):
            return f"https://github.com/{repo}/blob/{revisione}/{quote(nome)}"
    return None


def giro_hacker_news(cards, cache, oggi, scarica_pagina=scarica, leggi=github_hn):
    candidati, errori = fonti_hacker_news(cache, oggi, scarica_pagina)
    noti = repo_del_catalogo(cards)
    storico = cache / "stato.json"
    gia_valutati = json.loads(storico.read_text(encoding="utf-8")) if storico.exists() else {}
    usati = {c["id"] for c in cards}
    scarti, proposte = Counter(), []
    nuovi = []
    for voce in candidati:
        repo = voce["repo"].lower()
        if repo in noti:
            scarti["già nel catalogo"] += 1
        elif repo in gia_valutati and not gia_valutati[repo]["proposta"]:
            scarti["già scartati"] += 1
        else:
            nuovi.append(voce)
    for voce, dato in metadati_hn(nuovi, cache, leggi):
        motivo = filtro_hn(dato, oggi)
        if motivo:
            scarti[motivo] += 1
            continue
        repo = dato["nameWithOwner"]
        chiave = repo.lower()
        if chiave in noti:
            scarti["già nel catalogo"] += 1
            continue
        if chiave in gia_valutati and not gia_valutati[chiave]["proposta"]:
            scarti["già scartati"] += 1
            continue
        try:
            licenza = licenza_hn(dato, cache, scarica_pagina)
        except (OSError, ValueError, KeyError) as errore:
            errori.append(f"{repo}: licenza non letta ({type(errore).__name__})")
            continue
        if not licenza:
            scarti["testo della licenza non trovato"] += 1
            continue
        release = release_hn(dato["latestRelease"])
        nome = dato["name"]
        scheda = {"id": id_libero(nome, usati), "name": nome, "repo": f"https://github.com/{repo}"}
        sistemi, motivi = {}, {}
        for sistema in standard.SYSTEMS:
            if release["assets_incomplete"]:
                motivi[sistema] = "lista dei pacchetti incompleta nella risposta GitHub"
                continue
            esito = standard.evaluate(scheda, dato["stargazerCount"], release, sistema, oggi)
            if esito["passes"]:
                sistemi[sistema] = {k: esito[k] for k in ("asset", "tag", "sha256", "url", "release_date", "bytes")}
            else:
                motivi[sistema] = esito["why"]
        proposte.append({
            **scheda, "author": repo.split("/")[0], "stars": dato["stargazerCount"],
            "license": dato["licenseInfo"]["spdxId"], "license_url": licenza,
            "releases": f"https://github.com/{repo}/releases",
            "fonte": voce["fonti"][0], "fonti": voce["fonti"],
            "release": {"version": release["tag_name"], "date": release["published_at"][:10], "source": release["html_url"]},
            "da_completare": ["description.it", "description.en", "level", "category", "delivery"],
            "proposta": {"sistemi": sistemi, "non_passa": motivi},
        })
        usati.add(scheda["id"])
        noti.add(repo.lower())
    return proposte, {"trovate": len(candidati), "scartate_per_motivo": dict(scarti), "errori": errori}


def pagina_repo(html):
    """{stars, archived, license} dalla pagina di un repository."""
    stelle = re.search(r'"stargazerCount":(\d+)', html)
    licenza = re.search(r'"spdxId":"([^"]+)"', html)
    return {"stars": int(stelle.group(1)) if stelle else None, "archived": '"isArchived":true' in html,
            "license": licenza.group(1) if licenza else None}


def chiave_repo(url_o_repo):
    url = urlsplit(url_o_repo if "://" in url_o_repo else f"https://github.com/{url_o_repo}")
    repo = "/".join(url.path.strip("/").split("/")[:2]).removesuffix(".git")
    return repo.lower() if url.hostname == "github.com" and REPO_INTERO.fullmatch(repo) else url_o_repo.lower()


def repo_del_catalogo(schede):
    chiavi = set()
    for scheda in schede:
        for campo in ("repo", "releases"):
            if scheda.get(campo):
                chiavi.add(chiave_repo(scheda[campo]))
    return chiavi


def id_libero(nome, usati):
    base = re.sub(r"[^a-z0-9]+", "-", nome.lower()).strip("-") or "app"
    candidato, n = base, 2
    while candidato in usati:
        candidato, n = f"{base}-{n}", n + 1
    return candidato


def valuta(repo, pagina, release, oggi, usati_id, *, ammetti_repo=False, licenze=LICENZE_APERTE):
    """La scheda proposta, o (None, motivo). `pagina` da pagina_repo, `release` dalla cache dello standard."""
    if pagina["stars"] is None:
        return None, "stelle non lette"
    if pagina.get("archived"):
        return None, "repository archiviato"
    licenza = pagina["license"] or ""
    if licenza.removesuffix("-only").removesuffix("-or-later") not in licenze:
        return None, "nessuna licenza open source dichiarata"
    nome = repo.split("/")[1]
    scheda = {"id": id_libero(nome, usati_id), "name": nome, "repo": f"https://github.com/{repo}"}
    sistemi, motivi = {}, {}
    for sistema in standard.SYSTEMS:
        esito = standard.evaluate(scheda, pagina["stars"], release, sistema, oggi)
        if esito["passes"]:
            sistemi[sistema] = {"asset": esito["asset"], "tag": esito["tag"], "sha256": esito["sha256"], "url": esito["url"],
                                "release_date": esito["release_date"], "bytes": esito["bytes"]}
        else:
            motivi[sistema] = esito["why"]
    if not sistemi and not ammetti_repo and not set(motivi.values()) <= SENZA_PACCHETTO:
        return None, "; ".join(sorted(set(motivi.values())))[:160]
    return {
        **scheda, "author": repo.split("/")[0], "license": pagina["license"],
        "releases": f"https://github.com/{repo}/releases", "stars": pagina["stars"],
        "da_completare": ["description.it", "description.en", "level", "category", "alternatives", "license_url", "website",
                          "functions", "agent", "delivery"],
        "proposta": {"sistemi": sistemi, "non_passa": motivi, "solo_repo": not sistemi},
    }, ""


def esegui(cards, cache, max_repo, oggi, scarica_pagina=scarica, trending=TRENDING, liste=LISTE, leggi_release=releases.github):
    """Il giro intero. Torna (proposte, rapporto)."""
    cache.mkdir(parents=True, exist_ok=True)
    percorso_stato = cache / "stato.json"
    stato = json.loads(percorso_stato.read_text(encoding="utf-8")) if percorso_stato.is_file() else {}
    gia_in_catalogo = repo_del_catalogo(cards)
    usati_id = {c["id"] for c in cards}
    fonti = {}
    errori: list[str] = []
    for url in trending:
        try:
            for repo, stelle in da_trending(scarica_pagina(url)[0]):
                fonti.setdefault(repo.lower(), (repo, url, stelle))
        except (OSError, ValueError) as errore:
            errori.append(f"{url}: {errore.__class__.__name__}")
    for repo_lista, ramo in liste:
        try:
            url = f"https://raw.githubusercontent.com/{repo_lista}/{ramo}/README.md"
            testo, _ = scarica_pagina(url)
            for repo in da_lista(testo):
                fonti.setdefault(repo.lower(), (repo, url, None))
        except (OSError, ValueError) as errore:
            errori.append(f"{repo_lista}: {errore.__class__.__name__}")
    fonti_totali, fonti_fallite = len(trending) + len(liste), len(errori)
    da_valutare, saltati_catalogo, saltati_stato = [], 0, 0
    for repo, fonte, stelle in fonti.values():
        if chiave_repo(repo) in gia_in_catalogo:
            saltati_catalogo += 1
            continue
        visto = stato.get(repo.lower())
        if visto:
            saltati_stato += 1
            continue
        da_valutare.append((repo, fonte, stelle))
    release_cache = standard.Cache(cache / "release", leggi_release)
    selezionati = da_valutare[:max_repo]
    proposte, scartati = [], {}
    for repo, fonte, stelle in selezionati:
        try:
            pagina_html, _ = scarica_pagina(f"https://github.com/{repo}")
            pagina = pagina_repo(pagina_html)
            if stelle and pagina["stars"] is None:
                pagina["stars"] = stelle
            descrizione = re.search(r'<meta name="description" content="([^"]*)"', pagina_html)
            topics = re.findall(r'<a(?=[^>]*\bdata-component="TopicTag")[^>]* href="/topics/([\w-]+)"', pagina_html)
            motivo_adulti = adult_reason({
                "description": unescape(descrizione[1]) if descrizione else None,
                "topics": topics,
                "isNsfw": bool(re.search(r'"isNsfw"\s*:\s*true\b', pagina_html)),
            })
            if motivo_adulti:
                scheda, motivo = None, motivo_adulti
            elif pagina["stars"] is None or pagina["stars"] <= standard.MIN_STARS or pagina["archived"]:
                scheda, motivo = None, "stelle non oltre 1000" if pagina["stars"] is not None and not pagina["archived"] else "archiviato o senza stelle"
            elif pagina["license"] not in LICENZE_APERTE:
                scheda, motivo = None, "nessuna licenza open source dichiarata"
            else:
                release = release_cache.release(repo)
                scheda, motivo = valuta(repo, pagina, release, oggi, usati_id)
        except (OSError, ValueError, subprocess.TimeoutExpired) as errore:
            errori.append(f"{repo}: {errore.__class__.__name__}")
            continue  # non si ricorda: riprova domani
        stato[repo.lower()] = {"data": oggi.isoformat(), "proposta": scheda is not None}
        if scheda:
            scheda["fonte"] = fonte
            usati_id.add(scheda["id"])
            proposte.append(scheda)
        else:
            scartati[motivo] = scartati.get(motivo, 0) + 1
    write_atomic(percorso_stato, json.dumps(stato, ensure_ascii=False, sort_keys=True) + "\n")
    rapporto = {"giorno": oggi.isoformat(), "fonti_totali": fonti_totali, "fonti_fallite": fonti_fallite, "letti_dalle_fonti": len(fonti), "gia_in_catalogo": saltati_catalogo,
                "gia_valutati": saltati_stato, "valutati_oggi": len(selezionati),
                "ancora_da_valutare": len(da_valutare) - len(selezionati), "proposte": len(proposte),
                "scartati_perche": dict(sorted(scartati.items(), key=lambda riga: -riga[1])), "errori": errori}
    return proposte, rapporto


def testo_rapporto(proposte, rapporto, topic=False):
    righe = [f"# App nuove, giro del {rapporto['giorno']}", "",
             f"Letti dalle fonti: {rapporto['letti_dalle_fonti']} repository. Già nel catalogo: {rapporto['gia_in_catalogo']}. "
             f"Già valutati prima di questo giro: {rapporto['gia_valutati']}. Valutati oggi: {rapporto['valutati_oggi']} "
             f"(ancora in coda: {rapporto['ancora_da_valutare']}). **Proposte: {rapporto['proposte']}.**", ""]
    if proposte:
        righe += ["| App | Stelle | Licenza | Sistemi che passano | Fonte |", "|---|---:|---|---|---|"]
        for p in proposte:
            sistemi = ", ".join(f"{s} ({v['asset']})" for s, v in p["proposta"]["sistemi"].items())
            sistemi = sistemi or "Solo repo"
            righe.append(f"| [{p['name']}]({p['repo']}) | {p['stars']} | {p['license']} | {sistemi} | {p['fonte']} |")
        righe.append("")
    if rapporto["scartati_perche"]:
        righe += ["Scartati, per motivo:", ""] + [f"- {motivo}: {n}" for motivo, n in rapporto["scartati_perche"].items()] + [""]
    if rapporto["errori"]:
        righe += ["Pagine non lette (si ritenta domani):", ""] + [f"- {e}" for e in rapporto["errori"]] + [""]
    if topic:
        righe += ["I pacchetti in tabella sono candidati. Gli esiti effettivi di «Installa» vengono dal controllo automatico."]
    elif rapporto.get("topic_desktop"):
        righe.append("Le proposte richiedono revisione editoriale e lettura della licenza. Il controllo automatico decide se mostrare Installa per ogni sistema.")
    else:
        righe += ["Le schede proposte hanno solo i campi che le pagine danno; `da_completare` elenca il resto. Nessuna app è nel catalogo "
                  "finché le schede non sono state completate e integrate."]
    return "\n".join(righe) + "\n"


def ricostruisci_hacker_news(rilevazioni, uscita):
    """Rigenera il rapporto pubblicato dai dati del giro, senza rileggere le fonti live."""
    import controllo_automatico as controllo

    snapshot = controllo.read_json(rilevazioni)
    giorno = date.fromisoformat(snapshot["giorno"])
    esiti_path = rilevazioni.with_name(f"{giorno}-hacker-news-esiti.json")
    esiti_auto = controllo.read_json(esiti_path)
    data_esiti = date.fromisoformat(esiti_auto["date"])
    esiti_freschi = 0 <= (giorno - data_esiti).days <= controllo.STALE_DAYS
    if "catalogo_del_giro" in snapshot:
        catalogo = snapshot["catalogo_del_giro"]
        cards = catalogo["schede"]
        auto = catalogo["controllo_automatico"]
    else:
        cards = {card["id"]: card for card in controllo.read_json(CARDS)}
        auto = controllo.read_json(controllo.AUTO)
    schede, mac = [], []
    offerte = {sistema: set() for sistema in ("macos", "linux", "windows")}
    for app_id, rilevata in snapshot["schede"].items():
        card = cards[app_id]
        stelle = card["stars"]["count"]
        sistemi = {}
        if rilevata:
            release = release_hn(rilevata["release"])
            if (release["tag_name"], release["html_url"]) != (card["release"]["version"], card["release"]["source"]):
                raise ValueError(f"{app_id}: release diversa da quella del giro")
            # Una discordanza nel manifesto della release sospende la lettura statica Mac.
            digest_discordante = any(
                righe.get(app_id, {}).get("why") == controllo.DIGEST_MISMATCH
                for righe in esiti_auto["systems"].values()
            )
            for sistema, lettura in rilevata["letture"].items():
                if sistema not in standard.SYSTEMS:
                    raise ValueError(f"{app_id}: sistema {sistema} sconosciuto")
                nome = lettura["asset"]
                esito = standard.evaluate(card, stelle, release, sistema, giorno, preferred=nome)
                if not esito["passes"] or esito["asset"] != nome:
                    raise ValueError(f"{app_id}: pacchetto {nome} senza riscontro nello standard")
                esito_auto = esiti_auto["systems"].get(sistema, {}).get(app_id, {})
                esito = verifica_esito_hn(controllo, release, esito, esito_auto, rilevata.get("hash_manifesto", {}))
                os_name, arch = sistema.split("/")
                voce = auto.get(os_name, {}).get(arch, {}).get(app_id)
                offerta = bool(esito["passes"] and esiti_freschi and esito_auto.get("offered") is True
                               and voce and controllo.is_fresh(voce, giorno) and controllo.offers(voce)
                               and all(voce.get(k) == esito.get(v) for k, v in
                                       (("tag", "tag"), ("asset", "asset"), ("sha256", "sha256"), ("size", "bytes"))))
                if offerta:
                    offerte[os_name].add(app_id)
                if sistema == "macos/arm64" and digest_discordante and not offerta:
                    esito.update(passes=False, why="digest discordante nella stessa release")
                esito["offered"] = offerta
                if esito_auto.get("note"):
                    esito["note"] = esito_auto["note"]
                sistemi[sistema] = esito
                if sistema == "macos/arm64" and esito["passes"] and not offerta:
                    mac.append({"id": app_id, **{k: esito[k] for k in ("url", "asset", "sha256", "bytes")}})
        schede.append({
            **{k: card[k] for k in ("id", "name", "repo")}, "stars": stelle,
            **{k: card[k] for k in ("license", "license_url", "release", "delivery")},
            "fonte": card["review"]["sources"][0], "proposta": {"sistemi": sistemi},
        })
    esiti = snapshot["esiti"]
    if snapshot["trovate"] != len(schede) + sum(esiti.values()):
        raise ValueError("i totali del censimento Hacker News non coincidono")
    rapporto = {
        "trovate": snapshot["trovate"], "entrate": len(schede),
        "installa": {os_name: len(ids) for os_name, ids in offerte.items()},
        "solo_repo": sum(scheda["delivery"] == "repo" for scheda in schede),
        "letture_mac": len(mac), "esiti": esiti,
    }
    risultato = {"giorno": giorno.isoformat(), "rapporto": rapporto, "schede": schede}
    base = f"{giorno}-hacker-news"
    nome_mac = f"{base}-mac-list.json"
    uscita.mkdir(parents=True, exist_ok=True)
    (uscita / f"{base}.json").write_text(json.dumps(risultato, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    (uscita / nome_mac).write_text(json.dumps(sorted(mac, key=lambda voce: voce["id"]), indent=2) + "\n", encoding="utf-8")
    (uscita / f"{base}.md").write_text(rapporto_hacker_news(risultato, nome_mac), encoding="utf-8")


def verifica_esito_hn(controllo, release, candidato, esito_auto, hash_manifesto):
    """Una rilevazione di release non sostituisce un esito del controllo automatico."""
    esito = dict(candidato)
    campi = ("tag", "asset", "sha256", "bytes", "url", "release_date")
    if esito_auto.get("passes") is not True:
        esito.update(passes=False, why=esito_auto.get("why", "esito del controllo automatico assente"))
    elif any(esito_auto.get(k) != candidato[k] for k in campi):
        esito.update(passes=False, why="il pacchetto del controllo automatico è diverso")
    else:
        testo = "\n".join(f"{digest}  {nome}" for nome, digest in hash_manifesto.items())
        if not controllo.sums_agree(release, candidato["asset"], candidato["sha256"], lambda _: testo,
                                    require_listed=True):
            esito.update(passes=False, why="hash assente o diverso nel manifesto SHA256SUMS")
    return esito


def rapporto_hacker_news(risultato, nome_mac):
    rapporto = risultato["rapporto"]
    installa = rapporto["installa"]
    righe = [
        f"# App nuove da Hacker News, {risultato['giorno']}", "",
        "Show HN e prima pagina corrente via Algolia, prime pagine storiche dall’archivio ufficiale. "
        "[Algolia](https://hn.algolia.com/api) · [Archivio Hacker News](https://news.ycombinator.com/front)", "",
        f"**{numero_it(rapporto['trovate'])} repository trovati, {rapporto['entrate']} schede entrate, {rapporto['solo_repo']} solo repo.**",
        f"Installa disponibile su macOS per {installa['macos']} app, su Linux per {installa['linux']} e su Windows per "
        f"{installa['windows']}. Restano **{rapporto['letture_mac']} letture statiche** di pacchetti per Mac Apple silicon. "
        f"[Elenco per il MAIN]({nome_mac})", "", "## Esiti del censimento", "",
    ]
    for motivo, n in sorted(rapporto["esiti"].items(), key=lambda riga: -riga[1]):
        righe.append(f"- {motivo.capitalize()} — {numero_it(n)}")
    righe += ["", "## Schede entrate", "", "| App | Stelle | Licenza letta | Installa | Lettura Mac | Fonte |",
              "|---|---:|---|---|---|---|"]
    for scheda in risultato["schede"]:
        sistemi = scheda["proposta"]["sistemi"]
        offerti = ", ".join(s for s, esito in sistemi.items() if esito["offered"]) or "—"
        esito_mac = sistemi.get("macos/arm64", {})
        mac = esito_mac["asset"] if esito_mac.get("passes") and not esito_mac["offered"] else "—"
        righe.append(
            f"| [{scheda['name']}]({scheda['repo']}) | {numero_it(scheda['stars'])} | "
            f"[{scheda['license']}]({scheda['license_url']}) | {offerti} | {mac} | [Hacker News]({scheda['fonte']}) |"
        )
    return "\n".join(righe) + "\n"


def numero_it(n):
    return f"{n:,}".replace(",", ".")


def importa(argv):
    """Importa candidati per il controllo automatico e per il generatore di schede."""
    import importatore_fonti as fonti

    parser = argparse.ArgumentParser(description=importa.__doc__)
    parser.add_argument("--cache", required=True, type=Path)
    parser.add_argument("--out", type=Path, default=ROOT / "data/importatore/candidati")
    parser.add_argument("--data", type=date.fromisoformat, default=datetime.now(timezone.utc).date())
    parser.add_argument("--campione", type=int, default=0, help="limita le fonti paginate per un giro di prova")
    parser.add_argument("--fonte", choices=fonti.PRIORITA, action="append", help="limita il giro alle fonti indicate")
    args = parser.parse_args(argv)
    if args.campione < 0:
        parser.error("--campione deve essere positivo o zero")
    if (args.campione or args.fonte) and args.out.resolve() == (ROOT / "data/importatore/candidati").resolve():
        parser.error("specificare --out per un giro parziale")

    lettori = {
        "ecosyste-repos": fonti.ecos_repos,
        "ecosyste-awesome": fonti.ecos_awesome,
        "homebrew": fonti.homebrew,
        "winget": fonti.winget,
        "flathub": fonti.flathub,
        "snap": fonti.snap,
        **{"ecosyste-" + nome: fonti.ecos_packages for nome in fonti.REGISTRI},
        "github-search": fonti.github_search,
        "github-trending": lambda *a: fonti.github_trending(*a, interpreta=da_trending),
        "gittrend": lambda *a: fonti.gittrend(*a, interpreta=da_trending),
        "openalternative": fonti.openalternative,
        **{"telegram-" + nome.lower(): lambda *a: fonti.telegram(*a, interpreta=da_lista) for nome in fonti.TELEGRAM},
    }
    sorgenti = {nome: lettori[nome] for nome in fonti.PRIORITA if not args.fonte or nome in args.fonte}
    try:
        # Un giro con un'altra data apre una cache nuova. La data resta stabile alla ripresa.
        cache = fonti.Cache(args.cache / args.data.isoformat(), USER_AGENT)
        catalogo = json.loads(CARDS.read_text(encoding="utf-8"))
        esito = fonti.giro(cache, args.out, catalogo, args.data, args.campione, sorgenti,
                           salva_parziale=bool(args.campione or args.fonte))
    except (OSError, ValueError) as errore:
        print(f"Importazione interrotta: {errore}", file=sys.stderr)
        return 1
    print(json.dumps({"fonti": esito, "richieste": cache.richieste, "risposte_in_cache": cache.riusi}, ensure_ascii=False))
    return int(any("errore" in risultato for risultato in esito.values()))


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--cache", type=Path, help="cartella che ricorda cosa è già stato valutato (e dove vanno il testo della PR e, senza --apri-pr, le proposte)")
    parser.add_argument("--max-repo", type=int, help="limite facoltativo di repository per una prova")
    parser.add_argument("--topic-stelle-min", type=int, default=standard.MIN_STARS,
                        help="soglia esclusiva per la ricerca per topic (minimo 1000)")
    parser.add_argument("--out", type=Path, help="dove scrivere le proposte (con --apri-pr: docs/proposte/app-nuove del repo; senza: CACHE/proposte, fuori dalla copia)")
    parser.add_argument("--apri-pr", action="store_true", help="ramo, commit, push e gh pr create")
    fonte = parser.add_mutually_exclusive_group()
    fonte.add_argument("--topic-desktop", action="store_true", help="cerca solo nei topic GitHub desktop")
    fonte.add_argument("--hacker-news", action="store_true", help="solo Hacker News, senza tetto di repository")
    fonte.add_argument("--riproduci-hacker-news", type=Path, metavar="RILEVAZIONI",
                       help="rigenera offline le proposte pubblicate e la mac-list dalle rilevazioni del giro")
    fonte.add_argument("--topic-uso", action="store_true", help="cerca solo nei topic GitHub d'uso, senza limite giornaliero")
    parser.add_argument("--stato-precedente", type=Path, help="stato.json di un giro precedente per escludere gli scarti")
    argomenti = parser.parse_args(argv)
    if argomenti.riproduci_hacker_news:
        if not argomenti.out or argomenti.apri_pr:
            parser.error("--riproduci-hacker-news richiede --out e non accetta --apri-pr")
        try:
            ricostruisci_hacker_news(argomenti.riproduci_hacker_news, argomenti.out)
        except (OSError, ValueError, KeyError) as errore:
            print(f"Rapporto Hacker News interrotto: {errore}", file=sys.stderr)
            return 1
        return 0
    if argomenti.cache is None:
        parser.error("--cache è obbligatorio per scoprire nuovi repository")
    if argomenti.max_repo is not None and argomenti.max_repo < 1:
        parser.error("--max-repo deve essere positivo")
    if argomenti.topic_desktop and argomenti.apri_pr:
        parser.error("le proposte da topic richiedono revisione editoriale prima della PR")
    if argomenti.topic_stelle_min < standard.MIN_STARS:
        parser.error("--topic-stelle-min deve essere almeno 1000")
    oggi = datetime.now(timezone.utc).date()
    if argomenti.stato_precedente and not argomenti.topic_uso:
        parser.error("--stato-precedente richiede --topic-uso")
    if argomenti.topic_uso:
        if argomenti.apri_pr:
            parser.error("--topic-uso scrive proposte da completare prima dell'apertura della PR")
        try:
            cards = json.loads(CARDS.read_text(encoding="utf-8"))
            cards += json.loads(AI_CARDS.read_text(encoding="utf-8"))["entries"]
            esclusi = []
            stato_precedente = argomenti.stato_precedente or argomenti.cache / "stato.json"
            if argomenti.stato_precedente or stato_precedente.is_file():
                stato = json.loads(stato_precedente.read_text(encoding="utf-8"))
                esclusi = [repo.lower() for repo, esito in stato.items() if esito.get("proposta") is False]
            proposte, rapporto = esegui_topic(cards, argomenti.cache, oggi, esclusi)
            uscita = argomenti.out or argomenti.cache / "proposte"
            uscita.mkdir(parents=True, exist_ok=True)
            base = uscita / f"{oggi.isoformat()}-topic-uso"
            base.with_suffix(".json").write_text(
                json.dumps({"giorno": oggi.isoformat(), "schede": proposte}, ensure_ascii=False, indent=1) + "\n",
                encoding="utf-8")
            base.with_suffix(".md").write_text(testo_rapporto(proposte, rapporto, topic=True), encoding="utf-8")
            print(json.dumps(rapporto, ensure_ascii=False))
            return int(bool(rapporto["fonti_fallite"] or rapporto["errori"]))
        except (OSError, ValueError) as errore:
            print(f"RIFIUTATO: {errore}", file=sys.stderr)
            return 1
    if argomenti.hacker_news:
        if argomenti.apri_pr:
            parser.error("--hacker-news richiede la revisione delle proposte prima di aprire una PR")
        try:
            cards = json.loads(CARDS.read_text(encoding="utf-8"))
            cards.extend(json.loads(AI_CARDS.read_text(encoding="utf-8"))["entries"])
            proposte, rapporto = giro_hacker_news(cards, argomenti.cache, oggi)
            uscita = argomenti.out or argomenti.cache / "proposte"
            uscita.mkdir(parents=True, exist_ok=True)
            file = uscita / f"{oggi.isoformat()}-hacker-news.json"
            file.write_text(json.dumps({"giorno": oggi.isoformat(), "schede": proposte, "rapporto": rapporto},
                                       ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
            print(f"{file}: {len(proposte)} proposte su {rapporto['trovate']} repository")
            return int(bool(rapporto["errori"]))
        except (OSError, ValueError, subprocess.TimeoutExpired) as errore:
            print(f"Giro Hacker News interrotto: {errore}", file=sys.stderr)
            return 1
    ramo = f"f/app-nuove-{oggi.isoformat()}"
    titolo_generico = f"App nuove: proposte del {oggi.isoformat()}"
    # Senza PR niente entra nella copia: le proposte stanno nella cache (una copia con un file in più non è pulita e il giro dopo si fermerebbe).
    uscita = argomenti.out or (USCITA if argomenti.apri_pr else argomenti.cache / "proposte")
    scritti: list[Path] = []
    try:
        with pr_automatica.Guardia() as guardia:
            pr_automatica.verifica_pulita()  # una copia già modificata si ferma qui, prima di tutto, e niente viene ripristinato
            if argomenti.apri_pr:
                if not pr_automatica.prepara_ramo(ramo):
                    esito = pr_automatica.riprendi(ramo, titolo_generico, argomenti.cache / "pr")
                    guardia.finito()
                    print(f"{esito['nota']} {esito['pr'] or ''}".strip(), file=sys.stderr if esito["errore"] else sys.stdout)
                    return 1 if esito["errore"] else 0
                guardia.attiva(lambda: scritti)  # da qui, se il giro non finisce (errore, SIGTERM) i file del giorno si tolgono, anche dall'indice
            cards = json.loads(CARDS.read_text(encoding="utf-8"))
            cards.extend(json.loads(AI_CARDS.read_text(encoding="utf-8"))["entries"])
            if argomenti.topic_desktop:
                proposte, rapporto = esegui_topic_desktop(cards, argomenti.cache, oggi, argomenti.topic_stelle_min)
            else:
                proposte, rapporto = esegui(cards, argomenti.cache, argomenti.max_repo, oggi, scarica_pagina=scarica)
            if rapporto["fonti_fallite"] and rapporto["fonti_fallite"] >= rapporto["fonti_totali"]:
                # Nessuna fonte ha risposto (rete giù, GitHub irraggiungibile): non è «nessuna novità», è un giro non fatto. Systemd lo ritenta.
                print(f"FALLITO: nessuna fonte ha risposto ({rapporto['fonti_fallite']} su {rapporto['fonti_totali']}): {'; '.join(rapporto['errori'][:4])}", file=sys.stderr)
                return 1
            if not proposte:
                guardia.finito()
                print(testo_rapporto(proposte, rapporto))
                print("Nessuna proposta oggi: niente file, niente PR.")
                return 0
            uscita.mkdir(parents=True, exist_ok=True)
            giorno = f"{oggi.isoformat()}-topic-desktop" if argomenti.topic_desktop else oggi.isoformat()
            file_json, file_md = uscita / f"{giorno}.json", uscita / f"{giorno}.md"
            scritti.extend([file_json, file_md])
            file_json.write_text(json.dumps({"giorno": oggi.isoformat(), "schede": proposte}, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
            file_md.write_text(testo_rapporto(proposte, rapporto), encoding="utf-8")
            titolo = f"App nuove: {len(proposte)} proposte del {oggi.isoformat()}"
            esito = pr_automatica.pubblica(ramo, titolo, testo_rapporto(proposte, rapporto), scritti,
                                           f"App nuove: {len(proposte)} proposte del {oggi.isoformat()}", argomenti.cache / "pr",
                                           apri_pr=argomenti.apri_pr)
            guardia.finito()
            print(f"{titolo}. {esito['nota']} {esito['pr'] or ''}".strip(), file=sys.stderr if esito["errore"] else sys.stdout)
            if not argomenti.apri_pr:
                print(f"Proposte in {uscita}.")
            return 1 if esito["errore"] else 0
    except (pr_automatica.Errore, pr_automatica.Interrotto, OSError, ValueError) as errore:
        print(f"RIFIUTATO: {errore}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(importa(sys.argv[2:]) if sys.argv[1:2] == ["importa"] else main())
