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
    python3 tools/app_nuove_trending.py --topic-uso --cache CARTELLA [--stato-precedente FILE] [--out CARTELLA]

Il giro dei topic usa la ricerca GitHub e una richiesta per repository per la release stabile. La cache conserva
pagine ridotte, metadati delle release e riferimenti alle licenze lette. Comprende anche le proposte senza pacchetto.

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
import json
import re
import subprocess
import sys
import time
from datetime import date, datetime, timezone
from pathlib import Path
from urllib.error import HTTPError
from urllib.parse import quote, unquote, urlencode
from urllib.request import Request, urlopen

sys.path.insert(0, str(Path(__file__).resolve().parent))
import pr_automatica
import standard_installabile as standard
from aggiorna_release import github, github_api

ROOT = Path(__file__).resolve().parents[1]
CARDS = ROOT / "crates" / "core" / "curated.json"
AI_CARDS = ROOT / "crates" / "core" / "ai.json"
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
TOPIC_USO = ("productivity", "self-hosted", "note-taking", "privacy", "developer-tools", "multimedia", "education")
NOME_REPO = re.compile(r"[A-Za-z0-9][A-Za-z0-9-]*/[A-Za-z0-9_.-]+")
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
            file.write_text(json.dumps(risposta) + "\n", encoding="utf-8")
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
            file.write_text(json.dumps({spdx: url}) + "\n", encoding="utf-8")
            return url
    note[spdx] = None
    file.write_text(json.dumps(note) + "\n", encoding="utf-8")
    return None


def esegui_topic(cards, cache, oggi, esclusi=(), api=github_api, release=github, pagina=None, topics=TOPIC_USO):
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
                if NOME_REPO.fullmatch(repo) and repo.split("/")[1] not in (".", ".."):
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
    scheda["da_completare"].remove("prova su un sistema vero")
    scheda["fonte"] = dati["fonte"]
    for pacchetto in scheda["proposta"]["sistemi"].values():
        pacchetto["bytes"] = pacchetto.pop("bytes_approssimati")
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
    url = url_o_repo.rstrip("/").removesuffix("/releases").removesuffix(".git")
    trovato = standard.GITHUB_REPO.fullmatch(url if url.startswith("http") else f"https://github.com/{url}")
    return trovato.group(1).lower() if trovato else url_o_repo.lower()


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


def valuta(repo, pagina, release, oggi, usati_id, ammetti_repo=False):
    """La scheda proposta, o (None, motivo). `pagina` da pagina_repo, `release` da release_da_pagine."""
    if pagina["stars"] is None:
        return None, "stelle non lette"
    if pagina.get("archived"):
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
    if not sistemi and not ammetti_repo:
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


def testo_rapporto(proposte, rapporto, topic=False):
    righe = [f"# App nuove, giro del {rapporto['giorno']}", "",
             f"Letti dalle fonti: {rapporto['letti_dalle_fonti']} repository. Già nel catalogo: {rapporto['gia_in_catalogo']}. "
             f"Già valutati nei giorni scorsi: {rapporto['gia_valutati']}. Valutati oggi: {rapporto['valutati_oggi']} "
             f"(ancora in coda: {rapporto['ancora_da_valutare']}). **Proposte: {rapporto['proposte']}.**", ""]
    if proposte:
        righe += ["| App | Stelle | Licenza | Sistemi che passano | Fonte |", "|---|---:|---|---|---|"]
        for p in proposte:
            sistemi = ", ".join(f"{s} ({v['asset']})" for s, v in p["proposta"]["sistemi"].items())
            righe.append(f"| [{p['name']}]({p['repo']}) | {p['stars']} | {p['license']} | {sistemi or 'repo'} | {p['fonte']} |")
        righe.append("")
    if rapporto["scartati_perche"]:
        righe += ["Scartati, per motivo:", ""] + [f"- {motivo}: {n}" for motivo, n in rapporto["scartati_perche"].items()] + [""]
    if rapporto["errori"]:
        righe += ["Pagine non lette (si ritenta domani):", ""] + [f"- {e}" for e in rapporto["errori"]] + [""]
    if topic:
        righe += ["I pacchetti in tabella sono candidati. Gli esiti effettivi di «Installa» vengono dal controllo automatico."]
    else:
        righe += ["Le schede proposte hanno solo i campi che le pagine danno; `da_completare` elenca il resto. Nessuna app è nel catalogo "
                  "finché una persona non l'ha provata e completata."]
    return "\n".join(righe) + "\n"


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--cache", required=True, type=Path, help="cartella che ricorda cosa è già stato valutato (e dove vanno il testo della PR e, senza --apri-pr, le proposte)")
    parser.add_argument("--max-repo", type=int, default=80, help="repository nuovi da valutare in un giro")
    parser.add_argument("--out", type=Path, help="dove scrivere le proposte (con --apri-pr: docs/proposte/app-nuove del repo; senza: CACHE/proposte, fuori dalla copia)")
    parser.add_argument("--apri-pr", action="store_true", help="ramo, commit, push e gh pr create")
    parser.add_argument("--topic-uso", action="store_true", help="cerca solo nei topic GitHub d'uso, senza limite giornaliero")
    parser.add_argument("--stato-precedente", type=Path, help="stato.json di un giro precedente per escludere gli scarti")
    argomenti = parser.parse_args(argv)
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
