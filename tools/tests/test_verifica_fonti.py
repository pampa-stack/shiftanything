import sys
import unittest
import unittest.mock
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import isola_git  # noqa: E402,F401  (git isolato dalla configurazione dell'utente, #144)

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


class ChiavePagina(unittest.TestCase):
    def test_stessa_pagina_scritta_in_modi_diversi_ha_la_stessa_chiave(self):
        base = vf.chiave_pagina("https://example.org/docs/a")
        for variante in ("https://WWW.Example.org/docs/a/", "https://example.org/docs/a?x=1", "https://example.org/docs/a#sezione"):
            self.assertEqual(vf.chiave_pagina(variante), base, variante)

    def test_pagine_diverse_dello_stesso_pdf_restano_diverse(self):
        a = vf.chiave_pagina("https://example.org/guida.pdf#page=3")
        b = vf.chiave_pagina("https://example.org/guida.pdf#page=9")
        self.assertNotEqual(a, b)
        self.assertNotEqual(vf.chiave_pagina("https://example.org/doc/a"), vf.chiave_pagina("https://example.org/doc/b"))
        self.assertNotEqual(vf.chiave_pagina("https://example.org/?page_id=1"), vf.chiave_pagina("https://example.org/?page_id=2"))


class RetePubblica(unittest.TestCase):
    def test_lo_spazio_cgnat_di_tailscale_non_e_pubblico(self):
        def finta(host, porta, proto=0):
            return [(2, 1, 6, "", ("100.100.100.100", porta))]

        with unittest.mock.patch.object(vf.socket, "getaddrinfo", finta):
            with self.assertRaises(ValueError):
                vf._host_pubblico("esempio.test")

    def test_un_indirizzo_pubblico_passa(self):
        def finta(host, porta, proto=0):
            return [(2, 1, 6, "", ("93.184.216.34", porta))]

        with unittest.mock.patch.object(vf.socket, "getaddrinfo", finta):
            vf._host_pubblico("esempio.test")

    def test_un_429_non_si_riprova_con_un_altro_user_agent(self):
        chiamate = []

        class Finto:
            def open(self, richiesta, timeout=None):
                chiamate.append(richiesta.get_header("User-agent"))
                raise vf.urllib.error.HTTPError(richiesta.full_url, 429, "troppe", {}, None)

        with unittest.mock.patch.object(vf, "_host_pubblico"), unittest.mock.patch.object(vf.urllib.request, "build_opener", lambda *a: Finto()):
            with self.assertRaises(ValueError):
                vf.scarica("https://esempio.test/a")
        self.assertEqual(len(chiamate), 1)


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


class DatiVeri(unittest.TestCase):
    """I dati del catalogo: nessun profilo SHIFTER con meno di 3 funzioni, ogni funzione riletta ha la sua pagina e la sua riga di fonte."""

    @classmethod
    def setUpClass(cls):
        import json

        cls.difese = json.loads(vf.DEFS.read_text(encoding="utf-8"))
        cls.righe = json.loads(vf.FONTI.read_text(encoding="utf-8")) if vf.FONTI.exists() else []

    def test_nessun_profilo_ha_meno_di_tre_funzioni(self):
        corti = {p["id"]: len(p["features"]) for p in self.difese["shifter"]["profiles"] if len(p["features"]) < 3}
        self.assertEqual(corti, {})

    def test_i_profili_riletti_datano_ogni_funzione_con_pagine_diverse(self):
        import datetime

        datati = 0
        for profilo in self.difese["shifter"]["profiles"]:
            funzioni = profilo["features"]
            if not any("checked" in f for f in funzioni):
                continue
            datati += 1
            pagine = [vf.chiave_pagina(f["source"]) for f in funzioni]
            self.assertEqual(len(set(pagine)), len(pagine), profilo["id"])
            for f in funzioni:
                self.assertTrue(f["source"].startswith("https://"), (profilo["id"], f["id"]))
                self.assertLessEqual(datetime.date.fromisoformat(f["checked"]), datetime.datetime.now(datetime.timezone.utc).date(), (profilo["id"], f["id"]))
        # Un profilo non può uscire dalla regola togliendo le date: i 76 profili corti e i 15 nuovi del #21 restano datati.
        self.assertGreaterEqual(datati, 91)

    def test_fonti_json_coincide_con_funzioni_json(self):
        self.assertEqual(vf.coerenza(self.difese, self.righe), [])

    def test_ogni_evidenza_di_evidenze_json_e_nella_scheda_con_stato_e_fonte_uguali(self):
        import json

        schede = {c["id"]: c for c in json.loads(vf.ROOT.joinpath("crates/core/curated.json").read_text(encoding="utf-8"))}
        righe = json.loads(vf.FONTI.with_name("evidenze.json").read_text(encoding="utf-8"))
        self.assertGreater(len(righe), 0)
        for riga in righe:
            self.assertIn(riga["state"], ("supported", "partial"))
            voci = {e["profile"]: e["evidence"] for e in schede[riga["app_id"]]["functions"]["compare"]}
            prova = voci[riga["profile"]][riga["feature"]]
            self.assertEqual((prova["state"], prova["source"]), (riga["state"], riga["source"]), riga)


if __name__ == "__main__":
    unittest.main()
