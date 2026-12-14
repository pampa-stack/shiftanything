"""Fonti gratuite per la scheda AI (PR 8): dedup, filtri, divisione delle fasce, conteggi. Tutto offline."""

import datetime
import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import isola_git  # noqa: E402,F401
import ai_fonti as fonti

OGGI = datetime.date(2026, 12, 13)
SENZA_PAUSA = lambda _s: None  # noqa: E731


def item(nome, stelle=500, push="2026-12-01T00:00:00Z", topics=("mcp",), **extra):
    return {"full_name": nome, "stargazers_count": stelle, "pushed_at": push, "topics": list(topics), "archived": False,
            "fork": False, "license": {"spdx_id": "MIT"}, "description": "x", **extra}


class Regole(unittest.TestCase):
    def test_nome_da_url(self):
        self.assertEqual(fonti.nome_da_url("https://github.com/Foo/Bar.git"), "Foo/Bar")
        self.assertEqual(fonti.nome_da_url("https://github.com/Foo/Bar/tree/main/src"), "Foo/Bar")
        self.assertIsNone(fonti.nome_da_url("https://gitlab.com/Foo/Bar"))
        self.assertIsNone(fonti.nome_da_url("https://github.com/sponsors/Bar"))

    def test_tipo(self):
        self.assertEqual(fonti.tipo_stimato(["mcp-server"], "a/b"), "mcp")
        self.assertEqual(fonti.tipo_stimato(["claude-skills"], "a/b"), "skill")
        self.assertEqual(fonti.tipo_stimato([], "a/my-skills"), "skill")
        self.assertEqual(fonti.tipo_stimato([], "a/b", "skill"), "skill")
        self.assertEqual(fonti.tipo_stimato(["llm"], "a/b"), "repo")

    def test_filtro_stelle_data_archivio_fork(self):
        ok = {"stelle": 100, "ultimo_commit": "2026-10-01T00:00:00Z"}
        self.assertTrue(fonti.passa(ok, OGGI, 100))
        self.assertFalse(fonti.passa({**ok, "stelle": 99}, OGGI, 100))
        self.assertFalse(fonti.passa({**ok, "ultimo_commit": "2026-06-12T00:00:00Z"}, OGGI, 100))
        self.assertFalse(fonti.passa({**ok, "ultimo_commit": "2027-01-01T00:00:00Z"}, OGGI, 100))
        self.assertFalse(fonti.passa({**ok, "archiviato": True}, OGGI, 100))
        self.assertFalse(fonti.passa({**ok, "fork": True}, OGGI, 100))
        self.assertFalse(fonti.passa({**ok, "ultimo_commit": None}, OGGI, 100))


class Unione(unittest.TestCase):
    def test_stesso_repo_con_maiuscole_diverse_e_una_voce_sola(self):
        archivio = {}
        fonti.unisci(archivio, fonti.da_fatti_github(fonti.fatti_da_item(item("Foo/Bar")), "github-topic"))
        fonti.unisci(archivio, fonti.da_fatti_github(fonti.fatti_da_item(item("foo/bar")), "liste-awesome"))
        self.assertEqual(len(archivio), 1)
        self.assertEqual(archivio["foo/bar"]["fonti"], ["github-topic", "liste-awesome"])
        self.assertEqual(fonti.doppioni(archivio.values()), [])

    def test_doppioni_li_trova(self):
        a = {"chiave": "a/b", "github": "a/b", "fonti": ["x"]}
        self.assertIn("a/b", fonti.doppioni([a, dict(a)]))
        self.assertTrue(fonti.doppioni([{"chiave": "a/c", "github": "a/b", "fonti": ["x"]}]))

    def test_tipo_specifico_vince(self):
        archivio = {}
        fonti.unisci(archivio, fonti.da_fatti_github(fonti.fatti_da_item(item("a/b", topics=("llm",))), "github-topic"))
        fonti.unisci(archivio, fonti.da_fatti_github(fonti.fatti_da_item(item("a/b", topics=("mcp",))), "registro-mcp"))
        self.assertEqual(archivio["a/b"]["tipo_stimato"], "mcp")


class Topic(unittest.TestCase):
    def test_fascia_sopra_mille_si_divide_e_non_perde_ne_duplica(self):
        """Una fascia con più di 1.000 risultati si divide; il finto GitHub risponde col suo insieme per fascia."""
        tutti = [item(f"o/r{i}", stelle=100 + i) for i in range(2500)]
        chiamate = []

        def cerca(q, pagina):
            chiamate.append(q)
            lo = int(q.split("stars:")[1].split("..")[0])
            hi_t = q.split("..")[1].split(" ")[0]
            hi = 10 ** 9 if hi_t == "*" else int(hi_t)
            dentro = sorted((i for i in tutti if lo <= i["stargazers_count"] <= hi), key=lambda i: -i["stargazers_count"])
            fetta = dentro[:1000][(pagina - 1) * fonti.PER_PAGINA:pagina * fonti.PER_PAGINA]
            return {"total_count": len(dentro), "items": fetta}

        trovati = fonti.ricerca_topic("mcp", 100, OGGI, cerca, SENZA_PAUSA)
        self.assertEqual(len(trovati), 2500)
        self.assertEqual(len({i["full_name"] for i in trovati}), 2500)
        self.assertTrue(all("pushed:>=2026-06-13" in q and "fork:false" in q for q in chiamate))

    def test_fonte_topic_applica_il_filtro(self):
        dati = [item("a/vecchio", push="2026-01-01T00:00:00Z"), item("a/giovane"), item("a/poche", stelle=50)]
        archivio = {}
        fonti.fonte_topic(archivio, OGGI, 100, topics=["mcp"], cerca=lambda q, p: {"total_count": 3, "items": dati if p == 1 else []}, pausa=SENZA_PAUSA)
        self.assertEqual(list(archivio), ["a/giovane"])


class Registro(unittest.TestCase):
    def pagine(self):
        def riga(nome, repo=None, ultimo=True, stato="active"):
            server = {"name": nome, "remotes": [{"url": f"https://{nome}.example/mcp"}]}
            if repo:
                server["repository"] = {"url": repo}
            return {"server": server, "_meta": {"io.modelcontextprotocol.registry/official": {"status": stato, "isLatest": ultimo, "updatedAt": "2026-11-30T00:00:00Z"}}}
        uno = {"servers": [riga("a/con", "https://github.com/Foo/Bar"), riga("a/senza"), riga("a/senza", ultimo=False)], "metadata": {"nextCursor": "c1"}}
        due = {"servers": [riga("b/vecchia", ultimo=False), riga("b/morta", stato="deleted"), riga("a/con", "https://github.com/Foo/Bar")], "metadata": {}}
        return {f"{fonti.REGISTRO}?limit=100": uno, f"{fonti.REGISTRO}?limit=100&cursor=c1": due}

    def test_conta_e_non_duplica(self):
        pagine = self.pagine()
        archivio = {}
        conteggio, github = fonti.fonte_registro(archivio, OGGI, leggi=lambda url: pagine[url], pausa=SENZA_PAUSA)
        self.assertEqual(conteggio, {"server": 2, "con_github": 1, "senza_github": 1, "non_attivi": 1})
        self.assertEqual(github, {"foo/bar": "Foo/Bar"})
        self.assertEqual(list(archivio), ["registro:a/senza"])


class HuggingFace(unittest.TestCase):
    def test_pagine_link_soglia_data(self):
        pagine = {
            "u1": ([{"id": "Ann/Uno", "likes": 50, "lastModified": "2026-11-01T00:00:00Z"}, {"id": "Ann/Poco", "likes": 1, "lastModified": "2026-11-01T00:00:00Z"}],
                   {"Link": '<u2>; rel="next"'}),
            "u2": ([{"id": "Bob/Due", "likes": 20, "lastModified": "2026-11-02T00:00:00Z"}, {"id": "Bob/Vecchio", "likes": 90, "lastModified": "2025-01-01T00:00:00Z"}], {}),
        }
        letti = []

        def leggi(url):
            letti.append(url)
            return pagine["u2" if url == "u2" else "u1"]

        archivio = {}
        orig = fonti.HF_SPACES
        try:
            fonti.HF_SPACES = "u1"
            fonti.fonte_hf(archivio, OGGI, leggi=lambda u: leggi("u1" if u.startswith("u1") else u), pausa=SENZA_PAUSA)
        finally:
            fonti.HF_SPACES = orig
        self.assertEqual(sorted(archivio), ["hf:spaces/ann/uno", "hf:spaces/bob/due"])
        self.assertTrue(all(v["tipo_stimato"] == "mcp" and v["github"] is None for v in archivio.values()))


class Riprova(unittest.TestCase):
    def test_graphql_riprova_su_502_e_poi_riesce(self):
        chiamate = []
        orig = fonti.base.gh_graphql

        def finto(argomenti):
            chiamate.append(1)
            if len(chiamate) < 3:
                raise fonti.base.Errore("E_RETE: gh api graphql: gh: HTTP 502")
            return "{}"

        fonti.base.gh_graphql = finto
        try:
            self.assertEqual(fonti.graphql_con_riprova(["x"], pausa=SENZA_PAUSA), "{}")
        finally:
            fonti.base.gh_graphql = orig
        self.assertEqual(len(chiamate), 3)

    def test_errore_non_di_rete_non_si_riprova(self):
        orig = fonti.base.gh_graphql
        fonti.base.gh_graphql = lambda a: (_ for _ in ()).throw(fonti.base.Errore("E_RETE: gh api graphql: gh: HTTP 401"))
        try:
            with self.assertRaises(fonti.base.Errore):
                fonti.graphql_con_riprova(["x"], pausa=SENZA_PAUSA)
        finally:
            fonti.base.gh_graphql = orig


class Conteggi(unittest.TestCase):
    def test_per_fonte_e_tipo(self):
        archivio = {}
        fonti.unisci(archivio, fonti.da_fatti_github(fonti.fatti_da_item(item("a/b")), "github-topic"))
        fonti.unisci(archivio, fonti.da_fatti_github(fonti.fatti_da_item(item("a/b")), "registro-mcp"))
        fonti.unisci(archivio, fonti.da_fatti_github(fonti.fatti_da_item(item("a/c", topics=("claude-skills",))), "github-topic"))
        c = fonti.conteggi(archivio)
        self.assertEqual(c["totale"], 2)
        self.assertEqual(c["su_piu_fonti"], 1)
        self.assertEqual(c["per_fonte"], {"github-topic": 2, "registro-mcp": 1})
        self.assertEqual(c["per_tipo"], {"mcp": 1, "skill": 1})

    def test_scrivi_e_rileggi(self):
        archivio = {}
        fonti.unisci(archivio, fonti.da_fatti_github(fonti.fatti_da_item(item("a/b")), "github-topic"))
        with tempfile.TemporaryDirectory() as cartella:
            percorso = Path(cartella) / "c.jsonl"
            fonti.scrivi(archivio, percorso)
            self.assertEqual(fonti.leggi_candidati(percorso), list(archivio.values()))


if __name__ == "__main__":
    unittest.main()
