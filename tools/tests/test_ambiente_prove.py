"""L'ambiente dei test (#144): l'immagine dei controlli PR ha quello che i test chiedono, e le versioni scritte in due posti coincidono.

Fuori dall'immagine un pacchetto o un programma assente fa saltare il test che ne ha bisogno (`dipendenze_prove.py`). Dentro l'immagine
no: lì uno skip farebbe risultare verde il passo `test-python` senza aver fatto girare quei test, e questo test lo rende rosso.
"""

import os
import re
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import dipendenze_prove as dipendenze

ROOT = Path(__file__).resolve().parents[2]
DOCKERFILE = ROOT / "deploy" / "controlli-pr" / "Dockerfile"
REQUIREMENTS = ROOT / "tools" / "tests" / "requirements.txt"


class AmbienteTests(unittest.TestCase):
    @unittest.skipUnless(os.environ.get("CONTROLLI_STEP"), "gira solo nel contenitore dei controlli PR (CONTROLLI_STEP lo imposta controlli_pr.py)")
    def test_nell_immagine_dei_controlli_non_manca_niente(self):
        mancano = [nome for nome in ("jsonschema", "cryptography") if not dipendenze.ha_pacchetto(nome)] + ([] if dipendenze.ha_node() else ["node"])
        self.assertEqual(mancano, [], "all'immagine dei controlli mancano: " + ", ".join(mancano) + " (deploy/controlli-pr/Dockerfile): i test che ne hanno bisogno salterebbero")

    def test_la_versione_di_cryptography_dell_immagine_e_quella_dei_requisiti(self):
        in_dockerfile = re.search(r"^ARG CRYPTOGRAPHY_VERSION=(\S+)$", DOCKERFILE.read_text(encoding="utf-8"), re.M)
        in_requisiti = re.search(r"^cryptography==(\S+)$", REQUIREMENTS.read_text(encoding="utf-8"), re.M)
        self.assertTrue(in_dockerfile and in_requisiti, "una versione fissa di cryptography in tutti e due i file")
        self.assertEqual(in_dockerfile.group(1), in_requisiti.group(1))

    def test_node_si_scarica_solo_con_il_suo_sha256(self):
        text = DOCKERFILE.read_text(encoding="utf-8")
        self.assertRegex(text, r"(?m)^ARG NODE_SHA256=[0-9a-f]{64}$")
        self.assertIn("sha256sum -c", text)


if __name__ == "__main__":
    unittest.main()
