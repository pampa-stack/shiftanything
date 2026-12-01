"""Prova SEPARATA dalla suite (#227): ogni link di `creator.json` deve rispondere dal vivo.

Non gira nella suite normale (rete): si lancia a mano con
    CREATOR_LINK_LIVE=1 python3 -m unittest tools.tests.test_creator_link_vivi
Interroga sia l'URL del canale sia la pagina fonte dei numeri (`followers_source`).
Da VPS2 YouTube risponde con la pagina di consenso: uno stato 200/3xx prova che il link
esiste; i 404 veri (handle morto) emergono come tali.
"""
import json
import os
import unittest
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT / "crates" / "core" / "creator.json"


def stato(url):
    req = urllib.request.Request(url, headers={"User-Agent": "Mozilla/5.0"})
    with urllib.request.urlopen(req, timeout=30) as risposta:
        return risposta.status


@unittest.skipUnless(os.environ.get("CREATOR_LINK_LIVE"), "prova viva separata: CREATOR_LINK_LIVE=1")
class TestLinkVivi(unittest.TestCase):
    def test_ogni_link_risponde(self):
        doc = json.loads(DATA.read_text(encoding="utf-8"))
        morti = []
        for voce in doc["entries"]:
            for canale in voce["channels"]:
                for url in {canale["url"], canale["followers_source"]}:
                    try:
                        if stato(url) != 200:
                            morti.append((voce["id"], url, stato(url)))
                    except Exception as errore:  # noqa: BLE001 - la prova riporta tutto insieme
                        morti.append((voce["id"], url, str(errore)))
        self.assertEqual(morti, [])


if __name__ == "__main__":
    unittest.main()
