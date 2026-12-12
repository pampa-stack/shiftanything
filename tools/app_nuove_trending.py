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
    python3 tools/app_nuove_trending.py --cache CARTELLA --topic-desktop [--topic-stelle-min 1000]

Con `--topic-desktop` si cercano solo i topic desktop tramite GitHub, senza tetto giornaliero. Una scheda candidata
richiede una release stabile recente anche quando manca il pacchetto. Le descrizioni, la lettura della licenza e
la decisione finale del controllo automatico restano da completare come indicato nella scheda.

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
from concurrent.futures import ThreadPoolExecutor
from datetime import date, datetime, timezone
from pathlib import Path
from urllib.parse import unquote, urlencode, urlsplit
from urllib.request import Request, urlopen

sys.path.insert(0, str(Path(__file__).resolve().parent))
import aggiorna_release as releases
import pr_automatica
import standard_installabile as standard

ROOT = Path(__file__).resolve().parents[1]
CARDS = ROOT / "crates" / "core" / "curated.json"
AI = CARDS.with_name("ai.json")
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
TOPIC_DESKTOP = ("desktop-app", "macos", "windows", "linux", "electron", "tauri", "gtk", "qt")
REPO_INTERO = re.compile(r"[a-zA-Z0-9][a-zA-Z0-9-]*/[a-zA-Z0-9_.-]+")
LICENZE_TOPIC = frozenset({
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


def esegui_topic(cards, cache, oggi, stelle_min=standard.MIN_STARS, api=ricerca_github,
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
        if licenza not in LICENZE_TOPIC:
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
                                   release, oggi, usati, consenti_repo=True)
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


def valuta(repo, pagina, release, oggi, usati_id, *, consenti_repo=False):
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
    if not sistemi and not consenti_repo:
        return None, "; ".join(sorted(set(motivi.values())))[:160]
    return {
        **scheda, "author": repo.split("/")[0], "license": pagina["license"],
        "releases": f"https://github.com/{repo}/releases", "stars": pagina["stars"],
        "da_completare": ["description.it", "description.en", "level", "category", "alternatives", "license_url", "website",
                          "functions", "agent", "delivery",
                          "controllo automatico per sistema" if consenti_repo else "prova su un sistema vero"],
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
    if rapporto.get("topic_desktop"):
        righe.append("Le proposte richiedono revisione editoriale e lettura della licenza. Il controllo automatico decide se mostrare Installa per ogni sistema.")
    else:
        righe.append("Le schede proposte hanno solo i campi che le pagine danno; `da_completare` elenca il resto. Nessuna app è nel catalogo "
                     "finché una persona non l'ha provata e completata.")
    return "\n".join(righe) + "\n"


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--cache", required=True, type=Path, help="cartella che ricorda cosa è già stato valutato (e dove vanno il testo della PR e, senza --apri-pr, le proposte)")
    parser.add_argument("--max-repo", type=int, default=80, help="repository nuovi da valutare in un giro")
    parser.add_argument("--topic-desktop", action="store_true", help="cerca solo nei topic GitHub desktop")
    parser.add_argument("--topic-stelle-min", type=int, default=standard.MIN_STARS,
                        help="soglia esclusiva per la ricerca per topic (minimo 1000)")
    parser.add_argument("--out", type=Path, help="dove scrivere le proposte (con --apri-pr: docs/proposte/app-nuove del repo; senza: CACHE/proposte, fuori dalla copia)")
    parser.add_argument("--apri-pr", action="store_true", help="ramo, commit, push e gh pr create")
    argomenti = parser.parse_args(argv)
    if argomenti.topic_desktop and argomenti.apri_pr:
        parser.error("le proposte da topic richiedono revisione editoriale prima della PR")
    if argomenti.topic_stelle_min < standard.MIN_STARS:
        parser.error("--topic-stelle-min deve essere almeno 1000")
    oggi = datetime.now(timezone.utc).date()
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
            if argomenti.topic_desktop:
                cards.extend(json.loads(AI.read_text(encoding="utf-8"))["entries"])
                proposte, rapporto = esegui_topic(cards, argomenti.cache, oggi, argomenti.topic_stelle_min)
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
    sys.exit(main())
