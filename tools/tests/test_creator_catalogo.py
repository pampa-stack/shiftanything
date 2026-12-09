"""Creator (#212, fase dati): schema, link https, date, soglia e varieta' di `crates/core/creator.json`.

    python3 -m unittest tools.tests.test_creator_catalogo  (da radice, o discovery in tools/tests)
"""
import datetime
import json
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from dipendenze_prove import richiede_jsonschema  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT / "crates" / "core" / "creator.json"
SCHEMA = ROOT / "crates" / "core" / "creator.schema.json"
MIN_SEGUACI = 10000  # oltre: 10.000 esatti non bastano
MESI = 6


def mesi_prima(giorno, mesi):
    indice = giorno.year * 12 + giorno.month - 1 - mesi
    anno, mese = divmod(indice, 12)
    mese += 1
    ultimo = (datetime.date(anno + (mese == 12), mese % 12 + 1, 1) - datetime.timedelta(days=1)).day
    return datetime.date(anno, mese, min(giorno.day, ultimo))


class TestCreator(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.doc = json.loads(DATA.read_text(encoding="utf-8"))
        cls.oggi = datetime.date.fromisoformat(cls.doc["checked_on"])

    @richiede_jsonschema
    def test_schema(self):
        from jsonschema import Draft202012Validator, FormatChecker

        schema = json.loads(SCHEMA.read_text(encoding="utf-8"))
        errori = list(Draft202012Validator(schema, format_checker=FormatChecker()).iter_errors(self.doc))
        self.assertEqual(errori, [], [str(e) for e in errori[:5]])

    def test_soglia_date_e_link(self):
        limite = mesi_prima(self.oggi, MESI)
        ids = set()
        self.assertGreaterEqual(len(self.doc["entries"]), 100)
        for voce in self.doc["entries"]:
            self.assertNotIn(voce["id"], ids)
            ids.add(voce["id"])
            self.assertTrue(any(c["followers"] > MIN_SEGUACI for c in voce["channels"]), voce["id"])
            # Allineato al Rust (#433): basta un canale attivo negli ultimi 6 mesi.
            self.assertTrue(
                any(mesi_prima(self.oggi, MESI) <= datetime.date.fromisoformat(c["last_content_on"]) <= self.oggi for c in voce["channels"]),
                voce["id"],
            )
            # Paese solo con la pagina dove e' dichiarato (E_PAESE).
            if voce["country"] is None:
                self.assertIsNone(voce["country_source"], voce["id"])
            else:
                self.assertTrue((voce["country_source"] or "").startswith("https://"), voce["id"])
            for canale in voce["channels"]:
                self.assertTrue(canale["url"].startswith("https://"), voce["id"])
                self.assertTrue(canale["followers_source"].startswith("https://"), voce["id"])
                def norm(u):
                    u = u.rstrip("/").lower()
                    for tab in ("/about", "/videos", "/streams", "/playlists", "/community", "/featured"):
                        if u.endswith(tab):
                            u = u[: -len(tab)].rstrip("/")
                    return u

                self.assertNotEqual(norm(canale["followers_source"]), norm(canale["url"]), voce["id"])  # E_FONTE
                # E_ARROTONDATI: tondo sotto 100.000 solo da pagine statistiche/editore.
                fonte_statistica = ("vidiq.com" in canale["followers_source"]) or ("googleapis.com" in canale["followers_source"])
                if canale["followers"] % 1000 == 0 and canale["followers"] < 100000 and not fonte_statistica:
                    self.fail(f"{voce['id']}: numero tondo da fonte non statistica")
                ultimo = datetime.date.fromisoformat(canale["last_content_on"])
                letto = datetime.date.fromisoformat(canale["followers_checked_on"])
                self.assertLessEqual(ultimo, self.oggi, voce["id"])
                self.assertLessEqual(letto, self.oggi, voce["id"])
            self.assertTrue(voce["description"]["it"].strip(), voce["id"])
            self.assertTrue(voce["description"]["en"].strip(), voce["id"])

    def test_immagini_con_provenienza(self):
        # #433: ogni immagine dichiara URL ufficiale, pagina di lettura e data (mai copie nel repo).
        host_immagini = ("https://yt3.googleusercontent.com/", "https://yt3.ggpht.com/")
        con_immagine = 0
        for voce in self.doc["entries"]:
            immagine = voce.get("image")
            if immagine is None:
                continue
            con_immagine += 1
            self.assertTrue(immagine["url"].startswith(host_immagini), voce["id"])
            self.assertTrue(immagine["source"].startswith("https://www.googleapis.com/"), voce["id"])
            letta = datetime.date.fromisoformat(immagine["checked_on"])
            self.assertLessEqual(letta, self.oggi, voce["id"])
        self.assertEqual(con_immagine, sum(1 for v in self.doc["entries"] if v.get("image")))

    def test_varieta(self):
        voci = self.doc["entries"]
        self.assertGreaterEqual(sum("it" in v["languages"] for v in voci), 11)  # cercati 15, verificati 11: niente riempimento fuori tema
        argomenti = {a for v in voci for a in v["topics"]}
        for richiesto in ("programmazione-ai", "immagini-video", "business", "ricerca", "agenti"):
            self.assertIn(richiesto, argomenti)


if __name__ == "__main__":
    unittest.main()
