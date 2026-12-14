"""Markup shared by the Italian and English desktop and browser pages."""

import json
from html import escape

from catalogo_remoto import PUBLIC_KEY


def repo_public_key():
    return "".join(line for line in PUBLIC_KEY.read_text(encoding="ascii").splitlines() if not line.startswith("-----"))

TEXT = {
    "Search repositories": "Cerca repository",
    "Category": "Categoria",
    "Language": "Linguaggio",
    "License": "Licenza",
    "Minimum stars": "Minimo di stelle",
    "Updated": "Aggiornamento",
    "Any": "Qualsiasi",
    "Last 30 days": "Ultimi 30 giorni",
    "Last 180 days": "Ultimi 180 giorni",
    "Last year": "Ultimo anno",
    "Reset filters": "Azzera filtri",
    "Loading repositories…": "Caricamento dei repository…",
    "Repository catalog unavailable.": "Catalogo dei repository non disponibile.",
    "Retry": "Riprova",
    "The repository catalog is empty.": "Il catalogo dei repository è vuoto.",
    "No repositories match your filters.": "Nessun repository corrisponde ai filtri.",
    "Repositories: {first}–{last} of {total}": "Repository: {first}–{last} di {total}",
    "Previous page": "Pagina precedente",
    "Next page": "Pagina successiva",
    "Pages": "Pagine",
    "Who it is for": "Per chi è",
    "Free": "Gratuito",
    "No installable package is available in the catalog.": "Nel catalogo non è disponibile alcun pacchetto installabile.",
    "Open repository": "Apri repository",
    "The repository could not be opened.": "Impossibile aprire il repository.",
}


# Riserva per le categorie Repo che nessuna app usa ancora (#680): la #695
# porta da remoto `giochi`, `casa` ed `eventi`. Il nome della sezione App
# vince sempre su questa riserva (vedi `pannello_repo` sotto).
CATEGORIE_RISERVA = {
    "giochi": {"it": "Giochi", "en": "Games"},
    "casa": {"it": "Casa intelligente", "en": "Smart home"},
    "eventi": {"it": "Eventi", "en": "Events"},
}


def pannello_repo(language, categories, *, hidden=True):
    def tl(english):
        return escape(TEXT[english] if language == "it" else english, quote=True)

    def select(key, label, options=()):
        choices = "".join(f'<option value="{value}">{tl(text)}</option>' for value, text in options)
        return (f'<label>{tl(label)}<select name="{key}"><option value="">{tl("Any")}</option>'
                f'{choices}</select></label>')

    data = " ".join(
        f'data-{key}="{tl(label)}"' for key, label in {
            "loading": "Loading repositories…",
            "error": "Repository catalog unavailable.",
            "empty": "The repository catalog is empty.",
            "no-matches": "No repositories match your filters.",
            "count": "Repositories: {first}–{last} of {total}",
            "audience": "Who it is for",
            "free": "Free",
            "reason": "No installable package is available in the catalog.",
            "open": "Open repository",
            "open-error": "The repository could not be opened.",
        }.items()
    )
    visibility = ' hidden' if hidden else ''
    unite = {chiave: nomi[language] for chiave, nomi in CATEGORIE_RISERVA.items()}
    unite.update(categories or {})
    category_labels = escape(json.dumps(unite, ensure_ascii=False), quote=True)
    public_key = escape(repo_public_key(), quote=True)
    return (
        f'<main class="main repo-panel" data-repo-panel{visibility} aria-labelledby="repo-title" data-repo-key="{public_key}" data-category-labels="{category_labels}" {data}>'
        '<div class="mhead"><h1 id="repo-title" class="h">Repo</h1></div>'
        '<form class="catalog-filters">'
        f'<label>{tl("Search repositories")}<input class="inp" type="search" name="query"></label>'
        + select("category", "Category") + select("language", "Language") + select("license", "License")
        + '<label>' + tl("Minimum stars") + '<input class="inp" type="number" name="stars" min="0"></label>'
        + select("days", "Updated", ((30, "Last 30 days"), (180, "Last 180 days"), (365, "Last year")))
        + f'<button type="reset" class="btn">{tl("Reset filters")}</button></form>'
        f'<p role="status" data-repo-status tabindex="-1">{tl("Loading repositories…")}</p>'
        f'<button type="button" class="btn" data-repo-retry hidden>{tl("Retry")}</button>'
        f'<nav aria-label="{tl("Pages")}" data-repo-pages hidden>'
        f'<button type="button" class="btn" data-repo-back>{tl("Previous page")}</button>'
        f'<button type="button" class="btn" data-repo-next>{tl("Next page")}</button>'
        '</nav><ul class="repo-results" data-repo-results></ul></main>'
    )


def pagina_repo(language, categories):
    other = "it" if language == "en" else "en"
    return f'''<!DOCTYPE html>
<html lang="{language}">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Repo · Sh*ftAnything</title>
  <link rel="stylesheet" href="design.css">
  <link rel="stylesheet" href="proof.css">
  <script type="module" src="repo.js"></script>
</head>
<body>
  <div class="app" data-section="repo">
    <header class="top">
      <a class="btn" href="index.html">App</a>
      <a class="btn" href="repo-{other}.html" hreflang="{other}" lang="{other}">{"Italiano" if other == "it" else "English"}</a>
    </header>
    {pannello_repo(language, categories, hidden=False)}
  </div>
</body>
</html>
'''
