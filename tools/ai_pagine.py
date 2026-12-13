"""Le parole e i pezzi di pagina della sezione AI (#115), agganciati al generatore delle pagine di Regia (Doop) senza disegnare niente di nuovo.

`ai_scheda.come_app` porta una voce nella forma di app che Doop già disegna; qui si dice a Doop cosa scrivere di diverso per le voci AI:
`data-section="ai"` e i programmi sugli attributi, il tasto Installa (attivo per le voci con installazione verificata in `ai-install.json`,
«in arrivo» per le altre, #211), le parole della scheda (Funziona con, Ultimo commit, Licenza) e il testo da esperto nel dettaglio.
Il codice HTML delle schede resta quello di Doop. Il testo di terzi non entra: solo fatti (nome, autore, numeri, licenza) e i nostri testi.
"""

import json
import re
from html import escape

import ai_scheda
from ai_scheda import ROOT, licenza

SEZIONE = "ai"
INSTALL = ROOT / "crates/core/ai-install.json"
GRUPPO = (("Funzione o abilità", "By function or skill"), "ai-")
TIPO = {  # etichette del tipo di voce (il «controllo» di Doop mostra questo): ai_<tipo>, come `ai_scheda.come_app`
    "mcp": ("Server MCP", "MCP server"),
    "skill": ("Skill", "Skill"),
    "repo": ("Progetto", "Project"),
}
ETICHETTE = {
    "spiegazioni_intermedio": ("Intermedio", "Intermediate"),
    "ai": ("Strumento AI", "AI tool"),
    "ai_installa": ("Installa", "Install"),
    "ai_in_arrivo": ("Installa · in arrivo", "Install · coming soon"),
    "ai_in_arrivo_nota": ("L'installazione arriva in una prossima versione.", "Installation arrives in a later version."),
    "ai_compatibile": ("Funziona con", "Works with"),
    "ai_compatibile_nota": (
        "Secondo la documentazione del programma, non provato con questa voce.",
        "According to the program's documentation, not tested with this entry.",
    ),
    "ai_ultimo_commit": ("Ultimo commit", "Last commit"),
    "ai_licenza": ("Licenza", "License"),
    "ai_esperto": ("Per chi ha esperienza", "For experienced users"),
    "ai_tipo": ("Tipo", "Type"),
    "ai_nessuna_licenza": ("Nessuna licenza dichiarata", "No license declared"),
    "ai_copyleft": ("Copyleft", "Copyleft"),
    "ai_senza_filtri": ("Senza filtri", "Unfiltered"),
    "ai_senza_filtri_nota": ("Senza i filtri di rifiuto del modello: risponde anche dove altri rifiutano. Uso a tuo rischio e nel rispetto della legge.",
                             "Without the model's refusal filters: it answers where others refuse. Use at your own risk and within the law."),
}
LIVELLO = {"base": ("Principiante", "Beginner"), "intermedio": ETICHETTE["spiegazioni_intermedio"], "avanz": ("Esperto", "Expert")}  # il livello della voce (etichetta e filtro)




def lingua_indice(lingua):
    return 1 if lingua == "en" else 0


def riquadro_spiegazione(voce, lingua):
    """Il riquadro che sta al posto dell'anteprima (DESIGN 03): non è un bottone, il testo si legge. Porta tutti e tre i testi:
    il selettore «Spiegazioni» della pagina sceglie quale si vede, per tutte le schede insieme."""
    principiante, intermedio, esperto = (escape(voce["text"][livello][lingua]) for livello in ("beginner", "intermediate", "expert"))
    return (
        f'<div class="preview-shot ai-explain" data-ai-explain data-beginner="{principiante}" data-intermediate="{intermedio}" data-expert="{esperto}">'
        f"<p>{principiante}</p></div>"
    )


def badge_livello(voce, lingua):
    parola = LIVELLO[voce["level"]][lingua_indice(lingua)]
    return f'<span class="bdg" data-ai-level="{escape(voce["level"])}">{escape(parola)}</span>'


def etichette(design):
    """Aggiunge a `design.LABELS` le parole nuove e le categorie AI a `design.CATEGORIES`/`CATEGORY_GROUPS`."""
    for chiave, (it, en) in ETICHETTE.items():
        design.LABELS[chiave] = (it, en)
    for tipo, (it, en) in TIPO.items():
        design.LABELS["ai_" + tipo] = (it, en)


def categorie(design, categorie_ai):
    chiavi = []
    for categoria in categorie_ai["categories"]:
        design.CATEGORIES[categoria["id"]] = (categoria["name"]["it"], categoria["name"]["en"])
        chiavi.append(categoria["id"])
    design.CATEGORY_GROUPS = (*design.CATEGORY_GROUPS, (GRUPPO[0], tuple(chiavi)))


def pulsante_in_arrivo(lingua, app):
    """Il tasto Installa delle voci AI senza installazione verificata: presente, disattivato, con «in arrivo». Non ha `data-native-app`:
    il ciclo di `native.js` che riscrive ogni secondo i tasti delle app non lo tocca e non può mostrare «Download non disponibile»."""
    testo = ETICHETTE["ai_in_arrivo"][lingua_indice(lingua)]
    nota = ETICHETTE["ai_in_arrivo_nota"][lingua_indice(lingua)]
    return (
        f'<button class="btn" type="button" data-ai-install="{escape(app["id"])}" disabled '
        f'aria-label="{escape(testo)}" title="{escape(nota)}">{escape(testo)}</button>'
    )


def pulsante_installa(lingua, app, kind):
    """Il tasto Installa di una voce con installazione verificata (#211): attivo, apre la finestra «dove installare» (`ai-install.js`).
    Come quello spento non ha `data-native-app`: il ciclo dei tasti delle app di `native.js` non lo tocca."""
    testo = ETICHETTE["ai_installa"][lingua_indice(lingua)]
    return (
        f'<button class="btn" type="button" data-ai-install="{escape(app["id"])}" data-ai-kind="{escape(kind)}" '
        f'data-ai-name="{escape(app["name"])}" aria-label="{escape(testo)} · {escape(app["name"])}">{escape(testo)}</button>'
    )


def badge_senza_filtri(lingua, voce):
    """Il badge delle voci senza filtri di rifiuto (0.30): entrano nel catalogo, ma si segnalano."""
    if not voce.get("senza_filtri"):
        return ""
    i = lingua_indice(lingua)
    nota = escape(ETICHETTE["ai_senza_filtri_nota"][i])
    # La nota sta nel testo (nascosto alla vista, letto da chi usa uno screen reader) e nel title (per il mouse): un span non si raggiunge con la tastiera.
    return f'<span class="bdg warn" data-ai-unfiltered="true" title="{nota}">{escape(ETICHETTE["ai_senza_filtri"][i])}<span class="sr-only"> · {nota}</span></span>'


def aggiungi_badge(html, voce, lingua):
    """Mette i badge di AI nella riga della card (alta 19 px, senza andare a capo: il resto si taglia). «Senza filtri» va per primo,
    perché è quello che l'utente deve vedere: non può finire tagliato dietro livello e licenza."""
    prima = badge_senza_filtri(lingua, voce)
    dopo = badge_livello(voce, lingua) + badge_licenza(lingua, voce)
    return re.sub(r'(<div class="badges"[^>]*>)(.*?)(</div>)', lambda m: m[1] + prima + m[2] + dopo + m[3], html, count=1, flags=re.S)


def badge_licenza(lingua, voce):
    """Una riga in più nei badge della card: copyleft (da segnalare) o licenza non dichiarata."""
    spdx = voce["license"]["spdx"]
    if voce["copyleft"]:
        return f'<span class="bdg" data-ai-license="copyleft" title="{escape(ETICHETTE["ai_copyleft"][lingua_indice(lingua)])}">{escape(ETICHETTE["ai_copyleft"][lingua_indice(lingua)])} · {escape(spdx)}</span>'
    if not voce["license"]["declared"]:
        return f'<span class="bdg" data-ai-license="undeclared">{escape(ETICHETTE["ai_nessuna_licenza"][lingua_indice(lingua)])}</span>'
    return ""


def applica(design, ai, lingua, programmi):
    """Collega il generatore alle voci AI per questa lingua: dopo la chiamata `design.listing` le disegna con i suoi componenti.
    Il tasto Installa è attivo solo per le voci di `ai-install.json` (installazione verificata, #211); le altre restano «in arrivo»."""
    voci = {voce["id"]: voce for voce in ai["entries"]}
    installabili = {voce["id"] for voce in json.loads(INSTALL.read_text(encoding="utf-8"))["entries"]}
    originali = {nome: getattr(design, nome) for nome in ("action", "app_attributes", "card", "detail_content")}

    def e_ai(app):
        return app["id"] in voci

    def attributi(app):
        base = originali["app_attributes"](app)
        if not e_ai(app):
            return base
        voce = voci[app["id"]]
        programmi_voce = " ".join(sorted(p["program"] for p in voce["compatible"]))
        return f'{base} data-section="{SEZIONE}" data-programs="{escape(programmi_voce)}" data-kind="{escape(voce["kind"])}"'

    def azione(lang, app):
        if not e_ai(app):
            return originali["action"](lang, app)
        if app["id"] in installabili:
            return pulsante_installa(lang, app, voci[app["id"]]["kind"])
        return pulsante_in_arrivo(lang, app)

    def scheda(lang, app, **extra):
        html = originali["card"](lang, app, **extra)
        if not e_ai(app):
            return html
        voce = voci[app["id"]]
        i = lingua_indice(lang)
        html = html.replace(design.local(lang, "alternatives"), ETICHETTE["ai_compatibile"][i], 1)
        # the reserve of the detail page («not tested with this entry») is also on the card, as the tooltip of the line
        html = html.replace('<div class="c-alt">', f'<div class="c-alt" title="{escape(ETICHETTE["ai_compatibile_nota"][i])}">', 1)
        html = html.replace(design.local(lang, "last_updated"), ETICHETTE["ai_ultimo_commit"][i], 1)
        html = html.replace(design.local(lang, "package_size"), ETICHETTE["ai_licenza"][i], 1)
        html = re.sub(
            r'(<div class="">' + re.escape(ETICHETTE["ai_licenza"][i]) + r"</div><div>)[^<]*(</div>)",
            lambda m: m[1] + escape(licenza(voce, lang)) + m[2], html, count=1,
        )
        # il riquadro di spiegazione al posto dell'anteprima, e sotto il nome il tipo e la funzione (il testo sta nel riquadro)
        html, sostituiti = re.subn(r'<button class="preview-shot[^"]*"[^>]*>(?:<img\b[^>]*>)?</button>', lambda _: riquadro_spiegazione(voce, lang), html, count=1)
        assert sostituiti == 1, "la scheda di Doop non ha più il riquadro dell'anteprima"
        funzione = design.CATEGORIES[voce["category"]][i]
        tipo = design.LABELS["ai_" + voce["kind"]][i]
        html, sostituiti = re.subn(r'(<div class="c-tag">)[^<]*(</div>)', lambda m: m[1] + escape(f"{tipo} · {funzione}") + m[2], html, count=1)
        assert sostituiti == 1, "la scheda di Doop non ha più la riga sotto il nome"
        html = aggiungi_badge(html, voce, lang)
        return html

    def dettaglio(lang, app, **extra):
        html = originali["detail_content"](lang, app, **extra)
        if not e_ai(app):
            return html
        voce = voci[app["id"]]
        i = lingua_indice(lang)
        html = html.replace(f'<div class="h">{design.local(lang, "agent")}</div>', f'<div class="h">{ETICHETTE["ai_tipo"][i]}</div>', 1)
        html = html.replace(f'<div class="h">{design.local(lang, "alternatives")}</div>', f'<div class="h">{ETICHETTE["ai_compatibile"][i]}</div>', 1)
        for chiave in ("release_version", "package_size"):  # un progetto di codice non ha versione né pacchetto da scaricare
            html = re.sub(r'<div><div class="h">' + re.escape(design.local(lang, chiave)) + r"</div><div>[^<]*</div></div>", "", html, count=1)
        html = html.replace(f'<div class="h">{design.local(lang, "last_updated")}</div>', f'<div class="h">{ETICHETTE["ai_ultimo_commit"][i]}</div>', 1)
        html = html.replace(design.local(lang, "site") + "</a>", design.local(lang, "repo") + "</a>", 1)
        nota = f'<div class="dim">{escape(ETICHETTE["ai_compatibile_nota"][i])}</div>' if voce["compatible"] else ""
        if voce["compatible"]:
            html = html.replace(escape(", ".join(app["alternatives"])) + "</div></div>", escape(", ".join(app["alternatives"])) + "</div>" + nota + "</div>", 1)
        esperto = (
            f'<div class="card"><div class="h">{ETICHETTE["ai_esperto"][i]}</div><div>{escape(voce["text"]["expert"][lang])}</div></div>'
        )
        extra_badge = badge_licenza(lang, voce)
        if extra_badge:
            esperto += f'<div class="card"><div>{extra_badge}</div></div>'
        marcatore = '<div class="deets">\n'
        assert marcatore in html, "il dettaglio di Doop non ha più il blocco «deets»"
        return html.replace(marcatore, marcatore + "    " + esperto + "\n", 1)

    design.action, design.app_attributes, design.card, design.detail_content = azione, attributi, scheda, dettaglio
    return voci
