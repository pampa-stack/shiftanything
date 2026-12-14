import importlib.util, pathlib, subprocess, sys, unittest

PERCORSO = pathlib.Path(__file__).resolve().parents[1] / "controlla_gravi.py"
spec = importlib.util.spec_from_file_location("controlla_gravi", PERCORSO)
cg = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cg)
T = "9fdef287df85e2b21e615d8afb26cbc696951c1a"
D = "2026-12-14T19:00:00Z"


def c(body, when="2026-12-14T20:00:00Z", **altro):
    return {"body": body, "createdAt": when, "url": "u", **altro}


class Gravi(unittest.TestCase):
    def test_caso_715_due_revisioni_una_con_un_grave_ferma(self):
        pr = {"comments": [c("Testa: 9fdef287 ... Gravi aperti: 0"), c("Testa: 9fdef287df85 · Gravi aperti: 1")]}
        self.assertTrue(cg.gravi_aperti(pr, T, D))

    def test_tutte_a_zero_passa(self):
        pr = {"comments": [c("GRAVI: 0\nFINE REVISIONE"), c("**Gravi: 0. Medi: 0.**"), c("Gravi aperti: 0")]}
        self.assertFalse(cg.gravi_aperti(pr, T, D))

    def test_grave_su_testa_vecchia_non_ferma(self):
        pr = {"comments": [c("Testa a1b2c3d4 · GRAVI: 2", when="2026-12-14T18:00:00Z")]}
        self.assertFalse(cg.gravi_aperti(pr, T, D))

    def test_grave_dopo_il_commit_anche_senza_testa_ferma(self):
        self.assertTrue(cg.gravi_aperti({"comments": [c("GRAVI: 1\nFINE REVISIONE #715")]}, T, D))

    def test_revisione_formale_github_con_un_grave_ferma(self):
        pr = {"comments": [], "reviews": [{"body": "GRAVI: 2", "submittedAt": "2026-12-14T20:00:00Z", "state": "CHANGES_REQUESTED"}]}
        self.assertTrue(cg.gravi_aperti(pr, T, D))

    def test_commento_vecchio_modificato_dopo_il_commit_ferma(self):
        pr = {"comments": [c("Gravi: 2", when="2026-12-14T18:00:00Z", lastEditedAt="2026-12-14T19:30:00Z")]}
        self.assertTrue(cg.gravi_aperti(pr, T, D))

    def test_date_con_millisecondi_e_fuso_si_confrontano_come_date(self):
        pr = {"comments": [c("GRAVI: 1", when="2026-12-14T19:00:00.500+00:00")]}
        self.assertTrue(cg.gravi_aperti(pr, T, "2026-12-14T19:00:00Z"))
        self.assertFalse(cg.gravi_aperti({"comments": [c("GRAVI: 1", when="2026-12-14T18:59:59.999+00:00")]}, T, "2026-12-14T19:00:00Z"))

    def test_esempio_citato_prima_del_verdetto_non_ferma(self):
        pr = {"comments": [c("un grave scritto a parole senza riga «GRAVI: 1» non ferma\nGRAVI: 0\n\nGravi aperti: 0")]}
        self.assertFalse(cg.gravi_aperti(pr, T, D))

    def test_verdetto_finale_con_un_grave_ferma_anche_dopo_zeri_citati(self):
        pr = {"comments": [c("prima revisione: Gravi aperti: 0\nseconda: GRAVI: 1")]}
        self.assertTrue(cg.gravi_aperti(pr, T, D))

    def test_ingresso_rotto_esce_2_non_1(self):
        esito = subprocess.run([sys.executable, str(PERCORSO), T, D], input="non json", capture_output=True, text=True)
        self.assertEqual(esito.returncode, 2)


if __name__ == "__main__":
    unittest.main()
