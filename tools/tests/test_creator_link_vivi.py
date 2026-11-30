"""Prova SEPARATA dalla suite (#227): ogni link di `creator.json` deve rispondere dal vivo.

Non gira nella suite normale (rete): si lancia a mano con
    CREATOR_LINK_LIVE=1 python3 -m unittest tools.tests.test_creator_link_vivi
Da VPS2 YouTube blocca le pagine canale (consenso/bot): per i canali YouTube la prova viva
e' la pagina vidIQ in `followers_source` (200 = canale esistente e numero letto li');
per gli altri tipi si interroga l'URL del canale stesso.
"""
import json
import os
import unittest
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT / "crates" / "core" / "creator.json"


@unittest.skipUnless(os.environ.get("CREATOR_LINK_LIVE"), "prova viva separata: CREATOR_LINK_LIVE=1")
class TestLinkVivi(unittest.TestCase):
    def test_ogni_fonte_risponde(self):
        doc = json.loads(DATA.read_text(encoding="utf-8"))
        morti = []
        for voce in doc["entries"]:
            for canale in voce["channels"]:
                url = canale["followers_source"]
                req = urllib.request.Request(url, headers={"User-Agent": "Mozilla/5.0"})
                try:
                    with urllib.request.urlopen(req, timeout=30) as risposta:
                        if risposta.status != 200:
                            morti.append((voce["id"], url, risposta.status))
                except Exception as errore:  # noqa: BLE001 - la prova riporta tutto insieme
                    morti.append((voce["id"], url, str(errore)))
        self.assertEqual(morti, [])


if __name__ == "__main__":
    unittest.main()
