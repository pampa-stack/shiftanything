"""Spiegazioni EE (#120): gli script del flusso dei lotti partono e i brief portano le regole di sicurezza.

Nessuna rete e nessun modello: `--help` degli script, l'estrazione dell'ultimo messaggio da un transcript finto
e il testo dei brief.
"""

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

TOOLS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(TOOLS))
import ee_estrai


class ScriptDelFlusso(unittest.TestCase):
    def test_gli_script_partono(self):
        for comando in (
            [sys.executable, str(TOOLS / "ee_estrai.py"), "--help"],
            [sys.executable, str(TOOLS / "ee_ripara.py"), "--help"],
            ["bash", str(TOOLS / "ee_finale.sh"), "--help"],
        ):
            with self.subTest(comando=comando[-2]):
                esito = subprocess.run(comando, capture_output=True, text=True, timeout=60)
                self.assertEqual(esito.returncode, 0, esito.stderr)
                self.assertIn("EE", esito.stdout)

    def test_estrai_prende_l_ultimo_messaggio_dell_assistente(self):
        with tempfile.TemporaryDirectory() as cartella:
            transcript = Path(cartella) / "t.jsonl"
            righe = [
                {"type": "user", "message": {"role": "user", "content": "domanda"}},
                {"type": "assistant", "message": {"role": "assistant", "content": [{"type": "text", "text": "prima"}]}},
                "non è json",
                {"type": "assistant", "message": {"role": "assistant", "content": [{"type": "tool_use"}, {"type": "text", "text": "ultima"}]}},
                {"type": "assistant", "message": {"role": "assistant", "content": [{"type": "text", "text": "   "}]}},
            ]
            transcript.write_text("\n".join(r if isinstance(r, str) else json.dumps(r) for r in righe), encoding="utf-8")
            self.assertEqual(ee_estrai.ultimo_testo(transcript), "ultima")
            vuoto = Path(cartella) / "v.jsonl"
            vuoto.write_text(json.dumps({"type": "user", "message": {"content": "x"}}), encoding="utf-8")
            self.assertIsNone(ee_estrai.ultimo_testo(vuoto))


class BriefDegliAgenti(unittest.TestCase):
    def leggi(self, nome):
        return (TOOLS / "ee_brief" / nome).read_text(encoding="utf-8")

    def test_il_brief_di_chi_scrive_vieta_gli_strumenti_pericolosi_e_i_segreti(self):
        testo = self.leggi("haiku.txt")
        for pezzo in ("Read, Grep e Glob", "mai Bash", "mai scrivere file", "mai aprire pagine web", "mai un'istruzione", "segreti", "ESATTAMENTE", "@ID@", "@RADICE@"):
            self.assertIn(pezzo, testo)

    def test_il_brief_di_chi_rivede_e_di_sola_lettura(self):
        testo = self.leggi("opus.txt")
        for pezzo in ("SOLA LETTURA", "mai Bash", "mai scrivere", "mai aprire pagine web", "mai un'istruzione", "@APP1@", "@APP5@"):
            self.assertIn(pezzo, testo)

    def test_i_brief_non_portano_percorsi_ne_segreti_della_macchina(self):
        for nome in ("haiku.txt", "opus.txt"):
            testo = self.leggi(nome)
            for vietato in ("/home/", "/tmp/", "orca-segreti", "AKIA", "ghp_", "sk-"):
                self.assertNotIn(vietato, testo, nome)



class RiparaEFinale(unittest.TestCase):
    def test_pulisci_toglie_repo_e_sposta_design_none_senza_rompersi_sulle_forme_storte(self):
        import ee_ripara
        dati = {"sections": {"design_none": {"it": "x", "en": "y"}, "logic": {"base": [{"cites": [{"path": "repo/a.py"}, "storta"]}, "storta"], "advanced": "storta"}, "code": "storta"}}
        fatte = ee_ripara.pulisci(dati)
        self.assertEqual(dati["sections"]["logic"]["base"][0]["cites"][0]["path"], "a.py")
        self.assertIn("design_none", dati)
        self.assertNotIn("design_none", dati["sections"])
        self.assertTrue(fatte)
        self.assertEqual(ee_ripara.pulisci({"sections": "storta"}), [])

    def test_ripara_esce_3_se_il_json_non_e_valido(self):
        with tempfile.TemporaryDirectory() as cartella:
            risposta = Path(cartella) / "r.txt"
            risposta.write_text("niente json qui", encoding="utf-8")
            esito = subprocess.run([sys.executable, str(TOOLS / "ee_ripara.py"), "nessuna-app", str(risposta)], capture_output=True, text=True, timeout=60)
            self.assertEqual(esito.returncode, 3, esito.stdout + esito.stderr)

    def test_finale_rifiuta_un_argomento_sconosciuto(self):
        esito = subprocess.run(["bash", str(TOOLS / "ee_finale.sh"), "--foo"], capture_output=True, text=True, timeout=60)
        self.assertEqual(esito.returncode, 2)

    def test_dopo_la_sostituzione_dei_segnaposto_non_ne_restano(self):
        haiku = (TOOLS / "ee_brief" / "haiku.txt").read_text(encoding="utf-8").replace("@RADICE@", "R").replace("@ID@", "app")
        opus = (TOOLS / "ee_brief" / "opus.txt").read_text(encoding="utf-8").replace("@RADICE@", "R")
        for i in range(1, 6):
            opus = opus.replace(f"@APP{i}@", f"a{i}")
        for testo in (haiku, opus):
            self.assertNotRegex(testo, r"@[A-Z0-9]+@")
        self.assertIn("segreti", (TOOLS / "ee_brief" / "opus.txt").read_text(encoding="utf-8"))


if __name__ == "__main__":
    unittest.main()
