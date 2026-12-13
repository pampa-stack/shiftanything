"""Sezione Prompticraft (#214, tavola 08): scheda ExplainCraft, attribuzione, posti vuoti, nessuno installa finto, niente logo Promptica o note di design."""

import re
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import sezioni_tauri
sys.path.insert(0, str(Path(__file__).resolve().parent))
from pagine_in_arrivo import pagina as pagina_in_arrivo  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
FRONT = ROOT / "apps" / "shiftanything-tauri-proof" / "frontend"

NOTE_DI_DESIGN = (
    "Nome da scegliere",
    "Nome provvisorio",
    "decide Pampa",
    "WikiCraft",
    "variante C",
    "EXPLAINCRAFT · PROPOSTA",
)


def pannello(lingua):
    """Le pagine vere non hanno la sezione (interruttore spento, 13 dic 2026): il codice si prova sulla pagina con l'interruttore acceso."""
    pagina = pagina_in_arrivo(lingua)
    blocco = re.search(r"<!--s:pcpanel-->(.*?)<!--/s:pcpanel-->", pagina, re.S)
    assert blocco, lingua
    return pagina, blocco[1]


class Prompticraft(unittest.TestCase):
    def test_scheda_explaincraft_attribuzione_e_posto_vuoto_in_it_ed_en(self):
        attesi = {
            "it": (
                "App di Promptica · 1",
                "Le mie app",
                "Community",
                "ExplainCraft",
                "Cosa fa",
                "App desktop",
                "Open source · MIT",
                "Basata su ·",
                "deepwiki-open di AsyncFuncAI",
                "ExplainCraft non è un prodotto ArtCraft.",
                "Prossima app di Promptica",
                "Attribuzione, sempre visibile.",
                "Cosa aggiungiamo noi:",
                "Installa con un clic",
                "Vedi scheda",
                "SHA256SUMS.txt",
            ),
            "en": (
                "Promptica apps · 1",
                "My apps",
                "Community",
                "ExplainCraft",
                "What it does",
                "Desktop app",
                "Open source · MIT",
                "Based on ·",
                "deepwiki-open by AsyncFuncAI",
                "ExplainCraft is not an ArtCraft product.",
                "Next Promptica app",
                "Attribution, always visible.",
                "What we add:",
                "Install in one click",
                "View card",
                "SHA256SUMS.txt",
            ),
        }
        for lingua, testi in attesi.items():
            pagina, pc = pannello(lingua)
            for testo in testi:
                self.assertIn(testo, pc, f"{lingua}: manca {testo!r}")
            self.assertIn('src="brand/explain-e.svg"', pc, lingua)
            self.assertIn(f'href="{sezioni_tauri.UPSTREAM}"', pc, lingua)
            self.assertIn(f'href="{sezioni_tauri.UPSTREAM_LICENSE}"', pc, lingua)
            self.assertIn('<script src="prompticraft.js"></script>', pagina, lingua)
            self.assertIn('data-prompticraft-panel hidden', pc, lingua)

    def test_niente_logo_promptica_niente_note_di_design_niente_indirizzi_community(self):
        for lingua in ("it", "en"):
            _, pc = pannello(lingua)
            self.assertNotIn("promptica.png", pc, lingua)
            immagini = re.findall(r'<img\b[^>]*src="([^"]+)"', pc)
            self.assertEqual(immagini, ["brand/explain-e.svg"], lingua)
            self.assertNotIn("Reddit", pc, f"{lingua}: Reddit non sta più nella sezione Prompticraft (PRO-437)")
            for nota in NOTE_DI_DESIGN:
                self.assertNotIn(nota, pc, f"{lingua}: nota di design entrata nella pagina: {nota!r}")
            for social in ("Discord",):
                self.assertNotRegex(pc, rf"<a\b[^>]*>[^<]*{social}", lingua)
                bottoni = re.findall(rf'<button\b[^>]*class="pc-off"[^>]*>{social}<em class="soon-tag">', pc)
                self.assertEqual(len(bottoni), 2, f"{lingua}: {social} sta nella colonna e nella scheda Community")
                for b in bottoni:
                    self.assertNotIn(" disabled", b)
                    self.assertIn('aria-disabled="true"', b)
                    self.assertIn("aria-describedby=", b)
                    self.assertNotIn("href=", b)

    def test_installa_e_aggiornamenti_restano_spenti_e_senza_finto_download(self):
        script = (FRONT / "prompticraft.js").read_text(encoding="utf-8")
        codice = "\n".join(riga for riga in script.splitlines() if not riga.lstrip().startswith("//"))
        for parola in ("invoke(", "download", "fetch(", "install_app"):
            self.assertNotIn(parola, codice)
        for lingua in ("it", "en"):
            pagina, pc = pannello(lingua)
            self.assertRegex(
                pc,
                r'<button type="button" class="btn solid" aria-disabled="true" aria-describedby="pc-install-note">',
                lingua,
            )
            self.assertRegex(
                pc,
                r'<button type="button" class="btn" aria-disabled="true" aria-describedby="pc-updates-note">',
                lingua,
            )
            self.assertNotIn(" disabled", pc, f"{lingua}: i tasti spenti usano aria-disabled, non disabled, così Tab li raggiunge")
            # La voce nella barra si apre (#214) ma tiene «In arrivo» finché #215 non ha una release firmata.
            self.assertRegex(
                pagina,
                r'data-section-tab="prompticraft"[^>]*aria-describedby="prompticraft-bar-note">Prompticraft<em class="soon-tag">(?:In arrivo|Coming soon)</em></button>',
                lingua,
            )

    def test_colori_da_token_e_fuoco_su_pc_off(self):
        proof_css = (FRONT / "proof.css").read_text(encoding="utf-8")
        inizio = proof_css.index("/* Prompticraft (#214")
        fine = proof_css.index("/* The footer lines", inizio)
        blocco_pc = re.sub(r"/\*.*?\*/", "", proof_css[inizio:fine], flags=re.S)
        self.assertIn(".pc-off:focus-visible", blocco_pc)
        self.assertNotRegex(blocco_pc, r"#[0-9a-fA-F]{3,6}\b")
        design_css = (FRONT / "design.css").read_text(encoding="utf-8")
        for token in (
            "--color-chrome",
            "--color-control-line",
            "--color-on-light",
            "--color-acc-soft",
            "--color-acc-line",
            "--color-acc-tint",
            "--color-link",
            "--color-brand-star",
            "--color-scrim",
        ):
            self.assertIn(f"{token}:", design_css)

    def test_nessun_id_duplicato_nel_pannello_e_pagine_aggiornate(self):
        for lingua in ("it", "en"):
            _, pc = pannello(lingua)
            ids = re.findall(r'\bid="([^"]+)"', pc)
            self.assertEqual(len(ids), len(set(ids)), f"{lingua}: id duplicati nel pannello: {ids}")
        self.assertEqual(sezioni_tauri.main(["--check"]), 0)

    def test_le_pagine_vere_non_hanno_prompticraft_ne_il_suo_script(self):
        for lingua in ("it", "en"):
            pagina = (FRONT / f"{lingua}.html").read_text(encoding="utf-8")
            for assente in ('data-section-tab="prompticraft"', "data-prompticraft-panel", "prompticraft.js", "pc-panel", "ExplainCraft", "prompticraft-bar-note"):
                self.assertNotIn(assente, pagina, f"{lingua}: {assente}")


if __name__ == "__main__":
    unittest.main()
