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
    python3 tools/app_nuove_trending.py importa --cache CARTELLA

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
import sys
import time
from datetime import date, datetime, timezone
from pathlib import Path
from urllib.parse import quote, unquote
from urllib.request import Request, urlopen

sys.path.insert(0, str(Path(__file__).resolve().parent))
import pr_automatica
import standard_installabile as standard

ROOT = Path(__file__).resolve().parents[1]
CARDS = ROOT / "crates" / "core" / "curated.json"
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
    trovato = standard.GITHUB_REPO.match(url_o_repo.rstrip("/") if url_o_repo.startswith("http") else f"https://github.com/{url_o_repo}")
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
    parser.add_argument("--max-repo", type=int, default=80, help="repository nuovi da valutare in un giro")
    parser.add_argument("--out", type=Path, help="dove scrivere le proposte (con --apri-pr: docs/proposte/app-nuove del repo; senza: CACHE/proposte, fuori dalla copia)")
    parser.add_argument("--apri-pr", action="store_true", help="ramo, commit, push e gh pr create")
    argomenti = parser.parse_args(argv)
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
    sys.exit(importa(sys.argv[2:]) if sys.argv[1:2] == ["importa"] else main())
