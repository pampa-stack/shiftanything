#!/usr/bin/env python3
"""Ogni giorno cerca app desktop open source nuove e prepara le schede proposte (#208, decisione del 9 dic 2026).

Legge GitHub Trending (giornaliero, settimanale e mensile) e le tre liste awesome già in uso.
Le pagine pubbliche offrono i candidati e i metadati del repository. La cache delle release usa
una chiamata API per repository. Lo standard valuta il pacchetto per ogni sistema e chip.
I repository con release recente e senza pacchetti candidati sono proposti con il solo link.

    python3 tools/app_nuove_trending.py --cache CARTELLA [--out CARTELLA] [--apri-pr]
    python3 tools/app_nuove_trending.py --cache CARTELLA --topic-desktop [--topic-stelle-min 1000]
    python3 tools/app_nuove_trending.py importa --cache CARTELLA

Con `--topic-desktop` si cercano solo i topic desktop tramite GitHub, senza tetto giornaliero. Una scheda candidata
richiede una release stabile recente anche quando manca il pacchetto. Le descrizioni, la lettura della licenza e
la decisione finale del controllo automatico restano da completare come indicato nella scheda.

Scrive le proposte in JSON e il rapporto in Markdown. Con --apri-pr prepara il ramo
f/app-nuove-AAAA-MM-GG e apre la PR delle proposte. I testi delle fonti non sono copiati.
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
from urllib.parse import urlencode, urlsplit
from urllib.request import Request, urlopen

sys.path.insert(0, str(Path(__file__).resolve().parent))
from agente_schema import write_atomic
import aggiorna_release as releases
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
    """La scheda proposta, o (None, motivo). `release` proviene dalla cache dello standard."""
    if pagina["stars"] is None:
        return None, "stelle non lette"
    if pagina["archived"]:
        return None, "repository archiviato"
    if pagina["license"] not in (LICENZE_TOPIC if consenti_repo else LICENZE_APERTE):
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
    if not sistemi and not consenti_repo and not set(motivi.values()) <= SENZA_PACCHETTO:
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
            if pagina["stars"] is None or pagina["stars"] <= standard.MIN_STARS or pagina["archived"]:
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


def testo_rapporto(proposte, rapporto):
    righe = [f"# App nuove, giro del {rapporto['giorno']}", "",
             f"Letti dalle fonti: {rapporto['letti_dalle_fonti']} repository. Già nel catalogo: {rapporto['gia_in_catalogo']}. "
             f"Già valutati nei giorni scorsi: {rapporto['gia_valutati']}. Valutati oggi: {rapporto['valutati_oggi']} "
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
    if rapporto.get("topic_desktop"):
        righe.append("Le proposte richiedono revisione editoriale e lettura della licenza. Il controllo automatico decide se mostrare Installa per ogni sistema.")
    else:
        righe += ["Le schede proposte hanno solo i campi che le pagine danno; `da_completare` elenca il resto. Nessuna app è nel catalogo "
                  "finché le schede non sono state completate e integrate."]
    return "\n".join(righe) + "\n"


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
        "ecosyste-awesome": fonti.ecos_repos,
        "homebrew": fonti.homebrew,
        "winget": fonti.winget,
        "flathub": fonti.flathub,
        "snap": fonti.snap,
        **{"ecosyste-" + nome: fonti.ecos_packages for nome in fonti.REGISTRI},
        "github-search": fonti.github_search,
        "github-trending": lambda *a: fonti.github_trending(*a, interpreta=da_trending),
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
    parser.add_argument("--cache", required=True, type=Path, help="cartella che ricorda cosa è già stato valutato (e dove vanno il testo della PR e, senza --apri-pr, le proposte)")
    parser.add_argument("--max-repo", type=int, help="limite facoltativo di repository per una prova")
    parser.add_argument("--topic-desktop", action="store_true", help="cerca solo nei topic GitHub desktop")
    parser.add_argument("--topic-stelle-min", type=int, default=standard.MIN_STARS,
                        help="soglia esclusiva per la ricerca per topic (minimo 1000)")
    parser.add_argument("--out", type=Path, help="dove scrivere le proposte (con --apri-pr: docs/proposte/app-nuove del repo; senza: CACHE/proposte, fuori dalla copia)")
    parser.add_argument("--apri-pr", action="store_true", help="ramo, commit, push e gh pr create")
    argomenti = parser.parse_args(argv)
    if argomenti.max_repo is not None and argomenti.max_repo < 1:
        parser.error("--max-repo deve essere positivo")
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
            cards.extend(json.loads(AI_CARDS.read_text(encoding="utf-8"))["entries"])
            if argomenti.topic_desktop:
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
    sys.exit(importa(sys.argv[2:]) if sys.argv[1:2] == ["importa"] else main())
