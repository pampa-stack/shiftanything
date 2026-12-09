"""Sezione Creator (#212): dati pubblici da crates/core/creator.json, 6 filtri, ricerca, Preferiti,
link solo ai canali ufficiali e alle fonti verificate, traduzioni IT/EN complete, criteri leggibili e token di tema."""

import json
import re
import subprocess
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.path.insert(0, str(Path(__file__).resolve().parent))
from dipendenze_prove import richiede_node  # noqa: E402
import sezioni_tauri

ROOT = Path(__file__).resolve().parents[2]
FRONT = ROOT / "apps" / "shiftanything-tauri-proof" / "frontend"
CREATOR_DATA = json.loads((ROOT / "crates/core/creator.json").read_text(encoding="utf-8"))
EXPORT_SCRIPT = (ROOT / "tools" / "export_tauri_proof.py").read_text(encoding="utf-8")


def pannello(lingua):
    pagina = (FRONT / f"{lingua}.html").read_text(encoding="utf-8")
    blocco = re.search(r"<!--s:creatorpanel-->(.*?)<!--/s:creatorpanel-->", pagina, re.S)
    assert blocco, lingua
    return pagina, blocco[1]


def payload_di(blocco):
    match = re.search(r'<script type="application/json" data-creator-data>(.*?)</script>', blocco, re.S)
    assert match, "manca data-creator-data"
    return json.loads(match[1].replace("<\\/", "</"))


class Creator(unittest.TestCase):
    def test_barra_e_pannello_creator_generati_in_it_ed_en(self):
        totale = len(CREATOR_DATA["entries"])
        attesi = {
            "it": (
                "Catalogo",
                "Preferiti",
                "Tutti i creator",
                "Argomenti",
                "Tutti gli argomenti",
                "Paese",
                "Lingua",
                "Tipo di contenuto",
                "Argomento",
                "Livello",
                "Seguaci",
                "Ordina per",
                "Azzera filtri",
                f"Creator · {sezioni_tauri.numero(totale, 'it')} creator",
                "Cerca creator, argomento o canale…",
                sezioni_tauri.data_breve(CREATOR_DATA["checked_on"], "it"),
            ),
            "en": (
                "Catalog",
                "Favorites",
                "All creators",
                "Topics",
                "All topics",
                "Country",
                "Language",
                "Content type",
                "Topic",
                "Level",
                "Followers",
                "Sort by",
                "Reset filters",
                f"Creator · {sezioni_tauri.numero(totale, 'en')} creators",
                "Search creators, topics or channels…",
                sezioni_tauri.data_breve(CREATOR_DATA["checked_on"], "en"),
            ),
        }
        for lingua, testi in attesi.items():
            pagina, blocco = pannello(lingua)
            self.assertIn('data-section-tab="creator"', pagina, lingua)
            self.assertNotIn('data-section-soon="creator"', pagina, lingua)
            self.assertRegex(pagina, r'data-section-tab="creator"[^>]*>Creator</button>', lingua)
            self.assertIn('<!--s:creatorscript--><script src="creator.js"></script><!--/s:creatorscript-->', pagina, lingua)
            self.assertIn("data-creator-panel hidden", blocco, lingua)
            self.assertIn('role="tabpanel"', blocco, lingua)
            self.assertIn('aria-controls="creator-tabpanel"', blocco, lingua)
            self.assertIn("data-creator-criteria-narrow", blocco, lingua)
            for testo in testi:
                self.assertIn(testo, blocco, f"{lingua}: manca {testo!r}")
            for filtro in ("country", "language", "content_type", "topic", "level", "followers_min", "sort"):
                self.assertEqual(len(re.findall(rf'<select data-creator-filter="{filtro}"', blocco)), 1, f"{lingua} {filtro}")
            self.assertEqual(len(re.findall(r'data-creator-topic="([^"]*)"', blocco)), 1 + len(sezioni_tauri.CREATOR_ARGOMENTI_ORDINE))
            ids = re.findall(r'\bid="([^"]+)"', blocco)
            self.assertEqual(len(ids), len(set(ids)), f"{lingua}: id duplicati: {ids}")

    def test_criteri_in_parole_semplici_senza_nomi_interni(self):
        for lingua in ("it", "en"):
            _, blocco = pannello(lingua)
            senza_json = re.sub(r'<script type="application/json" data-creator-data>.*?</script>', "", blocco, flags=re.S)
            for termine in ("checked_on", "paese null", "country null", "vidIQ"):
                self.assertNotIn(termine, senza_json, f"{lingua}: termine interno visibile: {termine!r}")
            # La data visibile nei criteri è localizzata, mai ISO grezza nel testo.
            self.assertNotRegex(senza_json, rf">\s*{re.escape(CREATOR_DATA['checked_on'])}\s*<", lingua)

    def test_dati_pubblici_solo_dal_file_e_link_solo_ufficiali(self):
        attesi_per_id = {v["id"]: v for v in CREATOR_DATA["entries"]}
        italiani_attesi = sum("it" in v["languages"] for v in CREATOR_DATA["entries"])
        for lingua in ("it", "en"):
            _, blocco = pannello(lingua)
            payload = payload_di(blocco)
            self.assertEqual(set(payload.keys()), {"labels", "entries"}, lingua)
            self.assertEqual(len(payload["entries"]), len(CREATOR_DATA["entries"]))
            self.assertEqual(sum("it" in v["languages"] for v in payload["entries"]), italiani_attesi, lingua)
            self.assertNotIn("rimuovi_preferito", payload["labels"]["ui"], lingua)
            for voce in payload["entries"]:
                originale = attesi_per_id[voce["id"]]
                self.assertEqual(
                    set(voce.keys()),
                    {"id", "name", "country", "country_source", "languages", "content_types", "topics", "level", "description", "channels", "has_image"},
                    voce["id"],
                )
                # Al pannello non va l'indirizzo dell'immagine, solo se esiste (#433).
                self.assertEqual(voce["has_image"], originale.get("image") is not None, voce["id"])
                self.assertEqual(voce["name"], originale["name"])
                self.assertEqual(voce["country"], originale["country"])
                self.assertEqual(voce["country_source"], originale["country_source"])
                self.assertEqual(voce["description"], originale["description"][lingua])
                canali_attesi = {(c["url"], c["followers_source"]) for c in originale["channels"]}
                canali_presenti = {(c["url"], c["followers_source"]) for c in voce["channels"]}
                self.assertEqual(canali_presenti, canali_attesi, voce["id"])
                for canale in voce["channels"]:
                    self.assertTrue(canale["url"].startswith("https://"), voce["id"])
                    self.assertTrue(canale["followers_source"].startswith("https://"), voce["id"])
                    self.assertTrue(canale["followers_checked_on"], voce["id"])
                    self.assertTrue(canale["last_content_on"], voce["id"])

    def test_ogni_valore_del_catalogo_ha_traduzione_it_ed_en(self):
        for lingua in ("it", "en"):
            _, blocco = pannello(lingua)
            etichette = payload_di(blocco)["labels"]
            for gruppo in ("country", "language", "content_type", "topic", "level", "ui"):
                for chiave, valore in etichette[gruppo].items():
                    self.assertTrue(isinstance(valore, str) and valore.strip(), f"{lingua}.{gruppo}.{chiave}")
            for voce in CREATOR_DATA["entries"]:
                if voce["country"] is not None:
                    self.assertIn(voce["country"], etichette["country"], f"{lingua}: paese {voce['country']}")
                for codice in voce["languages"]:
                    self.assertIn(codice, etichette["language"], f"{lingua}: lingua {codice}")
                for tipo in voce["content_types"]:
                    self.assertIn(tipo, etichette["content_type"], f"{lingua}: tipo {tipo}")
                for argomento in voce["topics"]:
                    self.assertIn(argomento, etichette["topic"], f"{lingua}: argomento {argomento}")
                self.assertIn(voce["level"], etichette["level"], f"{lingua}: livello {voce['level']}")
            _, blocco_it = pannello("it")
            _, blocco_en = pannello("en")
            for solo_it in ("Tutti i creator", "Tipo di contenuto", "Azzera filtri", "Non dichiarato"):
                self.assertIn(solo_it, blocco_it)
                self.assertNotIn(solo_it, blocco_en)
            for solo_en in ("All creators", "Content type", "Reset filters", "Not declared"):
                self.assertIn(solo_en, blocco_en)
                self.assertNotIn(solo_en, blocco_it)

    def test_colori_da_token_e_preservati_nell_export(self):
        proof_css = (FRONT / "proof.css").read_text(encoding="utf-8")
        inizio = proof_css.index("/* Creator (#212)")
        fine = proof_css.index("/* Prompticraft (#214", inizio)
        blocco_css = re.sub(r"/\*.*?\*/", "", proof_css[inizio:fine], flags=re.S)
        self.assertIn(":focus-visible", blocco_css)
        self.assertIn("--color-brand-star", blocco_css)
        self.assertNotRegex(blocco_css, r"#[0-9a-fA-F]{3,6}\b")
        # Verifica che export_tauri_proof.py applichi i token anche su un design.css fresco di Doop.
        self.assertIn("sezioni_tauri.applica_token_design", EXPORT_SCRIPT)
        fresco = sezioni_tauri.applica_token_design("body{}\n:root{--acc:#0089ff;--dim2:#9297a0}\na{}")
        design_css = (FRONT / "design.css").read_text(encoding="utf-8")
        for token, _ in sezioni_tauri.DESIGN_TOKENS:
            self.assertIn(f"{token}:", fresco)
            self.assertIn(f"{token}:", design_css)

    @richiede_node
    def test_creator_js_sintassi_valida_e_pagine_aggiornate(self):
        self.assertEqual(subprocess.run(["node", "--check", str(FRONT / "creator.js")], capture_output=True).returncode, 0)
        self.assertEqual(sezioni_tauri.main(["--check"]), 0)


if __name__ == "__main__":
    unittest.main()
