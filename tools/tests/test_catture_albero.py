"""Le immagini nell'albero di lavoro passano il controllo delle catture (#108).

Lo lancia anche il passo `vps/test-python` dei controlli PR (`unittest discover` su `tools/tests`). Ogni immagine segnalata è un
`subTest` con percorso, regola e SHA-256 abbreviato nel nome: così nel confronto col ramo base (`controlli_pr.py` confronta i nomi delle
righe `FAIL:`) una cattura nuova non si nasconde dietro una già rotta. Il controllo che non si può aggirare cambiando i file della PR
(l'elenco delle eccezioni e delle cartelle di terzi stanno nell'albero che si giudica) è `tools/controlli_catture_pr.py`.
"""

import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

import controllo_catture as cc  # noqa: E402


class AlberoTests(unittest.TestCase):
    def test_no_image_of_the_tree_is_a_full_screen_capture_or_made_on_a_mac(self):
        elenco = cc.carica_elenco(cc.ELENCO)
        trovate = cc.scansiona_albero(ROOT, elenco)
        for segnalazione in trovate:
            with self.subTest(segnalazione.etichetta):
                self.fail(f"{segnalazione.riga()}\n{cc.messaggio([segnalazione])}")


if __name__ == "__main__":
    unittest.main()
