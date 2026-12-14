"""Nomi di riserva delle categorie Repo (#680): `giochi`, `casa` ed `eventi`.

La #695 porta da remoto tre categorie che nessuna app usa, quindi
`estrai_categorie_app` non le trova nei nomi della sezione App e il feed
mostrerebbe la sigla grezza. La riserva in `tools/repo_panel.py`
(CATEGORIE_RISERVA) copre proprio quelle tre chiavi e il nome della
sezione App vince sempre su di essa. Dal 0.30.1 i nomi viaggiano nel
blocco `data-feed-data` delle pagine (la scheda Repo è dentro AI) invece
che nell'attributo del pannello Repo.
"""

import html
import json
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FRONTEND = ROOT / "apps" / "shiftanything-tauri-proof" / "frontend"

# Nomi già presenti su main: la riserva non deve cambiarli.
ATTESI_IT = {
    "accessibilita": "Accessibilità e lettura",
    "agenti": "Assistenti AI",
    "architettura": "Architettura, CAD e BIM",
    "backup": "Backup e ripristino",
    "comm": "Comunicazione",
    "contabilita": "Contabilità e fatture",
    "crm": "CRM e gestionali",
    "dati": "Dati e analisi",
    "design": "Design e 3D",
    "didattica": "Didattica e scienza",
    "ecommerce": "E-commerce",
    "foto": "Foto e immagini",
    "gis": "Cartografia e GIS",
    "infra": "Monitoraggio",
    "marketing": "Marketing e campagne",
    "note": "Note e wiki",
    "progetti": "Progetti e attività",
    "re": "Reverse engineering",
    "rete": "Rete",
    "sic": "Sicurezza difensiva",
    "sistema": "Sistema e file",
    "sviluppo": "Coding e agenti",
    "ufficio": "Ufficio e PDF",
    "video": "Audio, video e animazione",
    "voce": "Voce e riunioni",
    "vpn": "VPN e accesso remoto",
}

ATTESI_EN = {
    "accessibilita": "Accessibility and reading",
    "agenti": "AI assistants",
    "architettura": "Architecture, CAD and BIM",
    "backup": "Backup and recovery",
    "comm": "Communication",
    "contabilita": "Accounting and invoicing",
    "crm": "CRM and ERP",
    "dati": "Data and analytics",
    "design": "Design and 3D",
    "didattica": "Education and science",
    "ecommerce": "E-commerce",
    "foto": "Photo and images",
    "gis": "Mapping and GIS",
    "infra": "Monitoring",
    "marketing": "Marketing and campaigns",
    "note": "Notes and wikis",
    "progetti": "Projects and tasks",
    "re": "Reverse engineering",
    "rete": "Networking",
    "sic": "Defensive security",
    "sistema": "System and files",
    "sviluppo": "Coding and agents",
    "ufficio": "Office and PDF",
    "video": "Audio, video and animation",
    "voce": "Voice and meetings",
    "vpn": "VPN and remote access",
}

# Stessi nomi della PR 695.
RISERVA_IT = {"giochi": "Giochi", "casa": "Casa intelligente", "eventi": "Eventi"}
RISERVA_EN = {"giochi": "Games", "casa": "Smart home", "eventi": "Events"}


def etichette(pagina):
    testo = (FRONTEND / pagina).read_text(encoding="utf-8")
    incontro = re.search(r'<script type="application/json" data-feed-data>(.*?)</script>', testo, re.S)
    assert incontro, f"dati del feed assenti in {pagina}"
    return json.loads(incontro.group(1))["categories"]


class EtichetteRepoTest(unittest.TestCase):
    def test_riserva_nella_lingua_giusta(self):
        it = etichette("it.html")
        en = etichette("en.html")
        indice = etichette("index.html")
        for chiave, nome in RISERVA_IT.items():
            self.assertEqual(it.get(chiave), nome, f"it.html senza {chiave}")
            self.assertEqual(indice.get(chiave), nome, f"index.html senza {chiave}")
        for chiave, nome in RISERVA_EN.items():
            self.assertEqual(en.get(chiave), nome, f"en.html senza {chiave}")

    def test_nomi_esistenti_invariati(self):
        it = etichette("it.html")
        en = etichette("en.html")
        for chiave, nome in ATTESI_IT.items():
            self.assertEqual(it.get(chiave), nome, f"it.html ha cambiato {chiave}")
        for chiave, nome in ATTESI_EN.items():
            self.assertEqual(en.get(chiave), nome, f"en.html ha cambiato {chiave}")


if __name__ == "__main__":
    unittest.main()
