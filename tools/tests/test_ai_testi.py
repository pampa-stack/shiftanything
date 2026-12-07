"""#207: every editorial entry has three distinct explanations in Italian and English."""
import copy
import json
import sys
from pathlib import Path
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))

from dipendenze_prove import richiede_jsonschema

CORE = Path(__file__).resolve().parents[2] / "crates/core"


@richiede_jsonschema
class Testi(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        import jsonschema
        cls.validator = jsonschema.Draft202012Validator(json.loads((CORE / "ai-testi.schema.json").read_text()))
        cls.editorial = json.loads((CORE / "ai-testi.json").read_text())

    def test_ogni_voce_rispetta_lo_schema_e_intermedio_non_e_una_copia(self):
        self.validator.validate(self.editorial)
        for repo, voce in self.editorial["entries"].items():
            for lingua in ("it", "en"):
                for altro in ("beginner", "expert"):
                    self.assertNotEqual(voce["text"]["intermediate"][lingua].strip(),
                                        voce["text"][altro][lingua].strip(), f"{repo}: {lingua}/{altro}")

    def test_lo_schema_rifiuta_un_livello_o_una_lingua_mancante(self):
        voce = next(iter(self.editorial["entries"].values()))
        for livello in ("beginner", "intermediate", "expert"):
            for lingua in (None, "it", "en"):
                with self.subTest(livello=livello, lingua=lingua):
                    dati = {"entries": {"esempio": copy.deepcopy(voce)}}
                    testi = dati["entries"]["esempio"]["text"]
                    if lingua is None:
                        del testi[livello]
                    else:
                        del testi[livello][lingua]
                    self.assertTrue(list(self.validator.iter_errors(dati)))


if __name__ == "__main__":
    unittest.main()
