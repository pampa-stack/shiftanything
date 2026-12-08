"""I dati di una scheda AI (#115): una voce di `crates/core/ai.json` nella forma di app che il generatore delle pagine di Regia
(Doop) già conosce. Solo dati: le parole nuove, i tasti e le schermate della sezione AI seguono `specs/sezioni-nuove/DESIGN.md`
e arrivano con la seconda PR. Il test `tools/tests/test_ai_scheda.py` prova che ogni voce genera la sua scheda.
"""

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
AI = ROOT / "crates" / "core" / "ai.json"
PROGRAMMI = ROOT / "crates" / "core" / "ai-programmi.json"
CATEGORIE = ROOT / "crates" / "core" / "ai-categorie.json"

NESSUNA_LICENZA = ("Nessuna licenza dichiarata", "No license declared")
# Chiavi che il generatore legge da una app (card, riga di tabella, modello di dettaglio, filtri).
CHIAVI = (
    "id", "name", "author", "level", "delivery", "category", "description", "alternatives", "license", "repo", "website", "logo",
    "screenshots", "license_url", "media_source", "agent", "release", "stars", "platform_support", "distribution",
)


def carica():
    """Voci, programmi e categorie; un errore qui ferma la generazione (mai una sezione vuota in silenzio)."""
    return (json.loads(path.read_text(encoding="utf-8")) for path in (AI, PROGRAMMI, CATEGORIE))


def licenza(voce, lingua):
    spdx = voce["license"]["spdx"]
    return spdx if spdx else NESSUNA_LICENZA[1 if lingua == "en" else 0]


def come_app(voce, lingua, programmi):
    """La voce nella forma di app di Doop, per una lingua (la licenza «non dichiarata» ha un testo per lingua).

    `description` è il testo da principiante (la card ne mostra due righe); il testo da esperto resta nella voce.
    `alternatives` porta i nomi dei programmi compatibili: il generatore li cerca e li mostra come la riga «alternativa a»."""
    nomi = {programma["id"]: programma["name"] for programma in programmi["programs"]}
    return {
        "id": voce["id"],
        "name": voce["name"],
        "author": voce["author"],
        "level": voce["level"],
        "delivery": "ai",
        "category": voce["category"],
        "description": {"it": voce["text"]["beginner"]["it"], "en": voce["text"]["beginner"]["en"]},
        "alternatives": [nomi[compatibile["program"]] for compatibile in voce["compatible"]],
        "license": licenza(voce, lingua),
        "repo": voce["repo"],
        "website": voce["repo"],
        "logo": f'media/ai-icons/{voce["id"]}.png',
        "screenshots": [],
        "license_url": voce["repo"],
        "media_source": None,
        "agent": {"kind": "ai_" + voce["kind"], "source": voce["repo"]},
        "release": {"date": voce["last_commit"], "version": None, "source": voce["repo"], "packages": []},
        "stars": voce["stars"],
        "platform_support": {},
        "distribution": [],
    }
