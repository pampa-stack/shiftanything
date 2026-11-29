"""Le sezioni App · AI (· Creator, nascosta) nelle pagine Tauri (#115), con i componenti che ci sono.

Doop disegna le schede (anche quelle AI, vedi `ai_scheda.py`); qui si aggiunge solo ciò che serve a separarle:
- il selettore di sezione, un `.seg` come quello delle schede, con i pulsanti App e AI (Creator c'è nell'elenco `SEZIONI`
  con `visible = False`: per accenderla basta un cambio e un test, ma nelle pagine non c'è);
- `data-sections` su ogni opzione dei filtri e su ogni voce della barra laterale, `data-only-section` sugli elementi che
  esistono solo in una sezione (schede Le mie app, SH*FTER, Trova app e Kit nella sezione App; i filtri per stelle e per
  programma nella sezione AI);
- i due filtri nuovi (stelle, compatibile con), con lo stesso `<label><select data-filter>` degli altri.

L'ordine delle schede e le schede della sezione App restano quelle di Doop e di `curated.json`.

    python3 tools/sezioni_tauri.py            # riscrive it.html, en.html, index.html e catalog.js
    python3 tools/sezioni_tauri.py --check    # fallisce se una pagina non è aggiornata
"""

import json
import re
import sys
from html import escape
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FRONTEND = ROOT / "apps" / "shiftanything-tauri-proof" / "frontend"
CURATED = ROOT / "crates" / "core" / "curated.json"
AI = ROOT / "crates" / "core" / "ai.json"
PROGRAMMI = ROOT / "crates" / "core" / "ai-programmi.json"

# (id, nome per lingua, visibile): Creator è nominata e spenta.
SEZIONI = (
    ("app", {"it": "App", "en": "App"}, True),
    ("ai", {"it": "AI", "en": "AI"}, True),
    ("creator", {"it": "Creator", "en": "Creator"}, False),
)
TESTI = {
    "sezioni": {"it": "Sezioni", "en": "Sections"},
    "stelle": {"it": "Stelle minime", "en": "Minimum stars"},
    "stelle_qualsiasi": {"it": "Qualsiasi", "en": "Any"},
    "programma": {"it": "Compatibile con", "en": "Works with"},
    "programma_tutti": {"it": "Tutti i programmi", "en": "All programs"},
    "cerca_ai": {"it": "Cerca strumenti, skill o server MCP…", "en": "Find tools, skills or MCP servers…"},
    "titolo_ai": {"it": "Tutte le voci", "en": "All entries"},
    "preferiti_ai": {"it": "Salva una voce con il cuore per ritrovarla qui.", "en": "Save an entry with the heart to find it here."},
    "nessuna_ai": {"it": "Nessuna voce corrisponde ai filtri.", "en": "No entries match your filters."},
    "unita_ai": {"it": "voci", "en": "entries"},
    "ultimo_commit": {"it": "Ultimo commit", "en": "Last commit"},
    "annuncio_app": {"it": "Sezione App", "en": "Apps section"},
    "annuncio_ai": {"it": "Sezione AI", "en": "AI section"},
}
SOGLIE = (5000, 10000, 50000, 100000)
MARCA = "data-section-nav"


def t(chiave, lingua):
    return TESTI[chiave][lingua]


def carica():
    app = json.loads(CURATED.read_text(encoding="utf-8"))
    ai = json.loads(AI.read_text(encoding="utf-8"))
    programmi = json.loads(PROGRAMMI.read_text(encoding="utf-8"))
    return app, ai, programmi


def selettore(lingua):
    pulsanti = []
    for identificativo, nomi, visibile in SEZIONI:
        if not visibile:
            continue
        attivo = identificativo == "app"
        pulsanti.append(
            f'<button type="button" class="{"on" if attivo else ""}" data-section-tab="{identificativo}" '
            f'aria-pressed="{str(attivo).lower()}">{escape(nomi[lingua])}</button>'
        )
    return f'<div class="seg" role="group" aria-label="{escape(t("sezioni", lingua))}" {MARCA}>{"".join(pulsanti)}</div>'


def filtri_nuovi(lingua, programmi):
    stelle = "".join(
        f'<option value="{soglia}">{soglia // 1000}k+</option>' for soglia in SOGLIE
    )
    opzioni_programmi = "".join(
        f'<option value="{escape(p["id"])}">{escape(p["name"])}</option>' for p in programmi["programs"]
    )
    return (
        f'<label data-only-section="ai" hidden {MARCA}>{escape(t("stelle", lingua))}<select data-filter="stars_min">'
        f'<option value="">{escape(t("stelle_qualsiasi", lingua))}</option>{stelle}</select></label>'
        f'<label data-only-section="ai" hidden {MARCA}>{escape(t("programma", lingua))}<select data-filter="program">'
        f'<option value="">{escape(t("programma_tutti", lingua))}</option>{opzioni_programmi}</select></label>'
    )


def sezioni_di(valore, in_app, in_ai):
    """`app`, `ai` o `app ai`: in quali sezioni compare un autore o una categoria."""
    parti = [nome for nome, presente in (("app", valore in in_app), ("ai", valore in in_ai)) if presente]
    return " ".join(parti)


def pulisci(pagina):
    """Toglie quello che una passata precedente ha messo, così `apply` si può ripetere."""
    pagina = re.sub(rf'<div class="seg"[^>]*{MARCA}>.*?</div>', "", pagina, flags=re.S)
    pagina = re.sub(rf"<label[^>]*{MARCA}>.*?</label>", "", pagina, flags=re.S)
    pagina = re.sub(rf'<div class="sr-only"[^>]*{MARCA}></div>', "", pagina)
    pagina = re.sub(r' data-sections="[^"]*"', "", pagina)
    pagina = re.sub(r' data-only-section="[^"]*"( hidden)?', "", pagina)
    pagina = re.sub(r' data-ai-label="[^"]*"', "", pagina)
    pagina = re.sub(r' data-ai-all="[^"]*"', "", pagina)
    pagina = re.sub(r' data-ai-text="[^"]*"', "", pagina)
    pagina = re.sub(r' data-ai-(?:latest|unit|empty|empty-favorites)="[^"]*"', "", pagina)
    return pagina


def apply(pagina, lingua, app, ai, programmi):
    """La pagina con le sezioni. `app` = schede di curated.json, `ai` = file ai.json, `programmi` = ai-programmi.json."""
    pagina = pulisci(pagina)
    autori_app = {voce["author"] for voce in app}
    autori_ai = {voce["author"] for voce in ai["entries"]}
    categorie_app = {voce["category"] for voce in app}
    categorie_ai = {voce["category"] for voce in ai["entries"]}

    # 1. il selettore di sezione, nell'intestazione dopo il nome (non nella barra: più script contano i `.seg` della barra)
    fine_marchio = '</span></div>\n<div class="header-actions">'
    assert pagina.count(fine_marchio) == 1, "l'intestazione di Doop è cambiata"
    pagina = pagina.replace(fine_marchio, "</span>" + selettore(lingua) + '</div>\n<div class="header-actions">', 1)

    # 2. schede che esistono solo nella sezione App (Le mie app, SH*FTER, Trova app, Kit, Aggiornamenti)
    for vecchio in (
        r'(<span class="" data-view="manage")',
        r'(<button type="button" class="shifter-tab [^"]*" data-view="shifter")',
        r'(<button type="button" class="find_apps-tab [^"]*" data-view="find_apps")',
        r'(<button type="button" class="kits-tab [^"]*" data-view="kits")',
        r'(<button class="btn" data-view="manage">)',
    ):
        pagina, trovati = re.subn(vecchio, lambda m: m[1].replace("data-view=", 'data-only-section="app" data-view=', 1) if "<span" in m[1] or "<button" in m[1] else m[1], pagina, count=1)
        assert trovati == 1, f"manca l'elemento {vecchio}"

    # 3. opzioni dei filtri autore e categoria, voci della barra laterale
    def opzione_autore(m):
        valore = m[2]
        return f'{m[1]} data-sections="{sezioni_di(valore, autori_app, autori_ai)}"{m[3]}' if valore else m[0]

    blocco = re.search(r'<select data-filter="provider">.*?</select>', pagina, flags=re.S)
    assert blocco, "il filtro autore non c'è"
    nuovo = re.sub(
        r'(<option) value="([^"]*)"((?: selected)?>)',
        lambda m: f'<option value="{m[2]}" data-sections="{sezioni_di(escape_inverso(m[2]), autori_app, autori_ai)}"{m[3]}' if m[2] else m[0],
        blocco[0],
    )
    pagina = pagina.replace(blocco[0], nuovo, 1)

    blocco = re.search(r'<select data-filter="category">.*?</select>', pagina, flags=re.S)
    assert blocco, "il filtro categoria non c'è"
    nuovo = re.sub(
        r'(<option) value="([^"]*)"((?: selected)?>)',
        lambda m: f'<option value="{m[2]}" data-sections="{sezioni_di(m[2], categorie_app, categorie_ai)}"{m[3]}' if m[2] else m[0],
        blocco[0],
    )
    pagina = pagina.replace(blocco[0], nuovo, 1)

    def bottone_categoria(m):
        return f'{m[1]} data-sections="{sezioni_di(m[2], categorie_app, categorie_ai)}"{m[3]}' if m[2] else m[0]

    pagina = re.sub(r'(<button class="cat [^"]*" type="button") data-catalog-category="([^"]*)"((?: [^>]*)?>)', lambda m: f'{m[1]} data-catalog-category="{m[2]}"' + (f' data-sections="{sezioni_di(m[2], categorie_app, categorie_ai)}"' if m[2] else "") + m[3], pagina)

    # 4. i due filtri nuovi, dopo «Ordina per», e il testo di ogni sezione sugli elementi che cambiano
    fine_ordina = re.search(r'<label>[^<]*<select data-filter="sort">.*?</select></label>', pagina, flags=re.S)
    assert fine_ordina, "il filtro di ordinamento non c'è"
    ordina = fine_ordina[0].replace('<select data-filter="sort">', f'<select data-filter="sort" data-ai-latest="{escape(t("ultimo_commit", lingua))}">', 1)
    pagina = pagina.replace(fine_ordina[0], ordina + filtri_nuovi(lingua, programmi), 1)
    pagina = pagina.replace(
        'data-catalog-search placeholder=',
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
    # intestazioni della tabella: il terzo titolo («Controllo con un agente») per le voci AI è il tipo
    pagina = re.sub(
        r'(<div class="table-row table-labels mono"><span>)([^<]*)(</span><span>[^<]*</span><span)(>[^<]*</span>)',
        lambda m: f'{m[1]}{m[2]}{m[3]} data-ai-label="{"Tipo" if lingua == "it" else "Type"}"{m[4]}', pagina, count=1,
    )
    pagina = pagina.replace(
        '<button class="cat on" type="button" data-catalog-category=""',
        f'<button class="cat on" type="button" data-ai-all="{escape(t("titolo_ai", lingua))}" data-catalog-category=""', 1,
    )
    # un annuncio per chi usa uno screen reader
    pagina = pagina.replace(
        '<div class="body">',
        f'<div class="sr-only" role="status" aria-live="polite" data-section-status data-text-app="{escape(t("annuncio_app", lingua))}" '
        f'data-text-ai="{escape(t("annuncio_ai", lingua))}" {MARCA}></div><div class="body">', 1,
    )
    return pagina


def escape_inverso(valore):
    return valore.replace("&amp;", "&").replace("&quot;", '"').replace("&#x27;", "'").replace("&lt;", "<").replace("&gt;", ">")


# ---------------------------------------------------------------- catalog.js

MARCA_JS = "// sezioni App · AI (#115)"


def patch_catalog_js(script):
    """`catalog.js` con la logica di sezione. Si ferma se Doop ha cambiato le righe da toccare (come `native_catalog_script`)."""
    if MARCA_JS in script:
        return script

    def una_volta(testo, vecchio, nuovo):
        assert testo.count(vecchio) == 1, f"catalog.js non ha più una sola volta: {vecchio[:60]}"
        return testo.replace(vecchio, nuovo, 1)

    script = una_volta(script, "  const catalogTitle = title.textContent;", "  let catalogTitle = title.textContent;")
    script = una_volta(script, "  const emptyFilters = empty.textContent;", "  let emptyFilters = empty.textContent;")
    script = una_volta(
        script,
        "  const categories = new Map([...category.options].map(option => [option.value, option.textContent]));",
        SEZIONE_JS + "  const categories = new Map([...category.options].map(option => [option.value, option.textContent]));",
    )
    script = una_volta(
        script,
        "        && (!provider.value || data.provider === provider.value)\n",
        "        && (data.section || 'app') === section\n"
        "        && (!provider.value || data.provider === provider.value)\n"
        "        && (!starsMin.value || Number(data.stars) >= Number(starsMin.value))\n"
        "        && (!program.value || (data.programs || '').split(' ').includes(program.value))\n",
    )
    script = una_volta(
        script,
        "    for (const button of categoryButtons) {\n      const key = button.dataset.catalogCategory;\n",
        "    for (const button of categoryButtons) {\n      const key = button.dataset.catalogCategory;\n"
        "      button.hidden = Boolean(key) && !(button.dataset.sections || '').split(' ').includes(section);\n",
    )
    script = una_volta(
        script,
        "    loadVisibleMedia();\n  }\n\n  function setInstallOnly",
        "    for (const group of document.querySelectorAll('.category-group')) group.hidden = ![...group.querySelectorAll('.cat')].some(button => !button.hidden);\n"
        "    loadVisibleMedia();\n  }\n\n  function setInstallOnly",
    )
    script = una_volta(
        script,
        "  resetFilters.addEventListener('click', () => {\n    search.value = provider.value = category.value = '';",
        "  resetFilters.addEventListener('click', () => {\n    search.value = provider.value = category.value = starsMin.value = program.value = '';",
    )
    script = una_volta(
        script,
        "  catalog.addEventListener('favorites-changed', () => render());",
        "  for (const tab of document.querySelectorAll('[data-section-tab]')) tab.addEventListener('click', () => setSection(tab.dataset.sectionTab));\n"
        "  filterOptions();\n"
        "  starsMin.addEventListener('change', () => render());\n"
        "  program.addEventListener('change', () => render());\n"
        "  catalog.addEventListener('favorites-changed', () => render());",
    )
    return script


SEZIONE_JS = f"""  {MARCA_JS}
  const starsMin = select('stars_min');
  const program = select('program');
  let section = 'app';
  const allProviders = [...provider.options];
  const allCategories = [...category.options];
  const sectionsOf = option => (option.dataset.sections || '').split(' ');
  const headerLabel = table.querySelectorAll('.table-labels span')[2];
  const latestOption = sort.querySelector('option[value="latest"]');
  const counter = count.parentElement;
  const allButton = categoryButtons.find(button => !button.dataset.catalogCategory);
  const sectionText = {{
    app: {{
      title: title.textContent, placeholder: search.placeholder, empty: empty.textContent,
      emptyFavorites: empty.dataset.emptyFavorites, unit: count.nextSibling.textContent,
      label: headerLabel?.textContent, latest: latestOption?.textContent, all: allButton?.firstChild?.textContent,
    }},
    ai: {{
      title: title.dataset.aiText, placeholder: search.dataset.aiText, empty: empty.dataset.aiEmpty,
      emptyFavorites: empty.dataset.aiEmptyFavorites, unit: ' ' + counter.dataset.aiUnit,
      label: headerLabel?.dataset.aiLabel, latest: sort.dataset.aiLatest, all: allButton?.dataset.aiAll,
    }},
  }};
  function filterOptions() {{
    // Authors and categories of the active section only. The browser picks an option by itself when a select is refilled: say «all».
    provider.replaceChildren(...allProviders.filter(option => !option.value || sectionsOf(option).includes(section)));
    category.replaceChildren(...allCategories.filter(option => !option.value || sectionsOf(option).includes(section)));
    provider.selectedIndex = 0;
    category.selectedIndex = 0;
  }}
  function setSection(next) {{
    if (next === section || !sectionText[next]) return;
    if (!detail?.hidden) document.querySelector('[data-close-detail]')?.click();
    section = next;
    const words = sectionText[section];
    favoritesOnly = false;
    installOnly = false;
    search.value = provider.value = category.value = starsMin.value = program.value = '';
    level = initialLevel;
    sort.value = 'featured';
    filterOptions();
    for (const tab of document.querySelectorAll('[data-section-tab]')) {{
      const active = tab.dataset.sectionTab === section;
      tab.classList.toggle('on', active);
      tab.setAttribute('aria-pressed', active);
    }}
    for (const element of document.querySelectorAll('[data-only-section]')) element.hidden = element.dataset.onlySection !== section;
    catalogTitle = words.title;
    search.placeholder = words.placeholder;
    search.setAttribute('aria-label', words.placeholder);
    emptyFilters = words.empty;
    empty.dataset.emptyFavorites = words.emptyFavorites;
    count.nextSibling.textContent = words.unit;
    if (headerLabel && words.label) headerLabel.textContent = words.label;
    if (latestOption && words.latest) latestOption.textContent = words.latest;
    if (allButton?.firstChild && words.all) allButton.firstChild.textContent = words.all;
    installFilter.hidden = section === 'ai';
    for (const group of document.querySelectorAll('.category-group')) group.open = section === 'ai';
    const status = document.querySelector('[data-section-status]');
    if (status) status.textContent = status.dataset[section === 'ai' ? 'textAi' : 'textApp'];
    catalog.scrollTop = 0;
    render({{ reorder: true }});
  }}
"""


def main(argv):
    app, ai, programmi = carica()
    vecchi = []
    for lingua in ("it", "en"):
        percorso = FRONTEND / f"{lingua}.html"
        pagina = percorso.read_text(encoding="utf-8")
        nuova = apply(pagina, lingua, app, ai, programmi)
        if nuova != pagina:
            vecchi.append(percorso.name)
            if "--check" not in argv:
                percorso.write_text(nuova, encoding="utf-8")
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
