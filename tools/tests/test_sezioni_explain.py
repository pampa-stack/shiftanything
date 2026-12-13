"""Sezione Explain (#213): catalogo da ee/spiegazioni, livelli veri, non spiegate, icona Tasto E, barra ancora «In arrivo»."""

import json
import re
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import sezioni_tauri
sys.path.insert(0, str(Path(__file__).resolve().parent))

ROOT = Path(__file__).resolve().parents[2]
FRONT = ROOT / "apps" / "shiftanything-tauri-proof" / "frontend"
CURATED = json.loads((ROOT / "crates/core/curated.json").read_text(encoding="utf-8"))
EE_FILES = sorted((ROOT / "ee" / "spiegazioni").glob("*.json"))
EE = [json.loads(p.read_text(encoding="utf-8")) for p in EE_FILES]


from pagine_in_arrivo import pagina as pagina_in_arrivo  # noqa: E402


def payload(lingua, in_arrivo=False):
    """La pagina vera (prodotti «In arrivo» spenti) o, con `in_arrivo`, quella con l'interruttore acceso."""
    pagina = pagina_in_arrivo(lingua) if in_arrivo else (FRONT / f"{lingua}.html").read_text(encoding="utf-8")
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
        it, _ = payload("it", in_arrivo=True)
        en, _ = payload("en", in_arrivo=True)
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
            self.assertNotIn('src="brand/explain-e.svg"', pagina, "l'icona viene dal riquadro ExplainCraft, spento")
            self.assertIn('src="brand/explain-e.svg"', pagina_in_arrivo(lingua))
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

    def test_colori_da_token_senza_esadecimali_nel_blocco_explain(self):
        proof_css = (FRONT / "proof.css").read_text(encoding="utf-8")
        inizio = proof_css.index("/* Explain section (#213, #271")
        fine = proof_css.index("/* Creator (#212", inizio)
        blocco = re.sub(r"/\*.*?\*/", "", proof_css[inizio:fine], flags=re.S)
        self.assertNotRegex(blocco, r"#[0-9a-fA-F]{3,6}\b")
        self.assertIn("var(--color-brand-star)", blocco)
        self.assertIn("var(--color-control-line)", blocco)
        design_css = (FRONT / "design.css").read_text(encoding="utf-8")
        for token in (
            "--color-chrome",
            "--color-icon-bg",
            "--color-control-line",
            "--color-on-light",
            "--color-acc-soft",
            "--color-acc-line",
            "--color-acc-tint",
            "--color-link",
            "--color-star",
            "--color-brand-star",
            "--font-display",
            "--text-micro",
            "--text-xs",
            "--text-sm",
            "--text-md",
            "--text-lg",
            "--text-xl",
            "--radius-sm",
            "--radius-md",
            "--radius-lg",
            "--spacing-cell",
        ):
            self.assertIn(f"{token}:", design_css)

    def test_ogni_token_e_usato_e_il_blocco_explain_non_ha_misure_fisse(self):
        proof_css = (FRONT / "proof.css").read_text(encoding="utf-8")
        inizio = proof_css.index("/* Explain section (#213, #271")
        fine = proof_css.index("/* Creator (#212", inizio)
        blocco = re.sub(r"/\*.*?\*/", "", proof_css[inizio:fine], flags=re.S)
        altri_css = "".join(
            (FRONT / nome).read_text(encoding="utf-8")
            for nome in ("proof.css", "shifter.css", "settings.css", "discoveries.css")
        )
        design_css = (FRONT / "design.css").read_text(encoding="utf-8")
        usi = design_css.replace(re.search(r":root\{--acc[^}]*\}", design_css)[0], "") + altri_css
        for nome, _ in sezioni_tauri.DESIGN_TOKENS:
            if nome == "--color-scrim":
                continue
            self.assertIn(f"var({nome})", usi, f"{nome} è definito ma nessuna regola lo usa")
        for token in ("--color-star", "--space-1", "--space-3"):
            self.assertIn(f"var({token})", blocco, token)
        # Misure di spaziatura e testo: solo token (bordi, contorni e media query restano in px).
        senza_media = re.sub(r"@media[^{]*\{", "{", blocco)
        for regola in re.findall(r"\{([^{}]*)\}", senza_media):
            for prop, valore in re.findall(r"(?:^|;)\s*((?:padding|margin|gap|row-gap|column-gap|font-size|font|height|min-height|width)[a-z-]*)\s*:([^;]*)", regola):
                if prop.startswith("--"):
                    continue
                fisse = re.findall(r"(?<![\w.-])\d+(?:\.\d+)?px", valore)
                self.assertEqual(fisse, [], f"{prop}:{valore} ha misure fisse")
        self.assertNotIn("9.5px", blocco)

    def test_struttura_design_system_loghi_locali_e_nessun_id_duplicato(self):
        for lingua in ("it", "en"):
            pagina, dati = payload(lingua, in_arrivo=True)
            pannello = re.search(r'<section class="explain-panel".*?</section>', pagina, re.S)[0]
            self.assertIn('class="explain-bar"', pannello, lingua)
            self.assertIn('class="explain-tabs" role="group"', pannello, lingua)
            self.assertIn('data-explain-tab="explain" aria-pressed="true"', pannello, lingua)
            self.assertIn('class="explain-body"', pannello, lingua)
            self.assertIn('<nav class="rail"', pannello, lingua)
            self.assertIn('class="explain-filters"', pannello, lingua)
            self.assertIn('class="grid explain-grid"', pannello, lingua)
            self.assertIn('data-explain-go-prompticraft', pannello, lingua)
            markup = re.sub(r'<script[^>]*>.*?</script>', '', pannello, flags=re.S)
            self.assertNotIn('role="tablist"', markup, lingua)
            self.assertNotIn('role="tab"', markup, lingua)
            self.assertNotRegex(markup, r'<button\b[^>]*\sdisabled\b', f"{lingua}: i tasti spenti usano aria-disabled, non disabled")
            ids = re.findall(r'\bid="([^"]+)"', markup)
            self.assertEqual(len(ids), len(set(ids)), f"{lingua}: id duplicati nel pannello: {ids}")
            for voce in dati["explained"]:
                if voce["logo"] is not None:
                    self.assertTrue(voce["logo"].startswith("media/"), f"{voce['id']}: logo non locale: {voce['logo']}")

    def test_nelle_pagine_vere_explain_non_ha_schede_spente_ne_il_riquadro_explaincraft(self):
        for lingua in ("it", "en"):
            pagina, _ = payload(lingua)
            pannello = re.search(r'<section class="explain-panel".*?</section>', pagina, re.S)[0]
            for spento in ("data-explain-soon", "soon-tab", "soon-tag", "data-explain-go-prompticraft", "explain-craft", "ExplainCraft"):
                self.assertNotIn(spento, pannello, f"{lingua}: {spento}")

    def test_pagine_aggiornate(self):
        self.assertEqual(sezioni_tauri.main(["--check"]), 0)


if __name__ == "__main__":
    unittest.main()
