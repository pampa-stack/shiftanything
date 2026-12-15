"""Le sezioni App · AI · Explain · Creator | Prompticraft nelle pagine Tauri (#115), con i componenti che ci sono (`specs/sezioni-nuove/DESIGN.md`).

Doop disegna le schede (anche quelle AI: `ai_scheda.py` e `ai_pagine.py`); qui si aggiunge solo ciò che serve a separare le sezioni:
- la barra delle sezioni (`nav`), con App, AI ed Explain accese, Prompticraft che si apre e tiene «In arrivo» (#214: la scheda c'è, l'installazione no, #215) e Creator spenta (0.24: la sezione AI si accende con l'installazione a un clic delle voci verificate, #229 #230 #237; Explain apre il pannello e `aria-current` la segue, #226);
- `data-sections` su ogni opzione dei filtri e su ogni voce della barra laterale, `data-only-section` sugli elementi che esistono in una
  sezione sola (schede Le mie app, SH*FTER, Trova app e Kit nella sezione App; Installati, Starter kit e Classifica spente, il selettore
  delle spiegazioni, il segmento per tipo e i filtri per stelle, livello e programma nella sezione AI);
- la logica di sezione dentro `catalog.js` (come `native_catalog_script`: asserita, si ferma se Doop cambia le righe da toccare).

Ogni pezzo inserito sta fra `<!--s:nome-->` e `<!--/s:nome-->`, così una seconda passata riparte da zero e il risultato è lo stesso.
Le schede della sezione App e il loro ordine restano quelli di Doop e di `curated.json`.

    python3 tools/sezioni_tauri.py            # riscrive it.html, en.html, index.html e catalog.js
    python3 tools/sezioni_tauri.py --check    # fallisce se una pagina non è aggiornata
"""

import hashlib
import json
import re
import sys
from html import escape
from pathlib import Path

import dettagli_a_parte
from catalogo_vista import stable_provider_options
from repo_panel import CATEGORIE_RISERVA, TEXT as TESTI_REPO, repo_public_key

ROOT = Path(__file__).resolve().parents[1]
FRONTEND = ROOT / "apps" / "shiftanything-tauri-proof" / "frontend"
CURATED = ROOT / "crates" / "core" / "curated.json"
AI = ROOT / "crates" / "core" / "ai.json"
PROGRAMMI = ROOT / "crates" / "core" / "ai-programmi.json"
CREATOR = ROOT / "crates" / "core" / "creator.json"

# (id, nome per lingua, attiva): l'ordine è quello di DESIGN. Le sezioni non attive hanno la voce spenta e «In arrivo».
# AI è accesa (0.24): l'installazione a un clic delle voci verificate ha le 5 prove (#229, #230, #237).
# Installati, Starter kit e Classifica restano spente. Explain è accesa: il pannello della #213 è pronto e la
# voce apre la sezione, così `aria-current` segue la sezione aperta (#226).
# Creator è accesa (#212): dati pubblici verificati in crates/core/creator.json (inclusi gli 11 italiani AI),
# filtri, ricerca, Preferiti e link solo ai canali ufficiali e alle loro fonti.
# Prompticraft è accesa per aprirsi (#214) ma resta in ANTEPRIMA: l'etichetta «In arrivo» non si toglie
# finché l'installazione non è vera (#215). Lo decide il MAIN.
SEZIONI = (
    ("app", {"it": "App", "en": "App"}, True),
    ("ai", {"it": "AI", "en": "AI"}, True),
    ("explain", {"it": "Explain", "en": "Explain"}, True),
    ("creator", {"it": "Creator", "en": "Creator"}, True),
)
SEPARATORE_PRIMA_DI = None  # nessun separatore: le sezioni che non funzionano non si mostrano (0.30)
# Schede della sezione AI che non funzionano ancora (passi 3 e 4 della #114; la Classifica aspetta la misura di Pampa).
SCHEDE_IN_ARRIVO = ()  # Installati, Starter kit e Classifica non si mostrano finché non funzionano
TESTI = {
    "sezioni": {"it": "Sezioni", "en": "Sections"},
    "in_arrivo": {"it": "In arrivo", "en": "Coming soon"},
    "in_arrivo_nota_sezione": {"it": "Questa sezione non è ancora disponibile.", "en": "This section is not available yet."},
    "in_arrivo_nota_scheda": {"it": "Arriva in una prossima versione.", "en": "Arrives in a later version."},
    "stelle": {"it": "Stelle", "en": "Stars"},
    "stelle_qualsiasi": {"it": "Qualsiasi", "en": "Any"},
    "stelle_oltre": {"it": "Oltre {n} stelle", "en": "Over {n} stars"},
    "livello": {"it": "Livello", "en": "Level"},
    "livello_tutti": {"it": "Tutti", "en": "All"},
    "livello_base": {"it": "Principiante", "en": "Beginner"},
    "livello_intermedio": {"it": "Intermedio", "en": "Intermediate"},
    "livello_avanz": {"it": "Esperto", "en": "Expert"},
    "programma": {"it": "Programma supportato", "en": "Supported app"},
    "programma_tutti": {"it": "Tutti i programmi", "en": "All programs"},
    "tipo": {"it": "Tipo", "en": "Type"},
    "tipo_tutto": {"it": "Tutto", "en": "All"},
    "tipo_repo": {"it": "Repo", "en": "Repos"},
    "tipo_mcp": {"it": "MCP", "en": "MCP"},
    "tipo_skill": {"it": "Skill", "en": "Skills"},
    "spiegazioni": {"it": "Spiegazioni", "en": "Explanations"},
    "spiegazioni_principiante": {"it": "Principiante", "en": "Beginner"},
    "spiegazioni_intermedio": {"it": "Intermedio", "en": "Intermediate"},
    "spiegazioni_esperto": {"it": "Esperto", "en": "Expert"},
    "cerca_ai": {"it": "Cerca repo, MCP o skill…", "en": "Search repos, MCP servers or skills…"},
    "lingua": {"it": "Linguaggio", "en": "Language"},
    "licenza": {"it": "Licenza", "en": "License"},
    "filtro_tutte": {"it": "Tutte", "en": "All"},
    "stelle_github": {"it": "Stelle GitHub", "en": "GitHub stars"},
    "tipo_progetto": {"it": "Progetto", "en": "Project"},
    "vedi_scheda": {"it": "Vedi scheda", "en": "View details"},
    "titolo_ai": {"it": "Tutte le voci", "en": "All entries"},
    "preferiti_ai": {"it": "Salva una voce con il cuore per ritrovarla qui.", "en": "Save an entry with the heart to find it here."},
    "nessuna_ai": {"it": "Nessuna voce corrisponde ai filtri.", "en": "No entries match your filters."},
    "unita_ai": {"it": "voci", "en": "entries"},
    "voce": {"it": "Voce", "en": "Entry"},
    "ordina_stelle": {"it": "Più stelle", "en": "Most stars"},
    "ordina_recenti": {"it": "Più recenti", "en": "Most recent"},
    "ordina_nome": {"it": "Nome", "en": "Name"},
    "annuncio_app": {"it": "Sezione App", "en": "Apps section"},
    "annuncio_ai": {"it": "Sezione AI", "en": "AI section"},
    "annuncio_explain": {"it": "Sezione Explain", "en": "Explain section"},
    "annuncio_creator": {"it": "Sezione Creator", "en": "Creator section"},
    "annuncio_prompticraft": {"it": "Sezione Prompticraft", "en": "Prompticraft section"},
    "prompticraft_barra": {
        "it": "La sezione si apre. L'installazione resta spenta finché non c'è una release firmata.",
        "en": "The section opens. Install stays off until there is a signed release.",
    },
    "annuncio_principiante": {"it": "Spiegazioni per principianti", "en": "Beginner explanations"},
    "annuncio_intermedio": {"it": "Spiegazioni intermedie", "en": "Intermediate explanations"},
    "annuncio_esperto": {"it": "Spiegazioni da esperti", "en": "Expert explanations"},
}
SOGLIE = (1000, 5000, 10000, 50000)
TIPI = ("repo", "mcp", "skill")
MARCA = "data-section-nav"


def t(chiave, lingua):
    return TESTI[chiave][lingua]


def numero(valore, lingua):
    return f"{valore:,}".replace(",", "." if lingua == "it" else ",")


def carica():
    app = json.loads(CURATED.read_text(encoding="utf-8"))
    ai = json.loads(AI.read_text(encoding="utf-8"))
    programmi = json.loads(PROGRAMMI.read_text(encoding="utf-8"))
    return app, ai, programmi


EE_SPIEGAZIONI = ROOT / "ee" / "spiegazioni"
EXPLAIN_TESTI = {
    "schede": {"it": "Schede di Explain", "en": "Explain tabs"},
    "spiega": {"it": "Spiega", "en": "Explain"},
    "preferiti": {"it": "Preferiti", "en": "Favorites"},
    "cronologia": {"it": "Cronologia", "en": "History"},
    "tutte_spiegazioni": {"it": "Tutte le spiegazioni", "en": "All explanations"},
    "categorie": {"it": "Categorie", "en": "Categories"},
    "tutte_categorie": {"it": "Tutte le categorie", "en": "All categories"},
    "ambito": {"it": "Contenuto", "en": "Content"},
    "ambito_tutte": {"it": "Tutte", "en": "All"},
    "ambito_faq": {"it": "Con FAQ", "en": "With FAQ"},
    "ordina": {"it": "Ordina per", "en": "Sort by"},
    "ordina_nome": {"it": "Nome", "en": "Name"},
    "ordina_stelle": {"it": "Più stelle", "en": "Most stars"},
    "ordina_recenti": {"it": "Più recenti", "en": "Most recent"},
    "azzera": {"it": "Azzera filtri", "en": "Reset filters"},
    "cerca": {"it": "Cerca un'app da spiegare…", "en": "Search an app to explain…"},
    "livello": {"it": "Livello", "en": "Level"},
    "base": {"it": "Base · non tecnico", "en": "Basic · non-technical"},
    "avanzato": {"it": "Avanzato · tecnico", "en": "Advanced · technical"},
    "pronte": {"it": "Dal catalogo · spiegazione pronta", "en": "From the catalog · ready"},
    "non_spiegate": {"it": "Non ancora spiegate · le prepariamo noi", "en": "Not yet explained · we prepare them for you"},
    "quando": {
        "it": "La spiegazione arriva con la prossima edizione del catalogo: la prepariamo noi dal codice della release, controlliamo ogni frase sulle righe citate e la firmiamo prima di mostrarla.",
        "en": "The explanation arrives with the next catalog edition: we prepare it from the release code, check every sentence against the cited lines and sign it before showing it.",
    },
    "nessuna": {"it": "Nessuna voce corrisponde ai filtri.", "en": "No entries match your filters."},
    "torna": {"it": "Torna all'elenco", "en": "Back to the list"},
    "fonte": {"it": "Fonte", "en": "Source"},
    "licenza": {"it": "Licenza", "en": "License"},
    "domande": {"it": "Domande frequenti", "en": "Frequently asked questions"},
    "logica": {"it": "Logica", "en": "Logic"},
    "codice": {"it": "Codice", "en": "Code"},
    "design": {"it": "Design system", "en": "Design system"},
    "craft_titolo": {"it": "Vuoi spiegare un repo qualsiasi? Installa ExplainCraft", "en": "Want to explain any repo? Install ExplainCraft"},
    "craft_testo": {
        "it": "ExplainCraft spiega un repo qualsiasi sul tuo computer. Non è un prodotto ArtCraft.",
        "en": "ExplainCraft explains any repo on your computer. It is not an ArtCraft product.",
    },
    "vai": {"it": "Vai a ExplainCraft", "en": "Go to ExplainCraft"},
}


def et(chiave, lingua):
    return EXPLAIN_TESTI[chiave][lingua]


def estrai_categorie_app(pagina, app):
    """Legge da Doop (la pagina già generata) gruppi e nomi localizzati delle categorie App, senza duplicarli."""
    categorie_app = {voce["category"] for voce in app}
    nomi = {}
    blocco = re.search(r'<select data-filter="category">(.*?)</select>', pagina, flags=re.S)
    if blocco:
        for chiave, nome in re.findall(r'<option value="([^"]+)"[^>]*>([^<]+)</option>', blocco[1]):
            if chiave in categorie_app:
                nomi[chiave] = escape_inverso(nome)
    gruppi = []
    rail = re.search(r'<nav class="rail"[^>]*>(.*?)</nav>', pagina, flags=re.S)
    if rail:
        for titolo, corpo in re.findall(r'<details class="category-group"[^>]*><summary>([^<]+)</summary>(.*?)</details>', rail[1], flags=re.S):
            voci = []
            for chiave, nome in re.findall(r'data-catalog-category="([^"]+)"[^>]*>([^<]+)', corpo):
                if chiave in categorie_app:
                    etichetta = escape_inverso(nome)
                    nomi.setdefault(chiave, etichetta)
                    voci.append((chiave, etichetta))
            if voci:
                gruppi.append((escape_inverso(titolo), voci))
    return gruppi, nomi


def loghi_locali():
    """Solo file locali già presenti in frontend/media/: mai URL remoti nel webview."""
    cartella = FRONTEND / "media"
    trovati = {}
    if not cartella.is_dir():
        return trovati
    for est in ("png", "webp", "jpg", "svg"):
        for percorso in sorted(cartella.glob(f"*-logo.{est}")):
            chiave = percorso.name[: -len(f"-logo.{est}")]
            trovati.setdefault(chiave, f"media/{percorso.name}")
    return trovati


def carica_spiegazioni(app):
    per_id = {voce["id"]: voce for voce in app}
    spiegate = []
    for percorso in sorted(EE_SPIEGAZIONI.glob("*.json")):
        voce = json.loads(percorso.read_text(encoding="utf-8"))
        assert voce["id"] in per_id, f"spiegazione senza scheda nel catalogo: {voce['id']}"
        spiegate.append(voce)
    spiegate.sort(key=lambda v: per_id[v["id"]]["name"].lower())
    non_spiegate = sorted(
        (voce for voce in app if voce["id"] not in {v["id"] for v in spiegate}),
        key=lambda v: v["name"].lower(),
    )
    return spiegate, non_spiegate


def payload_explain(lingua, app, nomi_categorie=None):
    per_id = {voce["id"]: voce for voce in app}
    nomi_categorie = nomi_categorie or {}
    loghi = loghi_locali()
    spiegate, non_spiegate = carica_spiegazioni(app)
    dati = []
    for voce in spiegate:
        assert set(voce.get("sections", {})) == {"logic", "code", "design"}, f"spiegazione {voce['id']}: sezioni diverse da logic, code, design"
        for nome, sezione in voce["sections"].items():
            assert set(sezione) == {"base", "advanced"}, f"spiegazione {voce['id']}: livelli di {nome} diversi da base, advanced"
        scheda = per_id[voce["id"]]
        sezioni = {}
        for nome in ("logic", "code", "design"):
            sezioni[nome] = {
                livello: [
                    {"t": a["text"][lingua], "c": [f"{c['path']}:{c['lines']}" if "path" in c else c.get("url", "") for c in a["cites"]]}
                    for a in voce["sections"][nome][livello]
                ]
                for livello in ("base", "advanced")
            }
        stelle = scheda.get("stars") or {}
        categoria = scheda.get("category") or ""
        dati.append(
            {
                "id": voce["id"],
                "name": scheda["name"],
                "author": scheda.get("author") or "",
                "category": categoria,
                "category_label": nomi_categorie.get(categoria, categoria),
                "description": (scheda.get("description") or {}).get(lingua) or "",
                "logo": loghi.get(voce["id"]),
                "stars": stelle.get("count") if isinstance(stelle, dict) else None,
                "stars_url": stelle.get("source") if isinstance(stelle, dict) else None,
                "stars_date": stelle.get("date") if isinstance(stelle, dict) else None,
                "license": scheda.get("license") or "",
                "repo": voce["repo"],
                "release": voce["release"],
                "generated_at": voce["generated_at"],
                "design_none": (voce.get("design_none") or {}).get(lingua),
                "sections": sezioni,
                "faq": [
                    {"q": f["question"][lingua], "a": f["answer"][lingua]} for f in voce.get("faq", [])
                ],
            }
        )
    return {
        "explained": dati,
        "pending": [
            {
                "id": v["id"],
                "name": v["name"],
                "category": v.get("category") or "",
                "category_label": nomi_categorie.get(v.get("category") or "", v.get("category") or ""),
            }
            for v in non_spiegate
        ],
    }


def pannello_explain(lingua, app, gruppi_cat=None, nomi_categorie=None):
    """Pannello Explain (#213, #271, DESIGN 07): stessa barra, colonna categorie, filtri, griglia a schede e dettaglio di App e AI."""
    gruppi_cat = gruppi_cat or []
    nomi_categorie = nomi_categorie or {}
    dati_explain = payload_explain(lingua, app, nomi_categorie)
    payload = json.dumps(dati_explain, ensure_ascii=False).replace("</", "<\\/")
    conteggi_cat = {}
    for voce in dati_explain["explained"]:
        conteggi_cat[voce["category"]] = conteggi_cat.get(voce["category"], 0) + 1
    totale_pronte = len(dati_explain["explained"])
    totale_attesa = len(dati_explain["pending"])

    gruppi_html = []
    opzioni_cat = []
    viste = set()
    for titolo, voci in gruppi_cat:
        bottoni = []
        for chiave, etichetta in voci:
            if chiave not in conteggi_cat:
                continue
            viste.add(chiave)
            bottoni.append(
                f'<button class="cat" type="button" data-explain-category="{escape(chiave)}" aria-pressed="false">'
                f'{escape(etichetta)}<span class="n" data-explain-cat-count="{escape(chiave)}">{conteggi_cat[chiave]}</span></button>'
            )
            opzioni_cat.append(f'<option value="{escape(chiave)}">{escape(etichetta)}</option>')
        if bottoni:
            gruppi_html.append(f'<details class="explain-group"><summary>{escape(titolo)}</summary>{"".join(bottoni)}</details>')
    for chiave in sorted(conteggi_cat):
        if chiave in viste:
            continue
        etichetta = nomi_categorie.get(chiave, chiave)
        gruppi_html.append(
            f'<button class="cat" type="button" data-explain-category="{escape(chiave)}" aria-pressed="false">'
            f'{escape(etichetta)}<span class="n" data-explain-cat-count="{escape(chiave)}">{conteggi_cat[chiave]}</span></button>'
        )
        opzioni_cat.append(f'<option value="{escape(chiave)}">{escape(etichetta)}</option>')

    html = (
        '<section class="explain-panel" data-explain-panel hidden aria-labelledby="explain-panel-title">'
        '<div class="explain-bar">'
        f'<div class="explain-tabs" role="group" aria-label="{escape(et("schede", lingua))}">'
        f'<button type="button" class="on" data-explain-tab="explain" aria-pressed="true">{escape(et("spiega", lingua))}</button>'
        "</div>"
        '<div class="spacer"></div>'
        f'<input class="inp" type="search" data-explain-search placeholder="{escape(et("cerca", lingua))}" aria-label="{escape(et("cerca", lingua))}">'
        "</div>"
        '<div class="explain-body">'
        f'<nav class="rail" aria-label="{escape(et("categorie", lingua))}">'
        f'<button class="cat on" type="button" data-explain-category="" aria-pressed="true">'
        f'{escape(et("tutte_spiegazioni", lingua))}<span class="n" data-explain-cat-count="">{totale_pronte}</span></button>'
        f'{"".join(gruppi_html)}</nav>'
        '<div class="main explain-main" data-explain-main>'
        '<div class="mhead">'
        f'<h1 id="explain-panel-title"><span data-explain-title>Explain</span>'
        '<span class="cnt" data-explain-count aria-live="polite"></span></h1>'
        f'<div class="explain"><span id="explain-level-label" class="explain-label">{escape(et("livello", lingua))}</span>'
        '<div class="seg" role="group" aria-labelledby="explain-level-label">'
        f'<button type="button" class="on" data-explain-level="base" aria-pressed="true">{escape(et("base", lingua))}</button>'
        f'<button type="button" data-explain-level="advanced" aria-pressed="false">{escape(et("avanzato", lingua))}</button>'
        "</div></div></div>"
        '<div class="explain-filters" data-explain-filters>'
        f'<div class="seg" role="group" aria-label="{escape(et("ambito", lingua))}">'
        f'<button type="button" class="on" data-explain-scope="all" aria-pressed="true">{escape(et("ambito_tutte", lingua))}</button>'
        f'<button type="button" data-explain-scope="faq" aria-pressed="false">{escape(et("ambito_faq", lingua))}</button>'
        "</div>"
        f'<label>{escape(et("categorie", lingua))}<select data-explain-filter="category">'
        f'<option value="">{escape(et("tutte_categorie", lingua))}</option>{"".join(opzioni_cat)}</select></label>'
        f'<label>{escape(et("ordina", lingua))}<select data-explain-filter="sort">'
        f'<option value="name">{escape(et("ordina_nome", lingua))}</option>'
        f'<option value="stars">{escape(et("ordina_stelle", lingua))}</option>'
        f'<option value="recent">{escape(et("ordina_recenti", lingua))}</option></select></label>'
        f'<button type="button" class="btn" data-explain-reset>{escape(et("azzera", lingua))}</button>'
        "</div>"
        '<div data-explain-list-wrap>'
        f'<div class="explain-section-bar"><h2>{escape(et("pronte", lingua))}</h2>'
        f'<span class="bdg ok" data-explain-ready-badge>{totale_pronte}</span></div>'
        '<div class="grid explain-grid" data-explain-grid></div>'
        f'<p class="catalog-empty" data-explain-empty hidden>{escape(et("nessuna", lingua))}</p></div>'
        '<article class="explain-detail" data-explain-detail hidden></article>'
        '<div class="explain-pending" data-explain-pending-wrap>'
        f'<div class="explain-section-bar"><h2>{escape(et("non_spiegate", lingua))}</h2>'
        f'<span class="bdg" data-explain-pending-badge>{totale_attesa}</span></div>'
        f'<p class="explain-when">{escape(et("quando", lingua))}</p>'
        '<ul class="explain-pending-list" data-explain-pending></ul>'
        f'<p class="catalog-empty" data-explain-pending-empty hidden>{escape(et("nessuna", lingua))}</p></div>'
        "</div></div>"
        f'<script type="application/json" data-explain-data>{payload}</script></section>'
    )
    return pezzo("explainpanel", html)


# Prompticraft (#214, tavola 08). Il link è solo il repo originale. Niente logo Promptica, niente
# riquadri di design («Nome da scegliere», «Nome provvisorio», WikiCraft) e niente download:
# ExplainCraft non ha una release firmata con SHA256SUMS.txt (#215).
UPSTREAM = "https://github.com/AsyncFuncAI/deepwiki-open"
UPSTREAM_LICENSE = "https://github.com/AsyncFuncAI/deepwiki-open/blob/main/LICENSE"
PC_TESTI = {
    "lede": {
        "it": "Le app open source fatte da noi di Promptica: prendiamo i progetti migliori, li prepariamo per installarli con un clic e li teniamo aggiornati. Il codice resta aperto e l'autore originale resta scritto.",
        "en": "Promptica's own open-source apps: we take the strongest projects, prepare them for one-click install and keep them updated. The code stays open and the original author stays named.",
    },
    "schede": {"it": "Schede di Prompticraft", "en": "Prompticraft tabs"},
    "apps": {"it": "App di Promptica · 1", "en": "Promptica apps · 1"},
    "mie": {"it": "Le mie app", "en": "My apps"},
    "community": {"it": "Community", "en": "Community"},
    "aggiornamenti": {"it": "Aggiornamenti", "en": "Updates"},
    "aggiornamenti_nota": {
        "it": "Non c'è ancora una release firmata da aggiornare.",
        "en": "There is no signed release to update yet.",
    },
    "sottotitolo": {
        "it": "Spiega qualsiasi repo: logica, codice e design system",
        "en": "Explains any repo: logic, code and design system",
    },
    "cosa": {"it": "Cosa fa", "en": "What it does"},
    "cosa_testo": {
        "it": "Scrivi l'indirizzo di un repo GitHub e ottieni una guida a capitoli con schemi, a due livelli. Gira sul tuo computer con Ollama, oppure con la tua chiave di un modello.",
        "en": "Paste a GitHub repo address and you get a guide in chapters, with diagrams, at two levels. It runs on your computer with Ollama, or with your own model key.",
    },
    "desktop": {"it": "App desktop", "en": "Desktop app"},
    "mit": {"it": "Open source · MIT", "en": "Open source · MIT"},
    "basata": {"it": "Basata su", "en": "Based on"},
    "basata_repo": {"it": "deepwiki-open di AsyncFuncAI", "en": "deepwiki-open by AsyncFuncAI"},
    "non_artcraft": {
        "it": "ExplainCraft non è un prodotto ArtCraft.",
        "en": "ExplainCraft is not an ArtCraft product.",
    },
    "stato": {"it": "Stato", "en": "Status"},
    "stato_valore": {"it": "Prima versione in preparazione", "en": "First version in preparation"},
    "motore": {"it": "Motore di", "en": "Engine of"},
    "installa": {"it": "Installa con un clic", "en": "Install in one click"},
    "installa_nota": {
        "it": "ExplainCraft non ha ancora una release firmata con SHA256SUMS.txt: il download non parte.",
        "en": "ExplainCraft does not have a signed release with SHA256SUMS.txt yet: the download does not start.",
    },
    "scheda": {"it": "Vedi scheda", "en": "View card"},
    "prossima": {"it": "Prossima app di Promptica", "en": "Next Promptica app"},
    "prossima_testo": {
        "it": "Il posto resta vuoto finché non c'è un'app vera da mettere qui.",
        "en": "The place stays empty until there is a real app to put here.",
    },
    "scheda_di": {"it": "Scheda di ExplainCraft", "en": "ExplainCraft card"},
    "attribuzione": {"it": "Attribuzione, sempre visibile.", "en": "Attribution, always visible."},
    "attribuzione_prima": {
        "it": "ExplainCraft è deepwiki-open (",
        "en": "ExplainCraft is deepwiki-open (",
    },
    "attribuzione_dopo": {
        "it": "), ",
        "en": "), ",
    },
    "attribuzione_fine": {
        "it": ", preparato da Promptica. Licenza e autori originali stanno nella scheda e nella finestra «Informazioni».",
        "en": ", prepared by Promptica. The license and original authors stay on the card and in the About window.",
    },
    "aggiungiamo": {"it": "Cosa aggiungiamo noi:", "en": "What we add:"},
    "aggiungiamo_testo": {
        "it": "installazione con un clic, collegamento diretto alla sezione Explain, aggiornamenti firmati come le altre app del catalogo. Oggi non partono: manca la release firmata.",
        "en": "one-click install, a direct link to the Explain section, signed updates like the other catalog apps. They do not run today: the signed release is missing.",
    },
    "community_testo": {
        "it": "Gli spazi della community non sono ancora aperti: il tasto resta spento finché l'account non esiste.",
        "en": "The community spaces are not open yet: the button stays off until the account exists.",
    },
    "passi": {"it": "Cosa fa «Installa con un clic»", "en": "What “Install in one click” does"},
    "passi_nota": {
        "it": "Non parte ancora. Quando esisterà la release firmata, farà queste tre cose.",
        "en": "It does not run yet. When the signed release exists, it will do these three things.",
    },
    "passo1": {"it": "Scarica l'app firmata", "en": "Downloads the signed app"},
    "passo1_testo": {
        "it": "Stesso controllo SHA256 delle altre app del catalogo.",
        "en": "The same SHA256 check as the other catalog apps.",
    },
    "passo2": {"it": "Prepara il motore", "en": "Prepares the engine"},
    "passo2_testo": {
        "it": "Usa Ollama se c'è già; altrimenti chiede la tua chiave di un modello.",
        "en": "Uses Ollama if it is already there; otherwise it asks for your model key.",
    },
    "passo3": {"it": "Si collega a Explain", "en": "Connects to Explain"},
    "passo3_testo": {
        "it": "Da quel momento in Explain puoi spiegare anche i repo fuori dal catalogo.",
        "en": "From then on, Explain can explain repos that are outside the catalog.",
    },
    "vuote": {
        "it": "Non hai ancora un'app di Promptica. ExplainCraft non ha una release firmata, quindi non si può installare.",
        "en": "You do not have a Promptica app yet. ExplainCraft has no signed release, so it cannot be installed.",
    },
    "info": {"it": "Informazioni · ExplainCraft", "en": "About · ExplainCraft"},
    "chiudi": {"it": "Chiudi", "en": "Close"},
    "stato_barra": {"it": "Prompticraft · 1 app", "en": "Prompticraft · 1 app"},
    "github": {"it": "GitHub", "en": "GitHub"},
    "github_url": {"it": "github.com/AsyncFuncAI/deepwiki-open", "en": "github.com/AsyncFuncAI/deepwiki-open"},
    "licenza": {"it": "licenza MIT", "en": "MIT license"},
}


def pt(chiave, lingua):
    return PC_TESTI[chiave][lingua]


def link_upstream(lingua, href, testo, titolo=None):
    etichetta = pt(testo, lingua) if testo in PC_TESTI else testo
    attr_titolo = f' title="{escape(titolo)}"' if titolo else ""
    return (
        f'<a href="{escape(href)}" target="_blank" rel="noopener noreferrer"{attr_titolo}>{escape(etichetta)}</a>'
    )


def pannello_prompticraft(lingua):
    """La sezione della tavola 08. Il tasto Discord non ha un indirizzo."""
    def bottone_spento(nome, nota_id):
        return (
            f'<button type="button" class="pc-off" aria-disabled="true" aria-describedby="{nota_id}">{escape(nome)}'
            f'<em class="soon-tag">{escape(t("in_arrivo", lingua))}</em></button>'
        )

    def blocco_community(nota_id):
        return (
            f'<div class="pc-community-wrap">'
            f'<h2 class="pc-kicker">{escape(pt("community", lingua))}</h2>'
            f'<section class="pc-community" aria-label="{escape(pt("community", lingua))}">'
            f'<p id="{nota_id}">{escape(pt("community_testo", lingua))}</p>'
            f'<div class="pc-off-row">{bottone_spento("Discord", nota_id)}</div>'
            f'</section></div>'
        )

    attribuzione_html = (
        f'{escape(pt("attribuzione_prima", lingua))}'
        f'{link_upstream(lingua, UPSTREAM, "github_url")}'
        f'{escape(pt("attribuzione_dopo", lingua))}'
        f'{link_upstream(lingua, UPSTREAM_LICENSE, "licenza")}'
        f'{escape(pt("attribuzione_fine", lingua))}'
    )
    basata_html = (
        f'{escape(pt("basata", lingua))} · '
        f'{link_upstream(lingua, UPSTREAM, "basata_repo")} '
        f'({link_upstream(lingua, UPSTREAM_LICENSE, "MIT")})'
    )
    passi = "".join(
        f'<li><span class="pc-step-num" aria-hidden="true">{indice}</span>'
        f'<h3>{escape(pt(titolo, lingua))}</h3><p>{escape(pt(testo, lingua))}</p></li>'
        for indice, (titolo, testo) in enumerate(
            (("passo1", "passo1_testo"), ("passo2", "passo2_testo"), ("passo3", "passo3_testo")),
            start=1,
        )
    )
    html = (
        f'<section class="pc-panel" data-prompticraft-panel hidden aria-labelledby="pc-title" data-status="{escape(pt("stato_barra", lingua))}">'
        f'<div class="pc-tools"><div class="pc-tabs" role="tablist" aria-label="{escape(pt("schede", lingua))}">'
        f'<button type="button" role="tab" id="pc-tab-apps" class="on" data-pc-tab="apps" aria-selected="true" aria-controls="pc-apps" tabindex="0">{escape(pt("apps", lingua))}</button>'
        f'<button type="button" role="tab" id="pc-tab-mine" data-pc-tab="mine" aria-selected="false" aria-controls="pc-mine" tabindex="-1">{escape(pt("mie", lingua))}</button>'
        f'<button type="button" role="tab" id="pc-tab-community" data-pc-tab="community" aria-selected="false" aria-controls="pc-community" tabindex="-1">{escape(pt("community", lingua))}</button>'
        f'</div><button type="button" class="btn" aria-disabled="true" aria-describedby="pc-updates-note">{escape(pt("aggiornamenti", lingua))}'
        f'<em class="soon-tag">{escape(t("in_arrivo", lingua))}</em></button>'
        f'<span id="pc-updates-note" class="sr-only">{escape(pt("aggiornamenti_nota", lingua))}</span>'
        f'<span class="sr-only" role="status" aria-live="polite" data-pc-live></span></div>'
        f'<div class="pc-body">'
        f'<div class="pc-view" id="pc-apps" role="tabpanel" aria-labelledby="pc-tab-apps" data-pc-view="apps">'
        f'<div class="pc-stage">'
        f'<div class="pc-head"><h1 id="pc-title">Prompticraft</h1><p>{escape(pt("lede", lingua))}</p></div>'
        f'<article class="pc-card" aria-labelledby="pc-explaincraft"><header class="pc-card-head"><img src="brand/explain-e.svg" alt="" width="44" height="44">'
        f'<div><h2 id="pc-explaincraft">ExplainCraft</h2>'
        f'<p class="pc-by">Promptica · {link_upstream(lingua, UPSTREAM, "github", "AsyncFuncAI/deepwiki-open")}</p>'
        f'<p class="pc-sub">{escape(pt("sottotitolo", lingua))}</p></div></header>'
        f'<div class="pc-does"><p class="pc-kicker pc-kicker-acc">{escape(pt("cosa", lingua))}</p><p>{escape(pt("cosa_testo", lingua))}</p></div>'
        f'<p class="pc-badges"><span class="bdg">{escape(pt("desktop", lingua))}</span>'
        f'<span class="bdg acc">{escape(pt("mit", lingua))}</span></p>'
        f'<p class="pc-based">{basata_html}</p>'
        f'<p class="pc-note">{escape(pt("non_artcraft", lingua))}</p>'
        f'<dl class="pc-meta"><div><dt>{escape(pt("stato", lingua))}</dt><dd>{escape(pt("stato_valore", lingua))}</dd></div>'
        f'<div><dt>{escape(pt("motore", lingua))}</dt><dd>Explain</dd></div></dl>'
        f'<div class="pc-actions"><button type="button" class="btn solid" aria-disabled="true" aria-describedby="pc-install-note">{escape(pt("installa", lingua))}'
        f'<em class="soon-tag">{escape(t("in_arrivo", lingua))}</em></button>'
        f'<button type="button" class="btn" data-pc-sheet>{escape(pt("scheda", lingua))}</button></div>'
        f'<p id="pc-install-note" class="pc-install-note">{escape(pt("installa_nota", lingua))}</p></article>'
        f'<div class="pc-next"><span class="pc-next-mark" aria-hidden="true"></span>'
        f'<p class="pc-next-title">{escape(pt("prossima", lingua))}</p><p>{escape(pt("prossima_testo", lingua))}</p></div>'
        f'<aside class="pc-side" aria-label="{escape(pt("scheda_di", lingua))}">'
        f'<div class="pc-side-main"><h2 class="pc-kicker">{escape(pt("scheda_di", lingua))}</h2>'
        f'<div class="pc-box pc-attr"><p><strong>{escape(pt("attribuzione", lingua))}</strong> {attribuzione_html}</p></div>'
        f'<div class="pc-box"><p><strong>{escape(pt("aggiungiamo", lingua))}</strong> {escape(pt("aggiungiamo_testo", lingua))}</p></div></div>'
        f'{blocco_community("pc-community-note")}</aside>'
        f'<section class="pc-steps" aria-labelledby="pc-steps-title"><h2 id="pc-steps-title" class="pc-kicker">{escape(pt("passi", lingua))}</h2>'
        f'<p class="pc-steps-note">{escape(pt("passi_nota", lingua))}</p><ol>{passi}</ol></section>'
        f'</div></div>'
        f'<div class="pc-view pc-view-pad" id="pc-mine" role="tabpanel" aria-labelledby="pc-tab-mine" data-pc-view="mine" hidden><p class="pc-empty">{escape(pt("vuote", lingua))}</p></div>'
        f'<div class="pc-view pc-view-pad" id="pc-community" role="tabpanel" aria-labelledby="pc-tab-community" data-pc-view="community" hidden>{blocco_community("pc-community-tab-note")}</div>'
        f'</div>'
        f'<dialog class="pc-info" data-pc-info aria-labelledby="pc-info-title"><h2 id="pc-info-title">{escape(pt("info", lingua))}</h2>'
        f'<p>{attribuzione_html}</p>'
        f'<p class="pc-based">{basata_html}</p>'
        f'<p>{escape(pt("non_artcraft", lingua))}</p>'
        f'<button type="button" class="btn" data-pc-info-close>{escape(pt("chiudi", lingua))}</button></dialog>'
        f'</section>'
    )
    return pezzo("pcpanel", html)


def carica_creator():
    return json.loads(CREATOR.read_text(encoding="utf-8"))


CREATOR_SOGLIE = (10000, 50000, 100000, 500000, 1000000)
CREATOR_TIPI_ORDINE = ("youtube", "x", "newsletter", "podcast", "corso", "sito")
CREATOR_ARGOMENTI_ORDINE = (
    "programmazione-ai",
    "agenti",
    "ricerca",
    "strumenti-notizie",
    "business",
    "formazione-ml",
    "immagini-video",
)
CREATOR_LIVELLI_ORDINE = ("principiante", "intermedio", "esperto")

CREATOR_PAESI = {
    "AU": {"it": "Australia", "en": "Australia"},
    "BR": {"it": "Brasile", "en": "Brazil"},
    "CA": {"it": "Canada", "en": "Canada"},
    "CH": {"it": "Svizzera", "en": "Switzerland"},
    "CZ": {"it": "Cechia", "en": "Czechia"},
    "DE": {"it": "Germania", "en": "Germany"},
    "EE": {"it": "Estonia", "en": "Estonia"},
    "ES": {"it": "Spagna", "en": "Spain"},
    "FR": {"it": "Francia", "en": "France"},
    "GB": {"it": "Regno Unito", "en": "United Kingdom"},
    "HK": {"it": "Hong Kong", "en": "Hong Kong"},
    "HU": {"it": "Ungheria", "en": "Hungary"},
    "IN": {"it": "India", "en": "India"},
    "IT": {"it": "Italia", "en": "Italy"},
    "JP": {"it": "Giappone", "en": "Japan"},
    "LT": {"it": "Lituania", "en": "Lithuania"},
    "MX": {"it": "Messico", "en": "Mexico"},
    "NL": {"it": "Paesi Bassi", "en": "Netherlands"},
    "NO": {"it": "Norvegia", "en": "Norway"},
    "NZ": {"it": "Nuova Zelanda", "en": "New Zealand"},
    "PH": {"it": "Filippine", "en": "Philippines"},
    "PL": {"it": "Polonia", "en": "Poland"},
    "PT": {"it": "Portogallo", "en": "Portugal"},
    "RU": {"it": "Russia", "en": "Russia"},
    "SE": {"it": "Svezia", "en": "Sweden"},
    "SG": {"it": "Singapore", "en": "Singapore"},
    "SK": {"it": "Slovacchia", "en": "Slovakia"},
    "TW": {"it": "Taiwan", "en": "Taiwan"},
    "UA": {"it": "Ucraina", "en": "Ukraine"},
    "US": {"it": "Stati Uniti", "en": "United States"},
    "VN": {"it": "Vietnam", "en": "Vietnam"},
    "BA": {"it": "Bosnia ed Erzegovina", "en": "Bosnia and Herzegovina"},
    "GE": {"it": "Georgia", "en": "Georgia"},
    "CN": {"it": "Cina", "en": "China"},
    "AT": {"it": "Austria", "en": "Austria"},
    "KR": {"it": "Corea del Sud", "en": "South Korea"},
    "BY": {"it": "Bielorussia", "en": "Belarus"},
    "__none__": {"it": "Non dichiarato", "en": "Not declared"},
}
CREATOR_LINGUE = {
    "it": {"it": "Italiano", "en": "Italian"},
    "en": {"it": "Inglese", "en": "English"},
    "es": {"it": "Spagnolo", "en": "Spanish"},
    "fr": {"it": "Francese", "en": "French"},
    "pt": {"it": "Portoghese", "en": "Portuguese"},
    "de": {"it": "Tedesco", "en": "German"},
    "pl": {"it": "Polacco", "en": "Polish"},
    "zh": {"it": "Cinese", "en": "Chinese"},
    "ka": {"it": "Georgiano", "en": "Georgian"},
    "cs": {"it": "Ceco", "en": "Czech"},
    "hu": {"it": "Ungherese", "en": "Hungarian"},
    "uk": {"it": "Ucraino", "en": "Ukrainian"},
    "ru": {"it": "Russo", "en": "Russian"},
    "ja": {"it": "Giapponese", "en": "Japanese"},
    "bs": {"it": "Bosniaco", "en": "Bosnian"},
}
CREATOR_TIPI = {
    "youtube": {"it": "YouTube", "en": "YouTube"},
    "x": {"it": "X", "en": "X"},
    "newsletter": {"it": "Newsletter", "en": "Newsletter"},
    "podcast": {"it": "Podcast", "en": "Podcast"},
    "corso": {"it": "Corso", "en": "Course"},
    "sito": {"it": "Sito", "en": "Website"},
}
CREATOR_ARGOMENTI = {
    "programmazione-ai": {"it": "Programmazione AI", "en": "AI coding"},
    "immagini-video": {"it": "Immagini e video", "en": "Images & video"},
    "business": {"it": "Business", "en": "Business"},
    "ricerca": {"it": "Ricerca", "en": "Research"},
    "agenti": {"it": "Agenti", "en": "Agents"},
    "strumenti-notizie": {"it": "Strumenti e notizie", "en": "Tools & news"},
    "formazione-ml": {"it": "Formazione ML", "en": "ML education"},
}
CREATOR_LIVELLI = {
    "principiante": {"it": "Principiante", "en": "Beginner"},
    "intermedio": {"it": "Intermedio", "en": "Intermediate"},
    "esperto": {"it": "Esperto", "en": "Expert"},
}
DESIGN_TOKENS = (
    ("--color-chrome", "#0A0B0D"),
    ("--color-control-line", "#5F6672"),
    ("--color-on-light", "#08090A"),
    ("--color-acc-soft", "#78BAFF"),
    ("--color-acc-line", "#1E598C"),
    ("--color-acc-tint", "#102335"),
    ("--color-link", "#8EC7FF"),
    ("--color-star", "#DFBC73"),
    ("--color-brand-star", "#E9FF74"),
    ("--color-fav", "#FC86AB"),
    ("--color-icon-bg", "#1C2027"),
    ("--color-scrim", "rgba(4,5,6,.86)"),
    ("--font-display", "Archivo,Inter,sans-serif"),
    ("--text-micro", "9.5px"),
    ("--text-xs", "11px"),
    ("--text-sm", "12.5px"),
    ("--text-md", "16.5px"),
    ("--text-lg", "20px"),
    ("--text-xl", "29px"),
    ("--radius-sm", "3px"),
    ("--radius-md", "5px"),
    ("--radius-lg", "9px"),
    ("--spacing-cell", "15px"),
    ("--space-1", "4px"),
    ("--space-2", "8px"),
    ("--space-3", "12px"),
    ("--space-4", "18px"),
    ("--space-5", "24px"),
)


def applica_token_design(css):
    """Mantiene i token di tema di DESIGN.md in design.css anche dopo un export completo da Doop (#212, #214)."""
    blocco = ":root{--acc:#0089ff;--dim2:#9297a0;" + ";".join(f"{k}:{v}" for k, v in DESIGN_TOKENS) + "}"
    nuovo, trovati = re.subn(r":root\{--acc:#0089ff;--dim2:#9297a0[^}]*\}", blocco, css, count=1)
    assert trovati == 1, "il blocco :root di design.css è cambiato"
    return nuovo


MESI_BREVI = {
    "it": ("gen", "feb", "mar", "apr", "mag", "giu", "lug", "ago", "set", "ott", "nov", "dic"),
    "en": ("Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"),
}


def data_breve(iso, lingua):
    anno, mese, giorno = (int(p) for p in iso.split("-"))
    nome_mese = MESI_BREVI[lingua][mese - 1]
    return f"{giorno} {nome_mese} {anno}" if lingua == "it" else f"{nome_mese} {giorno}, {anno}"


CREATOR_TESTI = {
    "schede": {"it": "Vista sezione Creator", "en": "Creator section views"},
    "catalogo": {"it": "Catalogo", "en": "Catalog"},
    "preferiti": {"it": "Preferiti", "en": "Favorites"},
    "tutti": {"it": "Tutti i creator", "en": "All creators"},
    "cerca": {"it": "Cerca creator, argomento o canale…", "en": "Search creators, topics or channels…"},
    "argomenti": {"it": "Argomenti", "en": "Topics"},
    "tutti_argomenti": {"it": "Tutti gli argomenti", "en": "All topics"},
    "criteri": {"it": "Criteri usati", "en": "Criteria used"},
    "criteri_testo": {
        "it": "Solo profili pubblici con oltre 10.000 seguaci su almeno un canale ufficiale e contenuti pubblicati negli ultimi 6 mesi. Il paese compare solo quando il creator lo dichiara; ogni numero ha la sua fonte e la data di verifica.",
        "en": "Public profiles only, with over 10,000 followers on at least one official channel and content published in the last 6 months. Country is shown only when declared by the creator; every count carries its source and verification date.",
    },
    "paese": {"it": "Paese", "en": "Country"},
    "paese_tutti": {"it": "Tutti", "en": "All"},
    "paese_dichiarato": {"it": "Paese dichiarato", "en": "Declared country"},
    "lingua": {"it": "Lingua", "en": "Language"},
    "lingua_tutte": {"it": "Tutte", "en": "All"},
    "tipo": {"it": "Tipo di contenuto", "en": "Content type"},
    "tipo_tutti": {"it": "Tutti", "en": "All"},
    "argomento": {"it": "Argomento", "en": "Topic"},
    "argomento_tutti": {"it": "Tutti", "en": "All"},
    "livello": {"it": "Livello", "en": "Level"},
    "livello_tutti": {"it": "Tutti", "en": "All"},
    "seguaci": {"it": "Seguaci", "en": "Followers"},
    "seguaci_qualsiasi": {"it": "Qualsiasi", "en": "Any"},
    "seguaci_oltre": {"it": "Oltre {n}", "en": "Over {n}"},
    "ordina": {"it": "Ordina per", "en": "Sort by"},
    "ordina_seguaci": {"it": "Più seguaci", "en": "Most followers"},
    "ordina_recenti": {"it": "Più recenti", "en": "Most recent"},
    "ordina_nome": {"it": "Nome", "en": "Name"},
    "azzera": {"it": "Azzera filtri", "en": "Reset filters"},
    "nessuno": {"it": "Nessun creator corrisponde ai filtri.", "en": "No creators match your filters."},
    "nessun_preferito": {
        "it": "Salva un creator con il cuore per ritrovarlo qui.",
        "en": "Save a creator with the heart to find them here.",
    },
    "unita_sing": {"it": "creator", "en": "creator"},
    "unita_plur": {"it": "creator", "en": "creators"},
    "stato_barra": {"it": "Creator · {n} {u}", "en": "Creator · {n} {u}"},
    "stato_barra_filtrati": {"it": "Creator · {n} di {tot} {u}", "en": "Creator · {n} of {tot} {u}"},
    "canali": {"it": "Canali ufficiali", "en": "Official channels"},
    "seguaci_unita": {"it": "seguaci", "en": "followers"},
    "fonte": {"it": "Fonte", "en": "Source"},
    "ultimo_contenuto": {"it": "Ultimo contenuto", "en": "Latest content"},
    "salva_preferito": {"it": "Salva nei preferiti", "en": "Save to favorites"},
}


def ct(chiave, lingua):
    return CREATOR_TESTI[chiave][lingua]


def payload_creator(lingua, creator):
    voci = []
    for voce in creator["entries"]:
        paese = voce["country"]
        assert paese is None or paese in CREATOR_PAESI, f"paese creator senza traduzione: {paese}"
        for codice in voce["languages"]:
            assert codice in CREATOR_LINGUE, f"lingua creator senza traduzione: {codice}"
        for tipo in voce["content_types"]:
            assert tipo in CREATOR_TIPI, f"tipo contenuto creator senza traduzione: {tipo}"
        for argomento in voce["topics"]:
            assert argomento in CREATOR_ARGOMENTI, f"argomento creator senza traduzione: {argomento}"
        assert voce["level"] in CREATOR_LIVELLI, f"livello creator senza traduzione: {voce['level']}"
        canali = []
        for canale in voce["channels"]:
            assert canale["type"] in CREATOR_TIPI, f"tipo canale creator senza traduzione: {canale['type']}"
            canali.append(
                {
                    "type": canale["type"],
                    "url": canale["url"],
                    "followers": canale["followers"],
                    "followers_source": canale["followers_source"],
                    "followers_checked_on": canale["followers_checked_on"],
                    "last_content_on": canale["last_content_on"],
                }
            )
        voci.append(
            {
                "id": voce["id"],
                "name": voce["name"],
                "country": paese,
                "country_source": voce["country_source"],
                "languages": voce["languages"],
                "content_types": voce["content_types"],
                "topics": voce["topics"],
                "level": voce["level"],
                "description": voce["description"][lingua],
                "channels": canali,
                # Solo se la scheda ha un'immagine ufficiale: l'indirizzo non va al pannello,
                # lo legge Rust dal catalogo (#433).
                "has_image": voce.get("image") is not None,
            }
        )
    etichette = {
        "country": {k: v[lingua] for k, v in CREATOR_PAESI.items()},
        "language": {k: v[lingua] for k, v in CREATOR_LINGUE.items()},
        "content_type": {k: v[lingua] for k, v in CREATOR_TIPI.items()},
        "topic": {k: v[lingua] for k, v in CREATOR_ARGOMENTI.items()},
        "level": {k: v[lingua] for k, v in CREATOR_LIVELLI.items()},
        "ui": {
            k: ct(k, lingua)
            for k in (
                "tutti",
                "preferiti",
                "nessuno",
                "nessun_preferito",
                "unita_sing",
                "unita_plur",
                "stato_barra",
                "stato_barra_filtrati",
                "paese_dichiarato",
                "canali",
                "seguaci_unita",
                "fonte",
                "ultimo_contenuto",
                "salva_preferito",
            )
        },
    }
    return {"labels": etichette, "entries": voci}


def pannello_creator(lingua, creator):
    """La sezione Creator (#212): dati pubblici da crates/core/creator.json, 6 filtri, ricerca, Preferiti."""
    voci = creator["entries"]
    totale = len(voci)
    paesi_presenti = sorted(
        {v["country"] for v in voci if v["country"] is not None},
        key=lambda code: CREATOR_PAESI[code][lingua].lower(),
    )
    ha_paese_mancante = any(v["country"] is None for v in voci)
    opzioni_paesi = "".join(
        f'<option value="{escape(code)}">{escape(CREATOR_PAESI[code][lingua])}</option>' for code in paesi_presenti
    )
    if ha_paese_mancante:
        opzioni_paesi += f'<option value="__none__">{escape(CREATOR_PAESI["__none__"][lingua])}</option>'

    lingue_presenti = sorted(
        {code for v in voci for code in v["languages"]},
        key=lambda code: CREATOR_LINGUE[code][lingua].lower(),
    )
    opzioni_lingue = "".join(
        f'<option value="{escape(code)}">{escape(CREATOR_LINGUE[code][lingua])}</option>' for code in lingue_presenti
    )

    tipi_presenti = [k for k in CREATOR_TIPI_ORDINE if any(k in v["content_types"] for v in voci)]
    opzioni_tipi = "".join(
        f'<option value="{escape(k)}">{escape(CREATOR_TIPI[k][lingua])}</option>' for k in tipi_presenti
    )

    opzioni_argomenti = "".join(
        f'<option value="{escape(k)}">{escape(CREATOR_ARGOMENTI[k][lingua])}</option>' for k in CREATOR_ARGOMENTI_ORDINE
    )
    opzioni_livelli = "".join(
        f'<option value="{escape(k)}">{escape(CREATOR_LIVELLI[k][lingua])}</option>' for k in CREATOR_LIVELLI_ORDINE
    )
    opzioni_seguaci = "".join(
        f'<option value="{soglia}">{escape(ct("seguaci_oltre", lingua).format(n=numero(soglia, lingua)))}</option>'
        for soglia in CREATOR_SOGLIE
    )

    conteggi_argomenti = {k: sum(1 for v in voci if k in v["topics"]) for k in CREATOR_ARGOMENTI_ORDINE}
    pulsanti_argomenti = "".join(
        f'<button type="button" class="cat" data-creator-topic="{escape(k)}" aria-pressed="false">'
        f'<span>{escape(CREATOR_ARGOMENTI[k][lingua])}</span>'
        f'<span class="n" data-creator-topic-count>{conteggi_argomenti[k]}</span></button>'
        for k in CREATOR_ARGOMENTI_ORDINE
    )

    nota_criteri = ct("criteri_testo", lingua)
    data_verifica = data_breve(creator["checked_on"], lingua)
    unita_totale = ct("unita_sing" if totale == 1 else "unita_plur", lingua)
    stato_barra = ct("stato_barra", lingua).format(n=numero(totale, lingua), u=unita_totale)
    payload = json.dumps(payload_creator(lingua, creator), ensure_ascii=False).replace("</", "<\\/")

    html = (
        f'<section class="creator-panel" data-creator-panel hidden aria-labelledby="creator-panel-title" data-status="{escape(stato_barra)}">'
        f'<div class="creator-bar">'
        f'<div class="creator-tabs" role="tablist" aria-label="{escape(ct("schede", lingua))}">'
        f'<button type="button" role="tab" id="creator-tab-catalog" class="on" data-creator-tab="catalog" aria-selected="true" aria-controls="creator-tabpanel" tabindex="0">{escape(ct("catalogo", lingua))}</button>'
        f'<button type="button" role="tab" id="creator-tab-favorites" data-creator-tab="favorites" aria-selected="false" aria-controls="creator-tabpanel" tabindex="-1">{escape(ct("preferiti", lingua))}</button>'
        f'</div><div class="spacer"></div>'
        f'<input class="inp" type="search" data-creator-search placeholder="{escape(ct("cerca", lingua))}" aria-label="{escape(ct("cerca", lingua))}">'
        f'</div>'
        f'<div class="creator-body">'
        f'<aside class="rail creator-rail" aria-label="{escape(ct("argomenti", lingua))}">'
        f'<div class="rail-h mono">{escape(ct("argomenti", lingua))}</div>'
        f'<button type="button" class="cat on" data-creator-topic="" aria-pressed="true">'
        f'<span>{escape(ct("tutti_argomenti", lingua))}</span><span class="n" data-creator-topic-count>{totale}</span></button>'
        f'{pulsanti_argomenti}'
        f'<div class="rail-foot" data-creator-criteria><p class="creator-criteria-head mono">{escape(ct("criteri", lingua))} · <time datetime="{escape(creator["checked_on"])}">{escape(data_verifica)}</time></p>'
        f'<p>{escape(nota_criteri)}</p></div>'
        f'</aside>'
        f'<main class="main creator-main" data-creator-main>'
        f'<div id="creator-tabpanel" class="creator-tabpanel" role="tabpanel" aria-labelledby="creator-tab-catalog" data-creator-tabpanel>'
        f'<div class="mhead"><h1 id="creator-panel-title" data-creator-title>{escape(ct("tutti", lingua))}</h1>'
        f'<span class="cnt" aria-live="polite" data-creator-count>{escape(numero(totale, lingua))} {escape(unita_totale)}</span></div>'
        f'<details class="creator-criteria-narrow" data-creator-criteria-narrow>'
        f'<summary class="mono">{escape(ct("criteri", lingua))} · <time datetime="{escape(creator["checked_on"])}">{escape(data_verifica)}</time></summary>'
        f'<p>{escape(nota_criteri)}</p></details>'
        f'<div class="catalog-filters creator-filters">'
        f'<label>{escape(ct("paese", lingua))}<select data-creator-filter="country"><option value="">{escape(ct("paese_tutti", lingua))}</option>{opzioni_paesi}</select></label>'
        f'<label>{escape(ct("lingua", lingua))}<select data-creator-filter="language"><option value="">{escape(ct("lingua_tutte", lingua))}</option>{opzioni_lingue}</select></label>'
        f'<label>{escape(ct("tipo", lingua))}<select data-creator-filter="content_type"><option value="">{escape(ct("tipo_tutti", lingua))}</option>{opzioni_tipi}</select></label>'
        f'<label>{escape(ct("argomento", lingua))}<select data-creator-filter="topic"><option value="">{escape(ct("argomento_tutti", lingua))}</option>{opzioni_argomenti}</select></label>'
        f'<label>{escape(ct("livello", lingua))}<select data-creator-filter="level"><option value="">{escape(ct("livello_tutti", lingua))}</option>{opzioni_livelli}</select></label>'
        f'<label>{escape(ct("seguaci", lingua))}<select data-creator-filter="followers_min"><option value="">{escape(ct("seguaci_qualsiasi", lingua))}</option>{opzioni_seguaci}</select></label>'
        f'<label>{escape(ct("ordina", lingua))}<select data-creator-filter="sort">'
        f'<option value="followers">{escape(ct("ordina_seguaci", lingua))}</option>'
        f'<option value="recent">{escape(ct("ordina_recenti", lingua))}</option>'
        f'<option value="name">{escape(ct("ordina_nome", lingua))}</option>'
        f'</select></label>'
        f'<button type="button" class="btn" data-creator-reset>{escape(ct("azzera", lingua))}</button>'
        f'</div>'
        f'<div class="creator-grid" data-creator-grid></div>'
        f'<div class="creator-empty" data-creator-empty hidden><p data-creator-empty-text></p>'
        f'<button type="button" class="btn" data-creator-empty-reset>{escape(ct("azzera", lingua))}</button></div>'
        f'</div></main></div>'
        f'<script type="application/json" data-creator-data>{payload}</script></section>'
    )
    return pezzo("creatorpanel", html)


def pezzo(nome, html):
    return f"<!--s:{nome}-->{html}<!--/s:{nome}-->"


def barra_sezioni(lingua):
    """Solo le sezioni che funzionano: App, AI, Explain, Creator. Una sezione che non funziona non si mostra spenta."""
    voci = []
    for identificativo, nomi, attiva in SEZIONI:
        assert attiva, f"la sezione {identificativo} non funziona: non va in SEZIONI"
        if identificativo == SEPARATORE_PRIMA_DI:
            voci.append('<span class="section-sep" role="separator" aria-orientation="vertical"></span>')
        corrente = ' aria-current="page"' if identificativo == "app" else ""
        voci.append(f'<button type="button" class="section-tab" data-section-tab="{identificativo}"{corrente}>{escape(nomi[lingua])}</button>')
    return pezzo("nav", f'<nav class="sections" aria-label="{escape(t("sezioni", lingua))}">{"".join(voci)}</nav>')


def schede_ai_in_arrivo(lingua):
    bottoni = "".join(
        f'<button type="button" class="soon-tab" data-only-section="ai" hidden data-ai-soon="{identificativo}" aria-disabled="true" '
        f'aria-describedby="tab-soon-note">{escape(nomi[lingua])}<em class="soon-tag">{escape(t("in_arrivo", lingua))}</em></button>'
        for identificativo, nomi in SCHEDE_IN_ARRIVO
    )
    return pezzo("schede", bottoni)


def selettore_spiegazioni(lingua):
    return pezzo(
        "spiegazioni",
        f'<div class="explain" data-only-section="ai" hidden><span id="explain-label" class="explain-label">{escape(t("spiegazioni", lingua))}</span>'
        f'<div class="seg" role="group" aria-labelledby="explain-label">'
        f'<button type="button" class="on" data-explain="beginner" aria-pressed="true">{escape(t("spiegazioni_principiante", lingua))}</button>'
        f'<button type="button" data-explain="intermediate" aria-pressed="false">{escape(t("spiegazioni_intermedio", lingua))}</button>'
        f'<button type="button" data-explain="expert" aria-pressed="false">{escape(t("spiegazioni_esperto", lingua))}</button></div></div>',
    )


def segmento_tipo(lingua):
    bottoni = "".join(
        f'<button type="button" class="{"on" if valore == "all" else ""}" data-catalog-kind="{valore}" aria-pressed="{str(valore == "all").lower()}">'
        f'{escape(t("tipo_" + chiave, lingua))}</button>'
        for valore, chiave in (("all", "tutto"), ("repo", "repo"), ("mcp", "mcp"), ("skill", "skill"))
    )
    return pezzo(
        "tipo", f'<div class="seg" role="group" aria-label="{escape(t("tipo", lingua))}" data-only-section="ai" hidden>{bottoni}</div>'
    )


def filtri_nuovi(lingua, programmi, ai):
    stelle = "".join(
        f'<option value="{soglia}">{escape(t("stelle_oltre", lingua).format(n=numero(soglia, lingua)))}</option>' for soglia in SOGLIE
    )
    livelli = "".join(
        f'<option value="{valore}">{escape(t("livello_" + valore, lingua))}</option>' for valore in ("base", "intermedio", "avanz")
        if valore != "intermedio" or any(voce["level"] == valore for voce in ai["entries"])
    )
    opzioni_programmi = "".join(
        f'<option value="{escape(p["id"])}">{escape(p["name"])}</option>' for p in programmi["programs"]
    )
    return pezzo(
        "filtri",
        f'<label data-only-section="ai" hidden>{escape(t("stelle", lingua))}<select data-filter="stars_min">'
        f'<option value="">{escape(t("stelle_qualsiasi", lingua))}</option>{stelle}</select></label>'
        f'<label data-only-section="ai" hidden>{escape(t("livello", lingua))}<select data-filter="level_ai">'
        f'<option value="">{escape(t("livello_tutti", lingua))}</option>{livelli}</select></label>'
        f'<label data-only-section="ai" hidden>{escape(t("programma", lingua))}<select data-filter="program">'
        f'<option value="">{escape(t("programma_tutti", lingua))}</option>{opzioni_programmi}</select></label>'
        f'<label data-only-section="ai" hidden>{escape(t("lingua", lingua))}<select data-filter="language_ai">'
        f'<option value="">{escape(t("filtro_tutte", lingua))}</option></select></label>'
        f'<label data-only-section="ai" hidden>{escape(t("licenza", lingua))}<select data-filter="license_ai">'
        f'<option value="">{escape(t("filtro_tutte", lingua))}</option></select></label>',
    )


def dati_feed(lingua, nomi_categorie):
    """I nomi delle categorie del pannello Repo (riserva + nomi App, vince l'App) e le parole del feed, per `ai-repo.js`.

    La riserva di `repo_panel` (`giochi`, `casa`, `eventi`) vale quando nessuna app usa quella chiave; il nome della
    sezione App vince sempre sulla riserva, come faceva il pannello Repo (0.30.1: la scheda Repo entra in AI).
    """
    unite = {chiave: nomi[lingua] for chiave, nomi in CATEGORIE_RISERVA.items()}
    unite.update(nomi_categorie or {})

    def tr(inglese):
        return TESTI_REPO[inglese] if lingua == "it" else inglese

    return {
        "key": repo_public_key(),
        "categories": unite,
        "labels": {
            "open": tr("Open repository"),
            "audience": tr("Who it is for"),
            "free": tr("Free"),
            "reason": tr("No installable package is available in the catalog."),
            "error": tr("Repository catalog unavailable."),
            "retry": tr("Retry"),
            "updated": tr("Updated"),
            "language": t("lingua", lingua),
            "license": t("licenza", lingua),
            "type": t("tipo", lingua),
            "project": t("tipo_progetto", lingua),
            "stars": t("stelle_github", lingua),
            "details": t("vedi_scheda", lingua),
        },
    }


def sezioni_di(valore, in_app, in_ai):
    """`app`, `ai` o `app ai`: in quali sezioni compare un autore o una categoria."""
    parti = [nome for nome, presente in (("app", valore in in_app), ("ai", valore in in_ai)) if presente]
    return " ".join(parti)


def pulisci(pagina):
    """Toglie quello che una passata precedente ha messo, così `apply` si può ripetere."""
    pagina = re.sub(r"<!--s:(\w+)-->.*?<!--/s:\1-->", "", pagina, flags=re.S)
    pagina = re.sub(r'<div class="sr-only"[^>]*data-section-status[^>]*></div>', "", pagina)
    pagina = re.sub(r' data-sections="[^"]*"', "", pagina)
    pagina = re.sub(r' data-only-section="[^"]*"( hidden)?', "", pagina)
    pagina = re.sub(r' data-ai-(?:label|all|text|latest|unit|empty|empty-favorites|sort|short)="[^"]*"', "", pagina)
    pagina = re.sub(r'<span class="long">([^<]*)</span>MCP', r"\1MCP", pagina)
    return pagina


def apply(pagina, lingua, app, ai, programmi, creator=None):
    """La pagina con le sezioni. `app` = schede di curated.json, `ai` = file ai.json, `programmi` = ai-programmi.json, `creator` = creator.json."""
    pagina = pulisci(pagina)
    if creator is None:
        creator = carica_creator()
    autori_app = {voce["author"] for voce in app}
    autori_ai = {voce["author"] for voce in ai["entries"]}
    categorie_app = {voce["category"] for voce in app}
    categorie_ai = {voce["category"] for voce in ai["entries"]}

    # 1. la barra delle sezioni, tra il marchio e le azioni; «Collega agente · MCP» diventa «MCP» in una finestra stretta
    fine_marchio = '</span></div>\n<div class="header-actions">'
    assert pagina.count(fine_marchio) == 1, "l'intestazione di Doop è cambiata"
    pagina = pagina.replace(fine_marchio, "</span></div>" + barra_sezioni(lingua) + '\n<div class="header-actions">', 1)
    pagina, trovati = re.subn(
        r'(<button class="btn agent-link" data-view="mcp_connect">)([^<]* · )MCP</button>', r'\1<span class="long">\2</span>MCP</button>', pagina, count=1
    )
    assert trovati == 1, "il tasto «Collega agente · MCP» di Doop è cambiato"

    # 2. schede che esistono solo nella sezione App (Le mie app, SH*FTER, Trova app, Kit, Aggiornamenti) e quelle spente della sezione AI
    for vecchio in (
        r'(<span class="" data-view="manage")',
        r'(<button type="button" class="shifter-tab [^"]*" data-view="shifter")',
        r'(<button type="button" class="find_apps-tab [^"]*" data-view="find_apps")',
        r'(<button type="button" class="kits-tab [^"]*" data-view="kits")',
        r'(<button class="btn" data-view="manage">)',
    ):
        pagina, trovati = re.subn(vecchio, lambda m: m[1].replace("data-view=", 'data-only-section="app" data-view=', 1), pagina, count=1)
        assert trovati == 1, f"manca l'elemento {vecchio}"
    fine_schede = '</div><div class="spacer"></div>'
    assert pagina.count(fine_schede) == 1, "la barra degli strumenti di Doop è cambiata"
    pagina = pagina.replace(fine_schede, schede_ai_in_arrivo(lingua) + fine_schede, 1)
    # il selettore delle spiegazioni sta in alto a destra del contenuto, non nella barra: gli script delle schede di App cambiano lo stato di ogni `.bar .seg > *`
    pagina, trovati = re.subn(r'(<div class="mhead"><h1>.*?</h1>)(</div>)', lambda m: m[1] + selettore_spiegazioni(lingua) + m[2], pagina, count=1, flags=re.S)
    assert trovati == 1, "la testata del catalogo di Doop è cambiata"

    # 3. opzioni dei filtri autore e categoria, voci della barra laterale
    blocco = re.search(r'<select data-filter="provider">.*?</select>', pagina, flags=re.S)
    assert blocco, "il filtro autore non c'è"
    nuovo = re.sub(
        r'<option value="([^"]*)"((?: selected)?>)',
        lambda m: f'<option value="{m[1]}" data-sections="{sezioni_di(escape_inverso(m[1]), autori_app, autori_ai)}"{m[2]}' if m[1] else m[0],
        blocco[0],
    )
    pagina = pagina.replace(blocco[0], stable_provider_options(nuovo), 1)

    blocco = re.search(r'<select data-filter="category">.*?</select>', pagina, flags=re.S)
    assert blocco, "il filtro categoria non c'è"
    nuovo = re.sub(
        r'<option value="([^"]*)"((?: selected)?>)',
        lambda m: f'<option value="{m[1]}" data-sections="{sezioni_di(m[1], categorie_app, categorie_ai)}"{m[2]}' if m[1] else m[0],
        blocco[0],
    )
    pagina = pagina.replace(blocco[0], nuovo, 1)

    pagina = re.sub(
        r'(<button class="cat [^"]*" type="button") data-catalog-category="([^"]*)"((?: [^>]*)?>)',
        lambda m: f'{m[1]} data-catalog-category="{m[2]}"' + (f' data-sections="{sezioni_di(m[2], categorie_app, categorie_ai)}"' if m[2] else "") + m[3],
        pagina,
    )

    # 4. filtri: il segmento Tutte · Base · Avanzate è della sezione App, Tutto · Repo · MCP · Skill della sezione AI; stelle, livello e
    #    programma si aggiungono prima di «Ordina per» (stesso `<label><select>` degli altri); ordinamento, ricerca e titoli con le parole di ogni sezione
    segmento_app = '<div class="catalog-filters"><div class="seg">'
    assert pagina.count(segmento_app) == 1, "la barra dei filtri di Doop è cambiata"
    fine_segmento = re.search(r'<div class="catalog-filters"><div class="seg">.*?</div>', pagina, flags=re.S)
    pagina = pagina.replace(
        fine_segmento[0],
        fine_segmento[0].replace('<div class="seg">', '<div class="seg" data-only-section="app">', 1) + segmento_tipo(lingua),
        1,
    )
    ordina = re.search(r'<label>[^<]*<select data-filter="sort">.*?</select></label>', pagina, flags=re.S)
    assert ordina, "il filtro di ordinamento non c'è"
    parole_ordine = json.dumps(
        {"stars": t("ordina_stelle", lingua), "latest": t("ordina_recenti", lingua), "name": t("ordina_nome", lingua)}, ensure_ascii=False
    )
    ordina_ai = ordina[0].replace('<select data-filter="sort">', f'<select data-filter="sort" data-ai-sort="{escape(parole_ordine)}">', 1)
    pagina = pagina.replace(ordina[0], filtri_nuovi(lingua, programmi, ai) + ordina_ai, 1)
    pagina = pagina.replace(
        "data-catalog-search placeholder=",
        f'data-catalog-search data-ai-text="{escape(t("cerca_ai", lingua))}" placeholder=', 1,
    )
    pagina = pagina.replace(
        "<span data-catalog-title ",
        f'<span data-catalog-title data-ai-text="{escape(t("titolo_ai", lingua))}" ', 1,
    )
    pagina = pagina.replace(
        '<span class="cnt" aria-live="polite">',
        f'<span class="cnt" aria-live="polite" data-ai-unit="{escape(t("unita_ai", lingua))}">', 1,
    )
    pagina = re.sub(
        r'(<div class="catalog-empty" data-empty )(data-empty-favorites=")',
        lambda m: f'{m[1]}data-ai-empty="{escape(t("nessuna_ai", lingua))}" data-ai-empty-favorites="{escape(t("preferiti_ai", lingua))}" {m[2]}',
        pagina, count=1,
    )
    # intestazioni della tabella: «app» diventa «voce» e il terzo titolo («Controllo con un agente») il tipo
    pagina = re.sub(
        r'(<div class="table-row table-labels mono"><span)>([^<]*)(</span><span>[^<]*</span><span)(>[^<]*</span>)',
        lambda m: f'{m[1]} data-ai-label="{t("voce", lingua)}">{m[2]}{m[3]} data-ai-label="{t("tipo", lingua)}"{m[4]}', pagina, count=1,
    )
    pagina = pagina.replace(
        '<button class="cat on" type="button" data-catalog-category=""',
        f'<button class="cat on" type="button" data-ai-all="{escape(t("titolo_ai", lingua))}" data-catalog-category=""', 1,
    )
    # un annuncio per chi usa uno screen reader: il cambio di sezione e quello delle spiegazioni
    annunci = " ".join(
        f'data-text-{chiave}="{escape(t("annuncio_" + chiave, lingua))}"'
        for chiave in ("app", "ai", "explain", "creator", "prompticraft", "principiante", "intermedio", "esperto")
    )
    pagina = pagina.replace(
        '<div class="body">',
        pezzo(
            "annuncio",
            f'<div class="sr-only" role="status" aria-live="polite" data-section-status {annunci}></div>'
            f'<span id="tab-soon-note" class="sr-only">{escape(t("in_arrivo_nota_scheda", lingua))}</span>',
        )
        + '<div class="body">',
        1,
    )
    # il tasto della scheda di una voce AI: «View app» (inglese di Doop) non è una app
    if lingua == "en":
        pagina = re.sub(r'(<button[^>]*data-app-detail="ai-[^"]*"[^>]*>)View app(</button>)', r"\1View details\2", pagina)
    # 5. il modulo della finestra «dove installare» (#211), dopo native.js
    script_native = '<script defer src="native.js"></script>'
    assert pagina.count(script_native) == 1, "i moduli nativi di Doop sono cambiati"
    pagina = pagina.replace(script_native, script_native + pezzo("aiinstall", '<script defer src="ai-install.js"></script>'), 1)
    # 6. i pannelli di Explain (#213, #271) e Creator (#212); le voci del feed Repo entrano in AI a runtime (0.30.1)
    gruppi_cat, nomi_cat = estrai_categorie_app(pagina, app)
    marcatore = '<main class="catalog-detail"'
    assert pagina.count(marcatore) == 1, "il dettaglio del catalogo di Doop è cambiato"
    dati = json.dumps(dati_feed(lingua, nomi_cat), ensure_ascii=False).replace("</", "<\\/")
    pagina = pagina.replace(
        marcatore,
        pannello_explain(lingua, app, gruppi_cat, nomi_cat) + pannello_creator(lingua, creator) + pezzo("feeddata", f'<script type="application/json" data-feed-data>{dati}</script>') + marcatore,
        1,
    )
    assert pagina.count("</body>") == 1, "la pagina di Doop è cambiata"
    pagina = pagina.replace(
        "</body>",
        pezzo("explainscript", '<script src="explain.js"></script>')
        + pezzo("creatorscript", '<script src="creator.js"></script>')
        + pezzo("feedscript", '<script type="module" src="ai-repo.js"></script>')
        + "</body>",
        1,
    )
    return pagina


def escape_inverso(valore):
    return valore.replace("&amp;", "&").replace("&quot;", '"').replace("&#x27;", "'").replace("&lt;", "<").replace("&gt;", ">")


# ---------------------------------------------------------------- catalog.js

MARCA_JS = "// sezioni App · AI · Explain · Creator · Prompticraft (#115)"
MARCA_JS_VECCHIA = "// sezioni App · AI (#115)"  # la bozza: va tolta ripartendo da catalog.js di Doop

# Le righe di `catalog.js` di Doop da toccare, una volta sola ciascuna: (vecchio, nuovo). SEZIONE_JS (sotto) entra davanti alla riga delle categorie.
CLIC_DETTAGLIO_VECCHIO = "    document.addEventListener('click', event => {\n      const button = event.target.closest('[data-app-detail]');\n      if (!button) return;\n      const template = document.getElementById(`app-detail-${button.dataset.appDetail}`);\n      if (!template) return;\n      const surface = button.closest('main');\n      origin = {button, surface, scrollTop:surface?.scrollTop ?? 0};\n      detailContent.replaceChildren(template.content.cloneNode(true));\n      renderCapabilities(button.dataset.appDetail);\n      updateHearts();\n      detail.hidden = back.hidden = false;\n      app.setAttribute('data-detail-active', '');\n      detail.scrollTop = 0;\n      const title = detailContent.querySelector('h1');\n      title.tabIndex = -1;\n      title.focus({preventScroll:true});\n      document.dispatchEvent(new Event('app-detail-open'));\n    });\n"
CLIC_DETTAGLIO_NUOVO = "    // The detail templates come in lots when a detail opens (#704): a missing or failed one is said in the detail, the grid stays.\n    const detailProblem = {\n      it: {title: 'Scheda non disponibile', missing: 'Questa scheda non è nell’elenco.', failed: 'Non siamo riusciti a caricare la scheda. Torna indietro e riprova.'},\n      en: {title: 'Details unavailable', missing: 'This app is not in the list.', failed: 'The details could not be loaded. Go back and try again.'},\n    }[language];\n    function problemContent(kind) {\n      const wrap = document.createElement('div');\n      wrap.className = 'detail-wrap';\n      const heading = document.createElement('h1');\n      heading.textContent = detailProblem.title;\n      const text = document.createElement('p');\n      text.setAttribute('role', 'alert');\n      text.textContent = detailProblem[kind];\n      wrap.append(heading, text);\n      return wrap;\n    }\n    let opening = 0;\n    document.addEventListener('click', async event => {\n      const button = event.target.closest('[data-app-detail]');\n      if (!button) return;\n      const id = button.dataset.appDetail;\n      const mine = ++opening;\n      let template = document.getElementById(`app-detail-${id}`);\n      let problem = '';\n      if (!template) {\n        try {\n          template = await window.shiftDetails?.template(id);\n        } catch (error) {\n          problem = 'failed';\n          console.warn('Detail not loaded', error);\n        }\n        if (!template && !problem) problem = 'missing';\n        if (mine !== opening) return;\n      }\n      const surface = button.closest('main');\n      origin = {button, surface, scrollTop:surface?.scrollTop ?? 0};\n      detailContent.replaceChildren(template ? template.content.cloneNode(true) : problemContent(problem));\n      if (template) {\n        renderCapabilities(id);\n        updateHearts();\n      }\n      detail.hidden = back.hidden = false;\n      app.setAttribute('data-detail-active', '');\n      detail.scrollTop = 0;\n      const title = detailContent.querySelector('h1');\n      title.tabIndex = -1;\n      title.focus({preventScroll:true});\n      if (template) document.dispatchEvent(new Event('app-detail-open'));\n    });\n"

RIGA_CATEGORIE = "  const categories = new Map([...category.options].map(option => [option.value, option.textContent]));"
MODIFICHE_JS = (
    ("  const catalogTitle = title.textContent;", "  let catalogTitle = title.textContent;"),
    ("  const emptyFilters = empty.textContent;", "  let emptyFilters = empty.textContent;"),
    (
        "      if (event.target.closest('.seg > button, [data-view=\"manage\"]')) closeDetail(false);\n",
        "      if (event.target.closest('.seg > button, [data-view=\"manage\"]') && !event.target.closest('[aria-disabled=\"true\"]')) closeDetail(false);\n",
    ),
    (
        "      return (level === 'all_apps' || data.level === level)\n",
        "      return (section === 'ai' ? (!levelAi.value || data.level === levelAi.value) && (kind === 'all' || data.kind === kind) && (!languageAi.value || !data.language || data.language === languageAi.value) && (!licenseAi.value || !data.license || data.license === licenseAi.value) : (level === 'all_apps' || data.level === level))\n",
    ),
    (
        "        && (!provider.value || data.provider === provider.value)\n",
        "        && (data.section || 'app') === section\n"
        "        && (!provider.value || data.provider === provider.value)\n"
        "        && (!starsMin.value || Number(data.stars) > Number(starsMin.value))\n"
        "        && (!program.value || (data.programs || '').split(' ').includes(program.value))\n",
    ),
    (
        "    empty.textContent = favoritesOnly && !groups[0].elements.some(item => favorites.has(item.dataset.app))\n",
        "    empty.textContent = favoritesOnly && !groups[0].elements.some(item => favorites.has(item.dataset.app) && (item.dataset.section || 'app') === section)\n",
    ),
    (
        "    for (const button of categoryButtons) {\n      const key = button.dataset.catalogCategory;\n",
        "    for (const button of kindButtons) {\n      const active = button.dataset.catalogKind === kind;\n"
        "      button.classList.toggle('on', active);\n      button.setAttribute('aria-pressed', active);\n    }\n"
        "    for (const select of filterSelects) select.closest('label')?.classList.toggle('is-set', Boolean(select.value));\n"
        "    for (const button of categoryButtons) {\n      const key = button.dataset.catalogCategory;\n"
        "      button.hidden = Boolean(key) && !(button.dataset.sections || '').split(' ').includes(section);\n",
    ),
    (
        "    loadVisibleMedia();\n  }\n\n  function setInstallOnly",
        "    for (const group of document.querySelectorAll('.category-group')) group.hidden = ![...group.querySelectorAll('.cat')].some(button => !button.hidden);\n"
        "    loadVisibleMedia();\n  }\n\n  function setInstallOnly",
    ),
    (
        "  resetFilters.addEventListener('click', () => {\n    search.value = provider.value = category.value = '';\n    sort.value = 'featured';",
        "  resetFilters.addEventListener('click', () => {\n    search.value = provider.value = category.value = starsMin.value = levelAi.value = program.value = languageAi.value = licenseAi.value = '';\n    kind = 'all';\n    sort.value = section === 'ai' ? 'stars' : 'featured';",
    ),
    (
        "    search.value = provider.value = '';\n    category.value = favoritesOnly ? '' : initialCategory;",
        "    search.value = provider.value = starsMin.value = levelAi.value = program.value = languageAi.value = licenseAi.value = '';\n    kind = 'all';\n    category.value = favoritesOnly ? '' : initialCategory;",
    ),
    (
        "  catalog.addEventListener('favorites-changed', () => render());",
        "  for (const tab of sectionTabs) tab.addEventListener('click', () => { if (tab.getAttribute('aria-disabled') !== 'true') { setSection(tab.dataset.sectionTab); tab.focus({preventScroll: true}); } });\n"
        "  for (const tab of [...sectionTabs, ...soonTabs]) tab.addEventListener('keydown', event => moveInSections(event, tab));\n"
        "  for (const button of kindButtons) button.addEventListener('click', () => { kind = button.dataset.catalogKind; render(); });\n"
        "  for (const button of explainButtons) button.addEventListener('click', () => setExplain(button.dataset.explain));\n"
        "  for (const button of explainButtons) button.addEventListener('keydown', event => {\n"
        "    const at = explainButtons.indexOf(button);\n"
        "    const next = {ArrowRight: explainButtons[(at + 1) % explainButtons.length], ArrowLeft: explainButtons[(at + explainButtons.length - 1) % explainButtons.length], Home: explainButtons[0], End: explainButtons.at(-1)}[event.key];\n"
        "    if (!next) return;\n"
        "    event.preventDefault();\n"
        "    next.focus();\n"
        "    setExplain(next.dataset.explain);\n"
        "  });\n"
        "  // The scripts of the App tabs set aria-pressed and `on` on every `.bar .seg > *`: an item that is off must not become a toggle.\n"
        "  for (const tab of document.querySelectorAll('[data-ai-soon]')) new MutationObserver(() => { if (tab.hasAttribute('aria-pressed')) tab.removeAttribute('aria-pressed'); if (tab.classList.contains('on')) tab.classList.remove('on'); }).observe(tab, {attributes: true, attributeFilter: ['aria-pressed', 'class']});\n"
        "  filterOptions();\n"
        "  for (const select of [starsMin, levelAi, program, languageAi, licenseAi]) select.addEventListener('change', () => render());\n"
        "  catalog.addEventListener('favorites-changed', () => render());",
    ),
    (CLIC_DETTAGLIO_VECCHIO, CLIC_DETTAGLIO_NUOVO),
)


def marca_js():
    """La riga che dice quale versione della patch c'è in `catalog.js`: cambia se cambia una modifica, così un file vecchio non passa il controllo."""
    impronta = hashlib.sha256(json.dumps([SEZIONE_JS, MODIFICHE_JS]).encode()).hexdigest()[:10]
    return f"{MARCA_JS} {impronta}"


def patch_catalog_js(script):
    """`catalog.js` con la logica di sezione. Si ferma se Doop ha cambiato le righe da toccare (come `native_catalog_script`)
    o se il file ha la patch di un'altra versione (si riparte dal file di Doop)."""
    marca = marca_js()
    if marca in script:
        return script
    assert MARCA_JS not in script and MARCA_JS_VECCHIA not in script, (
        "catalog.js ha la patch di un'altra versione: ripartire dal file di Doop (export_tauri_proof.py senza --catalog-only)"
    )

    def una_volta(testo, vecchio, nuovo):
        assert testo.count(vecchio) == 1, f"catalog.js non ha più una sola volta: {vecchio[:60]}"
        return testo.replace(vecchio, nuovo, 1)

    script = una_volta(script, RIGA_CATEGORIE, SEZIONE_JS.replace(MARCA_JS, marca, 1) + RIGA_CATEGORIE)
    for vecchio, nuovo in MODIFICHE_JS:
        script = una_volta(script, vecchio, nuovo)
    return script


SEZIONE_JS = f"""  {MARCA_JS}
  const sectionRoot = document.querySelector('.app');
  sectionRoot.dataset.section = 'app';
  const starsMin = select('stars_min');
  const levelAi = select('level_ai');
  const program = select('program');
  const languageAi = select('language_ai');
  const licenseAi = select('license_ai');
  const filterSelects = [provider, category, starsMin, levelAi, program, languageAi, licenseAi];
  const sectionTabs = [...document.querySelectorAll('[data-section-tab]')];
  const soonTabs = [...document.querySelectorAll('[data-section-soon]')];
  const kindButtons = [...document.querySelectorAll('[data-catalog-kind]')];
  const explainButtons = [...document.querySelectorAll('[data-explain]')];
  const announcer = document.querySelector('[data-section-status]');
  const bodyEl = document.querySelector('.app > .body');
  const toolbarEl = document.querySelector('.app > .bar');
  const explainPanel = document.querySelector('[data-explain-panel]');
  const creatorPanel = document.querySelector('[data-creator-panel]');
  const pcPanel = document.querySelector('[data-prompticraft-panel]');
  let section = 'app';
  let kind = 'all';
  let explain = 'beginner';
  const allProviders = [...provider.options];
  const allCategories = [...category.options];
  const allSorts = [...sort.options];
  const allLanguages = [...languageAi.options];
  const allLicenses = [...licenseAi.options];
  const sectionsOf = option => (option.dataset.sections || '').split(' ');
  const headerLabels = [...table.querySelectorAll('.table-labels span')];
  const counter = count.parentElement;
  const allButton = categoryButtons.find(button => !button.dataset.catalogCategory);
  const aiSort = JSON.parse(sort.dataset.aiSort || '{{}}');
  const sectionText = {{
    app: {{
      title: title.textContent, placeholder: search.placeholder, empty: empty.textContent,
      emptyFavorites: empty.dataset.emptyFavorites, unit: count.nextSibling.textContent,
      labels: headerLabels.map(label => label.textContent), all: allButton?.firstChild?.textContent,
    }},
    ai: {{
      title: title.dataset.aiText, placeholder: search.dataset.aiText, empty: empty.dataset.aiEmpty,
      emptyFavorites: empty.dataset.aiEmptyFavorites, unit: ' ' + counter.dataset.aiUnit,
      labels: headerLabels.map(label => label.dataset.aiLabel ?? label.textContent), all: allButton?.dataset.aiAll,
    }},
  }};
  // Explain, Creator and Prompticraft reuse the App catalog words: their view hides the catalog (#226, #212, #214).
  sectionText.explain = sectionText.app;
  sectionText.creator = sectionText.app;
  sectionText.prompticraft = sectionText.app;
  function announce(text) {{
    if (announcer && text) announcer.textContent = text;
  }}
  function filterOptions() {{
    // Authors, categories and sort orders of the active section only. The browser picks an option by itself when a select is refilled: say «all».
    provider.replaceChildren(...allProviders.filter(option => !option.value || sectionsOf(option).includes(section)));
    category.replaceChildren(...allCategories.filter(option => !option.value || sectionsOf(option).includes(section)));
    languageAi.replaceChildren(...allLanguages.filter(option => !option.value || sectionsOf(option).includes(section)));
    licenseAi.replaceChildren(...allLicenses.filter(option => !option.value || sectionsOf(option).includes(section)));
    provider.selectedIndex = 0;
    category.selectedIndex = 0;
    languageAi.selectedIndex = 0;
    licenseAi.selectedIndex = 0;
    if (section === 'ai') {{
      const options = ['stars', 'latest', 'name'].map(value => {{
        const option = allSorts.find(candidate => candidate.value === value).cloneNode(true);
        option.textContent = aiSort[value] || option.textContent;
        return option;
      }});
      sort.replaceChildren(...options);
    }} else sort.replaceChildren(...allSorts);
    sort.value = section === 'ai' ? 'stars' : 'featured';
  }}
  function setExplain(next) {{
    explain = next;
    for (const button of explainButtons) {{
      const active = button.dataset.explain === explain;
      button.classList.toggle('on', active);
      button.setAttribute('aria-pressed', active);
    }}
    for (const box of document.querySelectorAll('[data-ai-explain]')) box.firstElementChild.textContent = box.dataset[explain];
    announce(announcer?.dataset[{{beginner: 'textPrincipiante', intermediate: 'textIntermedio', expert: 'textEsperto'}}[explain]]);
  }}
  function moveInSections(event, tab) {{
    // Arrows, Home and End move the focus along the section bar (the soon items too: they are focusable and say why they are off).
    const items = [...document.querySelectorAll('.sections .section-tab')];
    const at = items.indexOf(tab);
    const target = {{ArrowRight: items[(at + 1) % items.length], ArrowLeft: items[(at + items.length - 1) % items.length], Home: items[0], End: items.at(-1)}}[event.key];
    if (!target) return;
    event.preventDefault();
    target.focus();
  }}
  function setSection(next) {{
    if (next === section || !sectionText[next]) return;
    if (!detail?.hidden) document.querySelector('[data-close-detail]')?.click();
    // From the view of a panel (My apps, SH*FTER, Find apps, Kits) go back to the catalog first: the panel belongs to the App section.
    if (document.querySelector('.body').hidden || catalog.hidden) catalogButton.click();
    section = next;
    const words = sectionText[section];
    sectionRoot.dataset.section = section;
    // A single `aria-current` follows the open section (#226, #212, #214): Explain, Creator and
    // Prompticraft each show their own panel and hide the catalog body.
    const showingExplain = section === 'explain';
    const showingCreator = section === 'creator';
    const showingPrompticraft = section === 'prompticraft';
    const showingPanel = showingExplain || showingCreator || showingPrompticraft;
    if (explainPanel) explainPanel.hidden = !showingExplain;
    if (creatorPanel) creatorPanel.hidden = !showingCreator;
    if (pcPanel) pcPanel.hidden = !showingPrompticraft;
    if (bodyEl) bodyEl.hidden = showingPanel;
    if (toolbarEl) toolbarEl.hidden = showingPanel;
    // footer.status sits after catalog.js in the document, so query it when switching sections (#214, #212).
    const statusLead = document.querySelector('footer.status > span:not([class])');
    const activePanel = showingCreator ? creatorPanel : showingPrompticraft ? pcPanel : null;
    if (statusLead) {{
      if (activePanel && activePanel.dataset.status) {{
        if (!statusLead.dataset.catalogStatus) statusLead.dataset.catalogStatus = statusLead.textContent;
        statusLead.textContent = activePanel.dataset.status;
      }} else if (statusLead.dataset.catalogStatus) {{
        statusLead.textContent = statusLead.dataset.catalogStatus;
        delete statusLead.dataset.catalogStatus;
      }}
    }}
    favoritesOnly = false;
    installOnly = false;
    search.value = provider.value = category.value = starsMin.value = levelAi.value = program.value = languageAi.value = licenseAi.value = '';
    level = initialLevel;
    kind = 'all';
    filterOptions();
    for (const tab of [...sectionTabs, ...soonTabs]) {{
      if (tab.dataset.sectionTab === section) tab.setAttribute('aria-current', 'page');
      else tab.removeAttribute('aria-current');
    }}
    for (const element of document.querySelectorAll('[data-only-section]')) element.hidden = element.dataset.onlySection !== section;
    if (!showingPanel) {{
      catalogTitle = words.title;
      search.placeholder = words.placeholder;
      search.setAttribute('aria-label', words.placeholder);
      emptyFilters = words.empty;
      empty.dataset.emptyFavorites = words.emptyFavorites;
      count.nextSibling.textContent = words.unit;
      headerLabels.forEach((label, position) => {{ label.textContent = words.labels[position]; }});
      if (allButton?.firstChild && words.all) allButton.firstChild.textContent = words.all;
    }}
    installFilter.hidden = section === 'ai';
    for (const group of document.querySelectorAll('.category-group')) group.open = section === 'ai';
    const announceKey = section === 'ai' ? 'textAi' : section === 'explain' ? 'textExplain' : section === 'creator' ? 'textCreator' : section === 'prompticraft' ? 'textPrompticraft' : 'textApp';
    announce(announcer?.dataset[announceKey]);
    catalog.scrollTop = 0;
    if (!showingPanel) render({{ reorder: true }});
  }}
  // Le voci del feed Repo firmato entrano nella sezione AI a runtime (0.30.1, `ai-repo.js`): schede, righe
  // e modelli di dettaglio con `data-section="ai"` e `data-kind="repo"`. Un repo che è già una voce AI
  // (stesso `https://github.com/<owner>/<repo>`, senza distinguere maiuscole) non entra: resta la voce AI.
  window.__aiFeedAdd = function(feed) {{
    const grid = catalog.querySelector('[data-catalog-grid]');
    const rows = table.querySelector('[data-catalog-rows]');
    for (const item of feed.items) {{
      if (document.querySelector(`[data-app="${{CSS.escape(item.id)}}"]`)) continue;
      grid.append(item.cell); rows.append(item.row); document.body.append(item.template);
      groups[0].elements.push(item.cell); groups[1].elements.push(item.row);
      index.set(item.id, index.size); searchById.set(item.id, item.search);
    }}
    const ensureOption = (select, options, value, label) => {{
      let found = options.find(option => option.value === value);
      if (!found) {{
        found = new Option(label, value); found.dataset.sections = 'ai'; options.push(found);
      }} else {{
        const parts = new Set((found.dataset.sections || '').split(' ').filter(Boolean));
        parts.add('ai'); found.dataset.sections = [...parts].join(' ');
      }}
      if (section === 'ai' && ![...select.options].includes(found)) {{
        // Aggiungere un'opzione non deve mai cambiare il filtro attivo: l'append sposta la selezione in alcuni casi.
        const current = select.value;
        select.append(found);
        if (select.value !== current) select.value = current;
      }}
    }};
    for (const [value, label] of feed.categories) ensureOption(category, allCategories, value, label);
    for (const [value, label] of feed.languages) ensureOption(languageAi, allLanguages, value, label);
    for (const [value, label] of feed.licenses) ensureOption(licenseAi, allLicenses, value, label);
    render({{ reorder: true }});
  }};
"""


def reindirizzamento(lingua):
    """La vecchia scheda Repo sul web non c'è più (0.30.1): chi la apre o l'ha salvata arriva al launcher, senza errori."""
    if lingua == "it":
        titolo, testo = "Repo · Sh*ftAnything", "La scheda Repo è entrata nella sezione AI dell'app. Torna al launcher."
    else:
        titolo, testo = "Repo · Sh*ftAnything", "The Repo tab has moved into the app's AI section. Back to the launcher."
    return f'''<!DOCTYPE html>
<html lang="{lingua}">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <meta http-equiv="refresh" content="0; url=index.html">
  <link rel="canonical" href="index.html">
  <title>{titolo}</title>
</head>
<body>
  <p>{testo} <a href="index.html">Sh*ftAnything</a></p>
</body>
</html>
'''


def main(argv):
    app, ai, programmi = carica()
    vecchi = []
    for lingua in ("it", "en"):
        percorso = FRONTEND / f"{lingua}.html"
        pagina = dettagli_a_parte.leggi(percorso)
        nuova = apply(pagina, lingua, app, ai, programmi)
        if nuova != pagina:
            vecchi.append(percorso.name)
            if "--check" not in argv:
                dettagli_a_parte.scrivi(percorso, nuova)
    for lingua in ("it", "en"):
        percorso = ROOT / "apps" / "artcraft-launcher-web" / f"repo-{lingua}.html"
        nuova = reindirizzamento(lingua)
        if not percorso.exists() or percorso.read_text(encoding="utf-8") != nuova:
            vecchi.append(percorso.name)
            if "--check" not in argv:
                percorso.write_text(nuova, encoding="utf-8")
    percorso = FRONTEND / "design.css"
    css = percorso.read_text(encoding="utf-8")
    css_nuovo = applica_token_design(css)
    if css_nuovo != css:
        vecchi.append(percorso.name)
        if "--check" not in argv:
            percorso.write_text(css_nuovo, encoding="utf-8")
    percorso = FRONTEND / "catalog.js"
    script = percorso.read_text(encoding="utf-8")
    nuovo = patch_catalog_js(script)
    if nuovo != script:
        vecchi.append(percorso.name)
        if "--check" not in argv:
            percorso.write_text(nuovo, encoding="utf-8")
    if "--check" not in argv:
        (FRONTEND / "index.html").write_text((FRONTEND / "it.html").read_text(encoding="utf-8"), encoding="utf-8")
    print(json.dumps({"stale" if "--check" in argv else "rewritten": vecchi}))
    return 1 if vecchi and "--check" in argv else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
