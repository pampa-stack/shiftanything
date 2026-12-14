import unittest, importlib.util, pathlib
spec = importlib.util.spec_from_file_location("cg", pathlib.Path(__file__).resolve().parents[1] / "controlla_gravi.py")
cg = importlib.util.module_from_spec(spec); spec.loader.exec_module(cg)
T = "9fdef287df85e2b21e615d8afb26cbc696951c1a"; D = "2026-12-14T19:00:00Z"
def c(body, when="2026-12-14T20:00:00Z"): return {"body": body, "createdAt": when, "url": "u"}

class Gravi(unittest.TestCase):
    def test_caso_715_due_revisioni_una_con_un_grave_ferma(self):
        com = [c("Testa: 9fdef287 ... Gravi aperti: 0"), c("Testa: 9fdef287df85 · Gravi aperti: 1 Revisore: Muse")]
        self.assertTrue(cg.gravi_aperti(com, T, D))
    def test_tutte_a_zero_passa(self):
        com = [c("GRAVI: 0\nFINE REVISIONE"), c("**Gravi: 0. Medi: 0.**"), c("Gravi aperti: 0")]
        self.assertFalse(cg.gravi_aperti(com, T, D))
    def test_grave_su_testa_vecchia_non_ferma(self):
        com = [c("Testa a1b2c3d4 · GRAVI: 2", when="2026-12-14T18:00:00Z")]
        self.assertFalse(cg.gravi_aperti(com, T, D))
    def test_grave_dopo_il_commit_anche_senza_testa_ferma(self):
        self.assertTrue(cg.gravi_aperti([c("GRAVI: 1\nFINE REVISIONE #715")], T, D))
    def test_maiuscole_e_grassetto(self):
        self.assertTrue(cg.gravi_aperti([c("**GRAVI**: 3")], T, D))

if __name__ == "__main__": unittest.main()
