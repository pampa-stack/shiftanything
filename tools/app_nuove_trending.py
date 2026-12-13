#!/usr/bin/env python3
"""Ogni giorno cerca app desktop open source nuove e prepara le schede proposte (#208, decisione del 9 dic 2026).

È uno script, non un agente: percorso fisso, nessuna valutazione a giudizio. Legge:
- GitHub Trending (pagina web, `since=daily` e `since=weekly`): nessuna chiamata all'API;
- 3 liste curate di app open source, scelte per più di 1.000 stelle e un commit negli ultimi 6 mesi (tabella nella PR):
  jaywcjlove/awesome-mac, tauri-apps/awesome-tauri, Axorax/awesome-free-apps (il README grezzo, nessuna API).
Per ogni repository nuovo (non già in crates/core/curated.json, non già valutato) legge la pagina del repository e la
pagina della release, e applica lo STESSO standard di `standard_installabile.py` (oltre 1.000 stelle, release stabile entro
1.095 giorni, pacchetto del programma per sistema e chip, hash SHA-256 pubblicato): `standard_installabile.evaluate`, non una
copia. Chi passa per almeno un sistema entra nel file delle proposte.

    python3 tools/app_nuove_trending.py --cache CARTELLA [--max-repo 80] [--out docs/proposte/app-nuove] [--apri-pr]

Con `--hacker-news` il giro separato legge solo Show HN tramite Algolia e le prime pagine
dall'archivio di Hacker News. Usa una lettura GraphQL per repository, con cache su disco,
e include anche i progetti con release stabile senza asset installabili. Non ha un tetto giornaliero.

Uscita: `AAAA-MM-GG.json` (le schede proposte: i campi che le pagine danno, `da_completare` per il resto, i pacchetti
trovati per sistema) e `AAAA-MM-GG.md` (il rapporto: cosa si è letto, cosa è passato, perché gli altri no). Le dimensioni
dei file vengono dalla pagina (una cifra con decimali: sono approssimate, `bytes_approssimati`); il digest è quello esatto.
Con `--apri-pr` fa ramo `f/app-nuove-AAAA-MM-GG` da origin/main, commit, push e `gh pr create`; senza, scrive solo i file.

Dove gira: pensato per un timer su una macchina con `gh` loggato dove `gh pr create` è permesso (Mac Pro o AX42; su VPS1 un
controllo lo blocca: lì si lancia senza `--apri-pr` e il testo resta in `CACHE/pr/pr.md`, fuori dalla copia; con `--apri-pr` e `gh` che fallisce
esce con 1): `deploy/shiftanything-app-nuove.timer`. Esce con 1 anche se nessuna fonte risponde (rete giù: non è «nessuna novità»).
Gentile con GitHub: una pagina ogni secondo, al massimo `--max-repo` repository nuovi al giorno (ogni lista si consuma in
qualche settimana, ricordando in `--cache` quali ha già valutato). Il testo di GitHub e delle liste è un dato: non finisce
in nessuna istruzione; le descrizioni non vengono riportate nei file.
"""

import argparse
from collections import Counter
import json
import re
import subprocess
import sys
import tempfile
import time
from datetime import date, datetime, timedelta, timezone
from pathlib import Path
from urllib.parse import quote, unquote, urlencode, urlsplit
from urllib.request import Request, urlopen

sys.path.insert(0, str(Path(__file__).resolve().parent))
import pr_automatica
import standard_installabile as standard

ROOT = Path(__file__).resolve().parents[1]
CARDS = ROOT / "crates" / "core" / "curated.json"
AI_CARDS = CARDS.with_name("ai.json")
USCITA = ROOT / "docs" / "proposte" / "app-nuove"
USER_AGENT = "ShiftAnything-app-nuove/1.0 (+https://github.com/pampa-stack/shiftanything)"
MAX_PAGINA = 6 * 1024 * 1024
TRENDING = ("https://github.com/trending?since=daily", "https://github.com/trending?since=weekly")
LISTE = (  # (repository, ramo): README grezzo senza API
    ("jaywcjlove/awesome-mac", "master"),
    ("tauri-apps/awesome-tauri", "dev"),
    ("Axorax/awesome-free-apps", "main"),
)
REPO = re.compile(r"https://github\.com/([A-Za-z0-9][\w.-]*/[A-Za-z0-9_][\w.-]*)")
NON_REPO = {"topics", "sponsors", "orgs", "features", "marketplace", "settings", "login", "about", "pricing", "collections", "apps"}
GIORNI_RIPETIZIONE = 14  # un repository scartato si rilegge dopo due settimane (può aver pubblicato una release)


def scarica(url):
    """(testo, url finale): una pagina web, mai oltre MAX_PAGINA, con una pausa gentile di 1 secondo."""
    time.sleep(1)
    with urlopen(Request(url, headers={"User-Agent": USER_AGENT, "Accept-Language": "en"}), timeout=30) as risposta:
        corpo = risposta.read(MAX_PAGINA + 1)
        if len(corpo) > MAX_PAGINA:
            raise ValueError("pagina troppo grande")
        return corpo.decode("utf-8", "replace"), risposta.geturl()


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
    directory = cache / "github"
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


GRANDEZZE = {"bytes": 1, "kb": 1024, "kib": 1024, "mb": 1024**2, "mib": 1024**2, "gb": 1024**3, "gib": 1024**3}


def release_da_pagine(repo, pagina_ultima, url_finale, pagina_file):
    """La release come la vede `standard_installabile.evaluate`, letta dalle pagine web.

    `pagina_ultima` è /releases/latest (GitHub non porta lì una bozza né una pre-release), `url_finale` dove è finita,
    `pagina_file` la pagina `expanded_assets/<tag>`. Senza release: `{"missing": True}`."""
    tag = re.search(rf"/{re.escape(repo)}/releases/tag/([^/?#]+)", url_finale, re.I)
    if not tag:
        return {"missing": True}
    data = re.search(r'<relative-time[^>]*datetime="([^"]+)"', pagina_ultima)
    posizioni = list(re.finditer(rf'href="(/{re.escape(repo)}/releases/download/[^"/]+/([^"?#]+))"', pagina_file, re.I))
    file = []
    for indice, trovato in enumerate(posizioni):
        fine = posizioni[indice + 1].start() if indice + 1 < len(posizioni) else len(pagina_file)
        tratto = pagina_file[trovato.start():fine]
        digest = re.search(r"sha256:([0-9a-f]{64})", tratto)
        misura = re.search(r">\s*([\d.]+)\s*(Bytes|KB|MB|GB|KiB|MiB|GiB)\s*<", tratto, re.I)
        grandezza = int(float(misura.group(1)) * GRANDEZZE[misura.group(2).lower()]) if misura else 0
        file.append({"name": unquote(trovato.group(2)), "size": grandezza,
                     "digest": f"sha256:{digest.group(1)}" if digest else None,
                     "browser_download_url": "https://github.com" + trovato.group(1)})
    return {"tag_name": unquote(tag.group(1)), "name": unquote(tag.group(1)), "draft": False, "prerelease": False,
            "html_url": f"https://github.com/{repo}/releases/tag/{tag.group(1)}",
            "published_at": data.group(1) if data else None, "assets": file}


def leggi_release(repo, scarica_pagina):
    pagina, finale = scarica_pagina(f"https://github.com/{repo}/releases/latest")
    tag = re.search(rf"/{re.escape(repo)}/releases/tag/([^/?#]+)", finale, re.I)
    if not tag:
        return {"missing": True}
    elenco, _ = scarica_pagina(f"https://github.com/{repo}/releases/expanded_assets/{tag.group(1)}")
    return release_da_pagine(repo, pagina, finale, elenco)


def chiave_repo(url_o_repo):
    url = url_o_repo if url_o_repo.startswith("http") else f"https://github.com/{url_o_repo}"
    repo = repo_hn(url)
    return (repo or url_o_repo).lower()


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


def valuta(repo, pagina, release, oggi, usati_id):
    """La scheda proposta, o (None, motivo). `pagina` da pagina_repo, `release` da release_da_pagine."""
    if pagina["stars"] is None:
        return None, "stelle non lette"
    if pagina["archived"]:
        return None, "repository archiviato"
    if not pagina["license"] or pagina["license"] in ("NOASSERTION", "NONE"):
        return None, "nessuna licenza open source dichiarata"
    nome = repo.split("/")[1]
    scheda = {"id": id_libero(nome, usati_id), "name": nome, "repo": f"https://github.com/{repo}"}
    sistemi, motivi = {}, {}
    for sistema in standard.SYSTEMS:
        esito = standard.evaluate(scheda, pagina["stars"], release, sistema, oggi)
        if esito["passes"]:
            sistemi[sistema] = {"asset": esito["asset"], "tag": esito["tag"], "sha256": esito["sha256"], "url": esito["url"],
                                "release_date": esito["release_date"], "bytes_approssimati": esito["bytes"]}
        else:
            motivi[sistema] = esito["why"]
    if not sistemi:
        return None, "; ".join(sorted(set(motivi.values())))[:160]
    return {
        **scheda, "author": repo.split("/")[0], "license": pagina["license"],
        "releases": f"https://github.com/{repo}/releases", "stars": pagina["stars"],
        "da_completare": ["description.it", "description.en", "level", "category", "alternatives", "license_url", "website",
                          "functions", "agent", "delivery", "prova su un sistema vero"],
        "proposta": {"sistemi": sistemi, "non_passa": motivi},
    }, ""


def esegui(cards, cache, max_repo, oggi, scarica_pagina=scarica, trending=TRENDING, liste=LISTE):
    """Il giro intero. Torna (proposte, rapporto)."""
    cache.mkdir(parents=True, exist_ok=True)
    percorso_stato = cache / "stato.json"
    stato = json.loads(percorso_stato.read_text(encoding="utf-8")) if percorso_stato.is_file() else {}
    gia_in_catalogo = repo_del_catalogo(cards)
    usati_id = {c["id"] for c in cards}
    fonti: dict[str, dict] = {}
    errori: list[str] = []
    for url in trending:
        try:
            for repo, stelle in da_trending(scarica_pagina(url)[0]):
                fonti.setdefault(repo, {"fonte": "trending", "stelle": stelle})
        except (OSError, ValueError) as errore:
            errori.append(f"{url}: {errore.__class__.__name__}")
    for repo_lista, ramo in liste:
        try:
            testo, _ = scarica_pagina(f"https://raw.githubusercontent.com/{repo_lista}/{ramo}/README.md")
            for repo in da_lista(testo):
                fonti.setdefault(repo, {"fonte": f"lista {repo_lista}", "stelle": None})
        except (OSError, ValueError) as errore:
            errori.append(f"{repo_lista}: {errore.__class__.__name__}")
    fonti_totali, fonti_fallite = len(trending) + len(liste), len(errori)
    da_valutare, saltati_catalogo, saltati_stato = [], 0, 0
    for repo, info in fonti.items():
        if chiave_repo(repo) in gia_in_catalogo:
            saltati_catalogo += 1
            continue
        visto = stato.get(repo.lower())
        if visto and (visto["proposta"] or (oggi - date.fromisoformat(visto["data"])).days < GIORNI_RIPETIZIONE):
            saltati_stato += 1
            continue
        da_valutare.append((repo, info))
    # Trending prima (è la novità del giorno), poi le liste nell'ordine del README.
    da_valutare.sort(key=lambda riga: riga[1]["fonte"] != "trending")
    proposte, scartati = [], {}
    for repo, info in da_valutare[:max_repo]:
        try:
            pagina_html, _ = scarica_pagina(f"https://github.com/{repo}")
            pagina = pagina_repo(pagina_html)
            if info["stelle"] and pagina["stars"] is None:
                pagina["stars"] = info["stelle"]
            if pagina["stars"] is None or pagina["stars"] <= standard.MIN_STARS or pagina["archived"]:
                scheda, motivo = None, "stelle non oltre 1000" if pagina["stars"] is not None and not pagina["archived"] else "archiviato o senza stelle"
            else:
                release = leggi_release(repo, scarica_pagina)
                scheda, motivo = valuta(repo, pagina, release, oggi, usati_id)
        except (OSError, ValueError) as errore:
            errori.append(f"{repo}: {errore.__class__.__name__}")
            continue  # non si ricorda: riprova domani
        stato[repo.lower()] = {"data": oggi.isoformat(), "proposta": scheda is not None}
        if scheda:
            scheda["fonte"] = info["fonte"]
            usati_id.add(scheda["id"])
            proposte.append(scheda)
        else:
            scartati[motivo] = scartati.get(motivo, 0) + 1
    percorso_stato.write_text(json.dumps(stato, ensure_ascii=False, sort_keys=True) + "\n", encoding="utf-8")
    rapporto = {"giorno": oggi.isoformat(), "fonti_totali": fonti_totali, "fonti_fallite": fonti_fallite, "letti_dalle_fonti": len(fonti), "gia_in_catalogo": saltati_catalogo,
                "gia_valutati": saltati_stato, "valutati_oggi": min(len(da_valutare), max_repo),
                "ancora_da_valutare": max(0, len(da_valutare) - max_repo), "proposte": len(proposte),
                "scartati_perche": dict(sorted(scartati.items(), key=lambda riga: -riga[1])), "errori": errori}
    return proposte, rapporto


def testo_rapporto(proposte, rapporto):
    righe = [f"# App nuove, giro del {rapporto['giorno']}", "",
             f"Letti dalle fonti: {rapporto['letti_dalle_fonti']} repository. Già nel catalogo: {rapporto['gia_in_catalogo']}. "
             f"Già valutati nei giorni scorsi: {rapporto['gia_valutati']}. Valutati oggi: {rapporto['valutati_oggi']} "
             f"(ancora in coda: {rapporto['ancora_da_valutare']}). **Proposte: {rapporto['proposte']}.**", ""]
    if proposte:
        righe += ["| App | Stelle | Licenza | Sistemi che passano | Fonte |", "|---|---:|---|---|---|"]
        for p in proposte:
            sistemi = ", ".join(f"{s} ({v['asset']})" for s, v in p["proposta"]["sistemi"].items())
            righe.append(f"| [{p['name']}]({p['repo']}) | {p['stars']} | {p['license']} | {sistemi} | {p['fonte']} |")
        righe.append("")
    if rapporto["scartati_perche"]:
        righe += ["Scartati, per motivo:", ""] + [f"- {motivo}: {n}" for motivo, n in rapporto["scartati_perche"].items()] + [""]
    if rapporto["errori"]:
        righe += ["Pagine non lette (si ritenta domani):", ""] + [f"- {e}" for e in rapporto["errori"]] + [""]
    righe += ["Le schede proposte hanno solo i campi che le pagine danno; `da_completare` elenca il resto. Nessuna app è nel catalogo "
              "finché una persona non l'ha provata e completata."]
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


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--cache", type=Path, help="cartella che ricorda cosa è già stato valutato (e dove vanno il testo della PR e, senza --apri-pr, le proposte)")
    parser.add_argument("--max-repo", type=int, default=80, help="repository nuovi da valutare in un giro")
    parser.add_argument("--out", type=Path, help="dove scrivere le proposte (con --apri-pr: docs/proposte/app-nuove del repo; senza: CACHE/proposte, fuori dalla copia)")
    parser.add_argument("--apri-pr", action="store_true", help="ramo, commit, push e gh pr create")
    fonte = parser.add_mutually_exclusive_group()
    fonte.add_argument("--hacker-news", action="store_true", help="solo Hacker News, senza tetto di repository")
    fonte.add_argument("--riproduci-hacker-news", type=Path, metavar="RILEVAZIONI",
                       help="rigenera offline le proposte pubblicate e la mac-list dalle rilevazioni del giro")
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
    oggi = datetime.now(timezone.utc).date()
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
            file_json, file_md = uscita / f"{oggi.isoformat()}.json", uscita / f"{oggi.isoformat()}.md"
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
    sys.exit(main())
