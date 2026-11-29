"""Porta le voci AI (#115, `crates/core/ai.json`) nel generatore delle pagine di Regia (Doop), senza disegnare niente di nuovo.

`export_tauri_proof.py` la usa così: le voci AI diventano app nella forma `{id, name, author, level, category, description,
license, repo, stars, release, agent, ...}` che Doop già disegna (card, riga di tabella, modello di dettaglio, rail, filtri),
con `data-section="ai"` per distinguerle. Qui c'è solo la traduzione dei dati e qualche parola diversa (IT ed EN): il
codice HTML delle schede resta quello di Doop. Il testo di terzi non entra: solo fatti (nome, autore, numeri, licenza) e i testi nostri.

Le funzioni sono pure e provate con test: `python3 -m unittest tools/tests/test_ai_scheda.py`.
"""

import json
import re
from html import escape
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
AI = ROOT / "crates" / "core" / "ai.json"
PROGRAMMI = ROOT / "crates" / "core" / "ai-programmi.json"
CATEGORIE = ROOT / "crates" / "core" / "ai-categorie.json"

SEZIONE = "ai"
GRUPPO = (("Funzione o abilità", "By function or skill"), "ai-")
TIPO = {  # etichette del tipo di voce (delivery e «controllo» di Doop mostrano questo)
    "mcp": ("Server MCP", "MCP server"),
    "skill": ("Skill", "Skill"),
    "repo": ("Progetto", "Project"),
}
ETICHETTE = {
    "ai_strumento": ("Strumento AI", "AI tool"),
    "ai_in_arrivo": ("Installa · in arrivo", "Install · coming soon"),
    "ai_in_arrivo_nota": ("L'installazione arriva in una prossima versione.", "Installation arrives in a later version."),
    "ai_compatibile": ("Compatibile con", "Works with"),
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
}


def carica():
    """Voci, programmi e categorie; un errore qui ferma la generazione (mai una sezione vuota in silenzio)."""
    return json.loads(AI.read_text(encoding="utf-8")), json.loads(PROGRAMMI.read_text(encoding="utf-8")), json.loads(CATEGORIE.read_text(encoding="utf-8"))


def lingua_indice(lingua):
    return 1 if lingua == "en" else 0


def licenza(voce, lingua):
    spdx = voce["license"]["spdx"]
    return spdx if spdx else ETICHETTE["ai_nessuna_licenza"][lingua_indice(lingua)]


def come_app(voce, lingua, programmi):
    """La voce nella forma di app di Doop, per una lingua (la licenza «non dichiarata» ha un testo per lingua)."""
    nomi = {programma["id"]: programma["name"] for programma in programmi["programs"]}
    return {
        "id": voce["id"],
        "name": voce["name"],
        "author": voce["author"],
        "level": voce["level"],
        "delivery": "ai_strumento",
        "category": voce["category"],
        "description": {"it": voce["text"]["beginner"]["it"], "en": voce["text"]["beginner"]["en"]},
        "alternatives": [nomi[voce_programma["program"]] for voce_programma in voce["compatible"]],
        "license": licenza(voce, lingua),
        "repo": voce["repo"],
        "website": voce["repo"],
        "logo": "",
        "screenshots": [],
        "license_url": voce["repo"],
        "media_source": None,
        "agent": {"kind": "ai_tipo_" + voce["kind"], "source": voce["repo"]},
        "release": {"date": voce["last_commit"], "version": None, "source": voce["repo"], "packages": []},
        "stars": voce["stars"],
        "platform_support": {},
        "distribution": [],
        "_ai": voce,
    }


def etichette(design):
    """Aggiunge a `design.LABELS` le parole nuove e le categorie AI a `design.CATEGORIES`/`CATEGORY_GROUPS`."""
    for chiave, (it, en) in ETICHETTE.items():
        design.LABELS[chiave] = (it, en)
    for tipo, (it, en) in TIPO.items():
        design.LABELS["ai_tipo_" + tipo] = (it, en)


def categorie(design, categorie_ai):
    chiavi = []
    for categoria in categorie_ai["categories"]:
        design.CATEGORIES[categoria["id"]] = (categoria["name"]["it"], categoria["name"]["en"])
        chiavi.append(categoria["id"])
    design.CATEGORY_GROUPS = (*design.CATEGORY_GROUPS, (GRUPPO[0], tuple(chiavi)))


def pulsante_in_arrivo(lingua, app):
    """Il tasto Installa delle voci AI: presente, disattivato, con «in arrivo». Non ha `data-native-app`: il ciclo di
    `native.js` che riscrive ogni secondo i tasti delle app non lo tocca e non può mostrare «Download non disponibile»."""
    testo = ETICHETTE["ai_in_arrivo"][lingua_indice(lingua)]
    nota = ETICHETTE["ai_in_arrivo_nota"][lingua_indice(lingua)]
    return (
        f'<button class="btn" type="button" data-ai-install="{escape(app["id"])}" disabled '
        f'aria-label="{escape(testo)}" title="{escape(nota)}">{escape(testo)}</button>'
    )


def badge_licenza(lingua, voce):
    """Una riga in più nei badge della card: copyleft (da segnalare) o licenza non dichiarata."""
    spdx = voce["license"]["spdx"]
    if voce["copyleft"]:
        return f'<span class="bdg" data-ai-license="copyleft" title="{escape(ETICHETTE["ai_copyleft"][lingua_indice(lingua)])}">{escape(ETICHETTE["ai_copyleft"][lingua_indice(lingua)])} · {escape(spdx)}</span>'
    if not voce["license"]["declared"]:
        return f'<span class="bdg" data-ai-license="undeclared">{escape(ETICHETTE["ai_nessuna_licenza"][lingua_indice(lingua)])}</span>'
    return ""


def applica(design, ai, lingua, programmi):
    """Collega il generatore alle voci AI per questa lingua: dopo la chiamata `design.listing` le disegna con i suoi componenti."""
    voci = {voce["id"]: voce for voce in ai["entries"]}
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
        return pulsante_in_arrivo(lang, app) if e_ai(app) else originali["action"](lang, app)

    def scheda(lang, app, **extra):
        html = originali["card"](lang, app, **extra)
        if not e_ai(app):
            return html
        voce = voci[app["id"]]
        i = lingua_indice(lang)
        html = html.replace(design.local(lang, "alternatives"), ETICHETTE["ai_compatibile"][i], 1)
        html = html.replace(design.local(lang, "last_updated"), ETICHETTE["ai_ultimo_commit"][i], 1)
        html = html.replace(design.local(lang, "package_size"), ETICHETTE["ai_licenza"][i], 1)
        html = re.sub(
            r'(<div class="">' + re.escape(ETICHETTE["ai_licenza"][i]) + r"</div><div>)[^<]*(</div>)",
            lambda m: m[1] + escape(licenza(voce, lang)) + m[2], html, count=1,
        )
        extra_badge = badge_licenza(lang, voce)
        if extra_badge:
            html = re.sub(r'(<div class="badges"[^>]*>.*?)(</div>)', lambda m: m[1] + extra_badge + m[2], html, count=1, flags=re.S)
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
