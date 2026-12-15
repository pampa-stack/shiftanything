import importlib.util, os, pathlib, subprocess, sys, unittest
from unittest import mock

PERCORSO = pathlib.Path(__file__).resolve().parents[1] / "controlla_gravi.py"
spec = importlib.util.spec_from_file_location("controlla_gravi", PERCORSO)
cg = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cg)
T = "9fdef287df85e2b21e615d8afb26cbc696951c1a"
D = "2026-12-14T19:00:00Z"


def c(body, when="2026-12-14T20:00:00Z", **altro):
    # I commenti contano come referti solo con «Revisore:» (#721): l'aiuto lo mette sempre.
    # Autore di default pampa-stack: le prove ## Prove per l'unione contano solo da altri (#724).
    base = {"body": "Revisore: T\n" + body, "createdAt": when, "url": "u", "author": {"login": "pampa-stack"}}
    base.update(altro)
    return base


def r(body, state, when="2026-12-14T20:00:00Z", login="muse", **altro):
    return {"body": body, "state": state, "submittedAt": when, "author": {"login": login}, "url": "r", **altro}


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

    def test_richiesta_modifiche_ferma_fino_a_approved_stesso_autore(self):
        sola = {"comments": [], "reviews": [r("tutto ok", "CHANGES_REQUESTED")]}
        self.assertTrue(cg.gravi_aperti(sola, T, D))
        dopo = {"comments": [], "reviews": [r("tutto ok", "CHANGES_REQUESTED"),
                                            r("ora va bene", "APPROVED", when="2026-12-14T21:00:00Z")]}
        self.assertFalse(cg.gravi_aperti(dopo, T, D))
        altro = {"comments": [], "reviews": [r("tutto ok", "CHANGES_REQUESTED"),
                                             r("ok per me", "APPROVED", when="2026-12-14T21:00:00Z", login="altra")]}
        self.assertTrue(cg.gravi_aperti(altro, T, D))

    def test_solo_revisore_come_referto_e_grave_senza_numero_ferma(self):
        prove = {"body": "## Prove per l'unione (testa 9fdef287): dalla 715 risulta Gravi aperti: 1",
                 "createdAt": "2026-12-14T20:00:00Z", "url": "p", "author": {"login": "pampa-stack"}}
        self.assertFalse(cg.gravi_aperti({"comments": [prove]}, T, D))
        self.assertTrue(cg.gravi_aperti({"comments": [c("Testa 9fdef287: un grave nel login, da correggere")]}, T, D))

    def test_contano_tutti_tranne_prove_per_unione(self):
        senza_tag = {"body": "Testa: 9fdef287df85 revisione lampo con Gravi aperti: 2",
                     "createdAt": "2026-12-14T20:00:00Z", "url": "t"}
        self.assertTrue(cg.gravi_aperti({"comments": [senza_tag]}, T, D))
        prove = {"body": "## Prove per l'unione (testa 9fdef287): riassunto. Gravi aperti: 1 citati altrove",
                 "createdAt": "2026-12-14T20:00:00Z", "url": "p", "author": {"login": "pampa-stack"}}
        self.assertFalse(cg.gravi_aperti({"comments": [prove]}, T, D))

    def test_prove_ignorate_solo_se_autore_pampa_stack(self):
        # #724: il prefisso da solo non basta, serve l'autore che unisce.
        corpo = "## Prove per l'unione (testa 9fdef287): riassunto. Gravi aperti: 1 citati altrove"
        prove_pampa = {"body": corpo, "createdAt": "2026-12-14T20:00:00Z",
                       "url": "p", "author": {"login": "pampa-stack"}}
        self.assertFalse(cg.gravi_aperti({"comments": [prove_pampa]}, T, D))
        prove_altro = {"body": corpo, "createdAt": "2026-12-14T20:00:00Z",
                       "url": "p", "author": {"login": "estraneo"}}
        self.assertTrue(cg.gravi_aperti({"comments": [prove_altro]}, T, D))

    def test_prove_ignorate_senza_maiuscole(self):
        # #731: il confronto dell'autore non guarda le maiuscole.
        corpo = "## Prove per l'unione (testa 9fdef287): riassunto. Gravi aperti: 1 citati altrove"
        for login in ("Pampa-Stack", "PAMPA-STACK"):
            prove = {"body": corpo, "createdAt": "2026-12-14T20:00:00Z",
                     "url": "p", "author": {"login": login}}
            self.assertFalse(cg.gravi_aperti({"comments": [prove]}, T, D), login)

    def test_prove_autori_ammessi_da_config(self):
        # #731: gli autori ammessi stanno in CONTROLLA_GRAVI_UNIONE_AUTORI, non nel solo nome esatto.
        corpo = "## Prove per l'unione (testa 9fdef287): riassunto. Gravi aperti: 1 citati altrove"
        prove_esterna = {"body": corpo, "createdAt": "2026-12-14T20:00:00Z",
                         "url": "p", "author": {"login": "revisore-esterno"}}
        with mock.patch.dict(os.environ, {cg.UNIONE_AUTORI_ENV: "pampa-stack revisore-esterno"}):
            self.assertFalse(cg.gravi_aperti({"comments": [prove_esterna]}, T, D))
        prove_pampa = {"body": corpo, "createdAt": "2026-12-14T20:00:00Z",
                       "url": "p", "author": {"login": "pampa-stack"}}
        with mock.patch.dict(os.environ, {cg.UNIONE_AUTORI_ENV: "solo-altro"}):
            self.assertTrue(cg.gravi_aperti({"comments": [prove_pampa]}, T, D))

    def test_nota_con_parola_grave_senza_referto_non_ferma(self):
        # #724, scelta: una nota senza Revisore: e senza numeri non ferma, anche con la parola grave.
        # Solo i referti (commenti con Revisore:) e le revisioni formali fermano sulla parola senza numero.
        nota = {"body": "ho visto un grave ritardo nella coda ma nessun verdetto, tutto ok",
                "createdAt": "2026-12-14T20:00:00Z", "url": "n",
                "author": {"login": "pampa-stack"}}
        self.assertFalse(cg.gravi_aperti({"comments": [nota]}, T, D))

    def test_terzo_controllo_dopo_le_prove(self):
        sh = (PERCORSO.parent / "unisci_pr.sh").read_text()
        primo = sh.index("gravi || exit 1")
        secondo = sh.index("gravi || exit 1", primo + 1)
        terzo = sh.index("gravi || exit 1", secondo + 1)
        commento = sh.index('gh pr comment "$N"')
        merge = sh.index('gh pr merge "$N"')
        self.assertLess(secondo, commento)
        self.assertLess(commento, terzo)
        self.assertLess(terzo, merge)

    def test_grave_solo_parola_intera(self):
        pr = {"comments": [c("Testa 9fdef28: nessuno sgravio ne aggravio, tutto ok")]}
        self.assertFalse(cg.gravi_aperti(pr, T, D))

    def test_date_senza_fuso_come_utc(self):
        pr = {"comments": [c("GRAVI: 1", when="2026-12-14T20:00:00")]}
        self.assertTrue(cg.gravi_aperti(pr, T, D))

    def test_ingresso_lista_vuota_esce_2_senza_traceback(self):
        esito = subprocess.run([sys.executable, str(PERCORSO), T, D], input="[]", capture_output=True, text=True)
        self.assertEqual(esito.returncode, 2)
        self.assertNotIn("Traceback", esito.stderr)

    def test_prove_commentate_dopo_secondo_controllo(self):
        sh = (PERCORSO.parent / "unisci_pr.sh").read_text()
        primo = sh.index("gravi || exit 1")
        secondo = sh.index("gravi || exit 1", primo + 1)
        commento = sh.index('gh pr comment "$N"')
        merge = sh.index('gh pr merge "$N"')
        self.assertLess(primo, secondo)
        self.assertLess(secondo, commento)
        self.assertLess(commento, merge)


if __name__ == "__main__":
    unittest.main()
