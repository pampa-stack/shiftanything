"""I template di dettaglio stanno fuori dalle pagine e si caricano all'apertura (#704).

La parte statica (peso, lotti, elenco degli id, giro pagina → lotti → pagina) gira sempre. La parte nel browser
(`details.js` dentro `it.html` / `en.html`, aprire un dettaglio di un'app e di una voce AI, scheda che non c'è, lotto che
non si carica) si salta senza un Chromium headless (SHIFT_CHROME o `~/.cache/ms-playwright`).
"""

import json
import re
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FRONTEND = ROOT / "apps" / "shiftanything-tauri-proof" / "frontend"
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import dettagli_a_parte as dettagli  # noqa: E402
from test_schede_dai_dati import Dom, chrome, run_page  # noqa: E402

CURATED = json.loads((ROOT / "crates/core/curated.json").read_text(encoding="utf-8"))
AI = json.loads((ROOT / "crates/core/ai.json").read_text(encoding="utf-8"))
ALL_IDS = sorted([app["id"] for app in CURATED] + [voce["id"] for voce in AI["entries"]])
# Il peso di `it.html` su main prima di questa modifica, misurato: 17.242.300 byte (17.242.171 in #682).
PESO_PRIMA = 17_242_300


class Struttura(unittest.TestCase):
    def test_le_pagine_non_hanno_piu_i_template_e_dicono_quali_schede_ci_sono(self):
        for nome in dettagli.PAGINE:
            pagina = (FRONTEND / nome).read_text(encoding="utf-8")
            self.assertNotIn('<template id="app-detail-', pagina, nome)
            self.assertEqual(sorted(json.loads(dettagli.IDS.search(pagina)[1])), ALL_IDS, nome)

    def test_la_pagina_pesa_molto_meno(self):
        peso = (FRONTEND / "it.html").stat().st_size
        # I template pesavano 6.719.877 byte (39%): la pagina deve perderne almeno 6,5 milioni.
        self.assertLess(peso, PESO_PRIMA - 6_500_000, peso)

    def test_ogni_scheda_sta_nel_suo_lotto_e_in_uno_solo(self):
        for lingua in ("it", "en"):
            viste = {}
            for n in range(dettagli.LOTTI):
                for id_, html in dettagli.leggi_lotto(FRONTEND, lingua, n).items():
                    self.assertEqual(dettagli.lotto(id_), n, f"{lingua}: {id_}")
                    self.assertNotIn(id_, viste)
                    self.assertTrue(html.strip(), id_)
                    viste[id_] = html
            self.assertEqual(sorted(viste), ALL_IDS, lingua)

    def test_un_lotto_non_e_troppo_grosso_da_caricare_a_ogni_apertura(self):
        for lingua in ("it", "en"):
            for n in range(dettagli.LOTTI):
                peso = dettagli.percorso_lotto(FRONTEND, lingua, n).stat().st_size
                self.assertLess(peso, 1_500_000, f"{lingua}-{n}")

    def test_index_e_it_dicono_la_stessa_cosa(self):
        self.assertEqual((FRONTEND / "index.html").read_text(encoding="utf-8"), (FRONTEND / "it.html").read_text(encoding="utf-8"))

    def test_i_template_tornano_uguali_a_come_erano_dopo_il_giro(self):
        for nome in ("it.html", "en.html"):
            intera = dettagli.leggi(FRONTEND / nome)
            self.assertEqual(intera.count('<template id="app-detail-'), len(ALL_IDS), nome)
            with tempfile.TemporaryDirectory() as cartella:
                copia = Path(cartella) / nome
                dettagli.scrivi(copia, intera)
                self.assertEqual(copia.read_text(encoding="utf-8"), (FRONTEND / nome).read_text(encoding="utf-8"), nome)
                self.assertEqual(dettagli.leggi(copia), intera, nome)

    def test_il_controllo_dello_strumento_passa(self):
        self.assertEqual(dettagli.main(["--check"]), 0)

    def test_una_pagina_con_altro_tra_i_template_si_rifiuta(self):
        pagina = '<html lang="it"><body><template id="app-detail-a"><p>1</p></template>x<template id="app-detail-b"></template>\n<!-- app-detail-templates-end --></body></html>'
        with self.assertRaises(AssertionError):
            dettagli.stacca(pagina)


PROBE = """
(async () => {
  const wait = ms => new Promise(resolve => setTimeout(resolve, ms));
  const expected = %s;
  const out = {cells: document.querySelectorAll('.cell').length, opened: {}};
  const detail = document.querySelector('.catalog-detail');
  const content = detail.querySelector('[data-app-content]');
  for (const id of %s) {
    let button = document.querySelector(`.cell [data-app-detail="${id}"]`);
    if (!button) {
      button = document.createElement('button');
      button.dataset.appDetail = id;
      document.body.append(button);
    }
    button.click();
    for (let i = 0; i < 100 && detail.hidden; i++) await wait(50);
    const template = document.getElementById(`app-detail-${id}`);
    const record = {hidden: detail.hidden, title: content.querySelector('h1')?.textContent || '', alert: content.querySelector('[role=alert]')?.textContent || '', template: !!template};
    if (template && expected[id]) {
      const fresh = document.createElement('template');
      fresh.innerHTML = expected[id];
      window.shiftFormat.localizeCatalog(fresh.content);
      record.same = fresh.innerHTML === template.innerHTML;
      record.expectedTitle = fresh.content.querySelector('h1')?.textContent || '';
      record.hasActions = !!content.querySelector('.detail-actions');
    }
    out.opened[id] = record;
    document.querySelector('[data-close-detail]').click();
    if (!button.closest('main') && !button.closest('.cell')) button.remove();
  }
  out.cellsAfter = document.querySelectorAll('.cell').length;
  out.rowsAfter = document.querySelectorAll('.catalog-row').length;
  document.body.setAttribute('data-probe', JSON.stringify(out));
})();
"""


@unittest.skipIf(chrome() is None, "serve Chromium headless (SHIFT_CHROME)")
class NelBrowser(unittest.TestCase):
    ID_APP = "handy"
    ID_AI = next(voce["id"] for voce in AI["entries"])

    @classmethod
    def setUpClass(cls):
        cls.ids = [cls.ID_APP, cls.ID_AI, "non-esiste-704"]
        cls.sani, cls.rotti = {}, {}
        for lingua in ("it", "en"):
            intera = dettagli.leggi(FRONTEND / f"{lingua}.html")
            attesi = {i: re.search(rf'<template id="app-detail-{re.escape(i)}">(.*?)</template>', intera, re.S)[1] for i in (cls.ID_APP, cls.ID_AI)}
            probe = PROBE % (json.dumps(attesi), json.dumps(cls.ids))
            cls.sani[lingua] = cls.leggi(run_page(lingua, {"new": [], "patches": []}, probe))
            cls.rotti[lingua] = cls.leggi(run_page(lingua, {"new": [], "patches": []}, probe, fail_lots=True))

    @staticmethod
    def leggi(dom):
        return json.loads(dom.find("body")[0]["attrs"]["data-probe"])

    def test_un_dettaglio_di_app_e_uno_di_voce_ai_si_aprono_come_prima(self):
        for lingua, risultato in self.sani.items():
            for id_ in (self.ID_APP, self.ID_AI):
                with self.subTest(lingua=lingua, id=id_):
                    aperto = risultato["opened"][id_]
                    self.assertFalse(aperto["hidden"], "il dettaglio si apre")
                    self.assertTrue(aperto["template"])
                    self.assertTrue(aperto["same"], "il template caricato è quello che era nella pagina")
                    self.assertEqual(aperto["title"], aperto["expectedTitle"])
                    self.assertTrue(aperto["title"])
                    self.assertTrue(aperto["hasActions"])
                    self.assertEqual(aperto["alert"], "")

    def test_un_dettaglio_che_non_esiste_dice_chiaro_che_non_c_e(self):
        attese = {"it": "Questa scheda non è nell’elenco.", "en": "This app is not in the list."}
        for lingua, risultato in self.sani.items():
            aperto = risultato["opened"]["non-esiste-704"]
            self.assertFalse(aperto["hidden"], lingua)
            self.assertEqual(aperto["alert"], attese[lingua])
            self.assertFalse(aperto["template"])

    def test_un_lotto_che_non_si_carica_lo_dice_e_non_rompe_la_griglia(self):
        attese = {"it": "Non siamo riusciti a caricare la scheda.", "en": "The details could not be loaded."}
        for lingua, risultato in self.rotti.items():
            for id_ in (self.ID_APP, self.ID_AI):
                aperto = risultato["opened"][id_]
                self.assertFalse(aperto["hidden"], lingua)
                self.assertTrue(aperto["alert"].startswith(attese[lingua]), aperto["alert"])
                self.assertFalse(aperto["template"])
            self.assertEqual(risultato["cellsAfter"], risultato["cells"], lingua)
            self.assertEqual(risultato["cellsAfter"], self.sani[lingua]["cells"], lingua)
            self.assertEqual(risultato["rowsAfter"], self.sani[lingua]["rowsAfter"], lingua)

    def test_la_pagina_senza_aperture_non_ha_template(self):
        dom = run_page("it", {"new": [], "patches": []})
        self.assertEqual(dom.find("template"), [])


if __name__ == "__main__":
    unittest.main()
