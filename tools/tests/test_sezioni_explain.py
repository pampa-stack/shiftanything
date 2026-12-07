"""Sezione Explain (#213): catalogo da ee/spiegazioni, livelli veri, non spiegate, icona Tasto E, barra ancora «In arrivo»."""

import json
import re
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import sezioni_tauri

ROOT = Path(__file__).resolve().parents[2]
FRONT = ROOT / "apps" / "shiftanything-tauri-proof" / "frontend"
CURATED = json.loads((ROOT / "crates/core/curated.json").read_text(encoding="utf-8"))
EE_FILES = sorted((ROOT / "ee" / "spiegazioni").glob("*.json"))
EE = [json.loads(p.read_text(encoding="utf-8")) for p in EE_FILES]


def payload(lingua):
    pagina = (FRONT / f"{lingua}.html").read_text(encoding="utf-8")
    blocco = re.search(r'<script type="application/json" data-explain-data>(.*?)</script>', pagina, re.S)
    assert blocco, lingua
    return pagina, json.loads(blocco[1])


class Explain(unittest.TestCase):
    def test_i_dati_hanno_solo_due_livelli_e_il_pannello_non_inventa_intermedio(self):
        for voce in EE:
            for sezione in voce["sections"].values():
                self.assertEqual(set(sezione), {"base", "advanced"})
        for lingua in ("it", "en"):
            pagina, _ = payload(lingua)
            pannello = re.search(r'<section class="explain-panel".*?</section>', pagina, re.S)[0]
            controls = re.findall(r'<button\b[^>]*data-explain-level="(\w+)"[^>]*>(.*?)</button>', pannello, re.S)
            self.assertEqual([level for level, _ in controls], ["base", "advanced"])
            for _, label in controls:
                self.assertNotIn("Intermedio", label)
                self.assertNotIn("Intermediate", label)

    def test_catalogo_e_non_spiegate_vengono_dai_dati(self):
        attese = {v["id"] for v in EE}
        self.assertEqual(len(attese), len(EE))
        for lingua in ("it", "en"):
            _, dati = payload(lingua)
            self.assertEqual({v["id"] for v in dati["explained"]}, attese, lingua)
            self.assertEqual(len(dati["explained"]), len(EE), lingua)
            self.assertEqual(
                {v["id"] for v in dati["pending"]},
                {a["id"] for a in CURATED} - attese,
                lingua,
            )
            self.assertEqual(len(dati["explained"]) + len(dati["pending"]), len(CURATED), lingua)

    def test_ogni_spiegazione_ha_tre_sezioni_e_le_citazioni(self):
        for lingua in ("it", "en"):
            _, dati = payload(lingua)
            for voce in dati["explained"]:
                self.assertEqual(set(voce["sections"]), {"logic", "code", "design"}, voce["id"])
                for sezione in voce["sections"].values():
                    for livello in sezione.values():
                        for affermazione in livello:
                            self.assertTrue(affermazione["t"], voce["id"])
                            self.assertTrue(affermazione["c"], voce["id"])

    def test_titoli_riga_quando_arriva_e_rimando_in_entrambe_le_lingue(self):
        it, _ = payload("it")
        en, _ = payload("en")
        for testo in ("Non ancora spiegate · le prepariamo noi", "prossima edizione del catalogo", "Vai a ExplainCraft", "Base · non tecnico", "Avanzato · tecnico"):
            self.assertIn(testo, it)
        for testo in ("Not yet explained · we prepare them for you", "next catalog edition", "Go to ExplainCraft", "Basic · non-technical", "Advanced · technical"):
            self.assertIn(testo, en)

    def test_la_barra_ha_la_voce_explain_accesa_e_icona_e_script_ci_sono(self):
        for lingua in ("it", "en"):
            pagina, _ = payload(lingua)
            self.assertIn('data-section-tab="explain"', pagina)
            self.assertNotIn('data-section-soon="explain"', pagina)
            self.assertRegex(pagina, r'data-section-tab="explain"[^>]*>Explain</button>')
            self.assertIn('src="brand/explain-e.svg"', pagina)
            self.assertIn('<script src="explain.js"></script>', pagina)
            self.assertIn('data-explain-panel hidden', pagina)
        icona = (FRONT / "brand" / "explain-e.svg").read_text(encoding="utf-8")
        self.assertIn('viewBox="0 0 512 512"', icona)
        self.assertIn('fill="#0089FF"', icona)
        self.assertIn('fill="#E9FF74"', icona)
        self.assertIn("frame NpGupemmuS", icona)
        self.assertIn("30 novembre 2026", icona)
        script = (FRONT / "explain.js").read_text(encoding="utf-8")
        for marcatore in ("data-explain-grid", "data-explain-pending", "data-explain-level", "data-explain-search"):
            self.assertIn(marcatore, script)

    def test_pagine_aggiornate(self):
        self.assertEqual(sezioni_tauri.main(["--check"]), 0)


if __name__ == "__main__":
    unittest.main()
