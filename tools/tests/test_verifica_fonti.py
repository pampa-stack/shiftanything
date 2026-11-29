import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import verifica_fonti_funzioni as vf  # noqa: E402

PAGINA = (
    "<html><head><style>.x{}</style><script>var nascosto='frase segreta';</script></head><body><main>"
    "<h1>Dynamic blocks</h1><p>You can insert a block that changes shape with “parameters”. "
    + "Testo di riempimento. " * 40
    + "</p></main></body></html>"
)


class TestoVisibile(unittest.TestCase):
    def test_script_e_stili_non_sono_testo_della_pagina(self):
        testo = vf.testo_visibile(PAGINA)
        self.assertNotIn("frase segreta", testo)
        self.assertIn("dynamic blocks", testo)

    def test_spazi_maiuscole_e_virgolette_non_cambiano_la_frase(self):
        testo = vf.testo_visibile(PAGINA)
        self.assertTrue(vf.frase_presente('You can INSERT a block   that changes shape with "Parameters"', testo))
        self.assertFalse(vf.frase_presente("You can delete a block that changes shape", testo))

    def test_una_frase_vuota_non_e_mai_trovata(self):
        self.assertFalse(vf.frase_presente("   ", vf.testo_visibile(PAGINA)))


class Controlla(unittest.TestCase):
    def righe(self, frase):
        return [{"profile": "autocad", "feature": "blocks", "source": "https://example.org/a", "quote": frase}]

    def esegui(self, righe, pagina):
        return vf.controlla(righe, scarica_pagina=lambda url: pagina(url), pausa=0, dormi=lambda s: None)

    def test_frase_trovata_e_letta(self):
        esiti = self.esegui(self.righe("Dynamic blocks"), lambda url: vf.testo_visibile(PAGINA))
        self.assertEqual(esiti[0]["esito"], "letta")

    def test_frase_assente_in_una_pagina_letta_e_un_errore_della_scheda(self):
        esiti = self.esegui(self.righe("Layer states manager"), lambda url: vf.testo_visibile(PAGINA))
        self.assertEqual(esiti[0]["esito"], "frase-assente")

    def test_rete_o_pagina_vuota_non_contano_come_lette(self):
        def giu(url):
            raise ValueError("HTTP 403")

        self.assertEqual(self.esegui(self.righe("x"), giu)[0]["esito"], "non-leggibile")
        self.assertEqual(self.esegui(self.righe("x"), lambda url: "ciao")[0]["esito"], "non-leggibile")

    def test_una_pagina_si_scarica_una_volta_sola(self):
        chiamate = []
        righe = self.righe("dynamic blocks") + self.righe("shape")

        def pagina(url):
            chiamate.append(url)
            return vf.testo_visibile(PAGINA)

        self.esegui(righe, pagina)
        self.assertEqual(len(chiamate), 1)

    def test_scarica_rifiuta_fonti_non_https(self):
        with self.assertRaises(ValueError):
            vf.scarica("http://example.org/a")
        with self.assertRaises(ValueError):
            vf.scarica("https://localhost/a")


class Coerenza(unittest.TestCase):
    DIFESE = {"shifter": {"profiles": [{"id": "p", "features": [
        {"id": "a", "source": "https://e.org/a", "checked": "2026-11-29"},
        {"id": "b", "source": "https://e.org/b"},
    ]}]}}

    def test_una_funzione_datata_senza_riga_e_un_problema(self):
        self.assertEqual(len(vf.coerenza(self.DIFESE, [])), 1)

    def test_fonte_o_data_diverse_sono_un_problema(self):
        riga = {"profile": "p", "feature": "a", "source": "https://e.org/x", "checked": "2026-11-29", "quote": "q"}
        self.assertEqual(len(vf.coerenza(self.DIFESE, [riga])), 1)

    def test_riga_giusta_e_senza_problemi(self):
        riga = {"profile": "p", "feature": "a", "source": "https://e.org/a", "checked": "2026-11-29", "quote": "q"}
        self.assertEqual(vf.coerenza(self.DIFESE, [riga]), [])


if __name__ == "__main__":
    unittest.main()
