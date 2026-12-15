"""Controlli automatici dei lotti Explain (#120, mandato lotto-app-1): i 6 controlli del mandato.

Senza rete e senza git: solo funzioni pure (testo, forma, doppioni, scheda).
La citazione vera al commit e `build --ricontrolla` restano coperti da
`test_ee_spiegazioni.py` e `tools/ee_finale.sh` (rete, li esegue AX42).
"""

import sys
import unittest
from pathlib import Path

TOOLS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(TOOLS))

import catalogo_remoto as cr
import ee_spiegazioni as ee


COMMIT = "0" * 40


def claim(it, en, path="src/main.rs", lines="1-2", quote="una frase citata dal file"):
    return {"text": {"it": it, "en": en}, "cites": [{"path": path, "lines": lines, "quote": quote}]}


def entry(eid="alfa", claims=None, repo="https://github.com/esempio/alfa"):
    one = claims or [claim("Calcola il prezzo del carrello.", "It computes the cart total.")]
    level = {"base": list(one), "advanced": list(one)}
    return {
        "id": eid, "repo": repo, "release": "v1.0.0", "tag": "v1.0.0", "commit": COMMIT,
        "generated_at": "2026-12-14", "model": "modello-finto",
        "sections": {"logic": dict(level), "code": dict(level), "design": dict(level)},
    }


CTX = {"mode": "code", "clone": None, "commit": COMMIT, "excluded": [], "stored": False,
       "fetch": None, "hosts": None, "repo": "https://github.com/esempio/alfa",
       "verifying": False, "readme_shingles": set()}


def card(eid="alfa", repo="https://github.com/esempio/alfa"):
    return {"id": eid, "repo": repo}


class Lunghezza(unittest.TestCase):
    def test_600_caratteri_passano_601_no(self):
        base = ("Questa frase resta neutra e descrive solo cosa fa il programma. " * 20)[:600]
        self.assertEqual(len(base), 600)
        self.assertEqual(ee.text_errors(base, "qui.it"), [])
        ko = ee.text_errors(base + "x", "qui.it")
        self.assertTrue(any("600" in e for e in ko), ko)

    def test_nove_affermazioni_rifiutate_otto_passano(self):
        base = [claim(f"Frase numero {i}.", f"Sentence number {i}.") for i in range(9)]
        with self.assertRaises(cr.Refused):
            ee.check_entry(entry(claims=base))
        otto = base[:8]
        ee.check_entry(entry(claims=otto))

    def test_cinque_citazioni_rifiutate(self):
        c = claim("Calcola il prezzo.", "It computes the price.")
        c["cites"] = [{"path": "src/main.rs", "lines": "1", "quote": "una frase citata dal file"} for _ in range(5)]
        self.assertTrue(any("citazioni" in e for e in ee.check_claim(c, "logic.base[1]", "base", CTX)))


class ParoleVietateEPromo(unittest.TestCase):
    def test_testo_neutro_passa(self):
        self.assertEqual(ee.text_errors("L'app salva le note sul computer.", "qui.it"), [])

    def test_promo_italiana_rifiutata(self):
        for t in ("Una piattaforma rivoluzionaria per tutti.",
                  "Il migliore sul mercato, senza rivali.",
                  "Prestazioni eccezionali garantite al 100%."):
            errs = ee.text_errors(t, "qui.it")
            self.assertTrue(any("promozionale" in e for e in errs), (t, errs))

    def test_promo_inglese_rifiutata(self):
        for t in ("A revolutionary cutting-edge platform.",
                  "The world-class game-changer for teams."):
            errs = ee.text_errors(t, "qui.en")
            self.assertTrue(any("promozionale" in e for e in errs), (t, errs))

    def test_voce_con_promo_rifiutata(self):
        c = [claim("Una piattaforma rivoluzionaria per tutti.", "A revolutionary platform.")]
        with self.assertRaises(cr.Refused):
            ee.check_entry(entry(claims=c))


class LivelloBase(unittest.TestCase):
    def test_base_con_apici_rifiutata(self):
        c = claim("Usa `calcola_prezzo` per il totale.", "It uses `calcola_prezzo` for the total.")
        errs = ee.check_claim(c, "logic.base[1]", "base", CTX)
        self.assertTrue(any("apici" in e for e in errs), errs)

    def test_advanced_con_apici_passa_la_forma(self):
        c = claim("Chiama `calcola_prezzo` per ogni riga.", "Each row calls `calcola_prezzo`.")
        self.assertEqual(ee.check_claim(c, "logic.advanced[1]", "advanced", CTX), [])

    def test_base_senza_apici_passa(self):
        c = claim("Calcola il prezzo del carrello.", "It computes the cart total.")
        self.assertEqual(ee.check_claim(c, "logic.base[1]", "base", CTX), [])


class DoppioniTraVoci(unittest.TestCase):
    def test_stessa_frase_in_due_voci_trovata(self):
        a = entry("alfa", [claim("Calcola il prezzo del carrello.", "It computes the cart total.")])
        b = entry("beta", [claim("Calcola il prezzo del carrello.", "Totally different sentence here.")],
                  repo="https://github.com/esempio/beta")
        doppie = ee.frasi_duplicate([a, b])
        self.assertTrue(doppie, "nessun doppione trovato")
        self.assertTrue(all(x[1] == "alfa" and x[2] == "beta" for x in doppie), doppie)

    def test_domande_faq_uguali_non_contano(self):
        def con_domanda(eid, frase):
            e = entry(eid, [claim(frase, f"{frase} in English.")],
                      repo=f"https://github.com/esempio/{eid}")
            e["faq"] = [{"question": {"it": "Dove stanno i miei dati?", "en": "Where is my data?"},
                         "answer": {"it": f"Risposta solo di {eid}.", "en": f"Only {eid} answer."},
                         "cites": [{"path": "src/main.rs", "lines": "1", "quote": "una frase citata dal file"}]}]
            return e
        self.assertEqual(ee.frasi_duplicate(
            [con_domanda("alfa", "Calcola il prezzo del carrello."),
             con_domanda("beta", "Conta le mele nel cestino.")]), [])

    def test_voci_diverse_nessun_doppione(self):
        a = entry("alfa", [claim("Calcola il prezzo del carrello.", "It computes the cart total.")])
        b = entry("beta", [claim("Conta le mele nel cestino.", "It counts apples in the basket.")],
                  repo="https://github.com/esempio/beta")
        self.assertEqual(ee.frasi_duplicate([a, b]), [])


class SchedaEsistente(unittest.TestCase):
    def test_id_senza_scheda_rifiutato(self):
        with self.assertRaises(cr.Refused) as why:
            ee.check_card_match([entry("fantasma")], [card()])
        self.assertIn("nessuna scheda", str(why.exception))

    def test_repo_cambiato_rifiutato(self):
        with self.assertRaises(cr.Refused) as why:
            ee.check_card_match([entry()], [card(repo="https://github.com/esempio/altro")])
        self.assertIn("cambiato", str(why.exception))

    def test_scheda_giusta_passa(self):
        ee.check_card_match([entry()], [card()])


if __name__ == "__main__":
    unittest.main()
