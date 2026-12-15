"""Risposte sintetiche originali, costruite nei formati pubblici delle fonti."""
import io
import json
import sys
import tempfile
import unittest
import zipfile
from contextlib import redirect_stderr
from datetime import date
from pathlib import Path
from unittest.mock import patch
from urllib.error import HTTPError
from urllib.parse import parse_qs, urlsplit

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import app_nuove_trending as nuove
import importatore_fonti as fonti

OGGI = date(2026, 12, 13)
SHA = "a" * 64


class ImportatoreTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.radice = Path(tmp.name)
        self.grezzi = {}
        self.chiamate = []

    def fetch(self, url, _limite, _headers):
        self.chiamate.append(url)
        dato = self.grezzi[url]
        if isinstance(dato, BaseException):
            raise dato
        return dato if isinstance(dato, bytes) else json.dumps(dato).encode()

    def cache(self):
        return fonti.Cache(self.radice / "cache", "test", self.fetch)

    def test_il_catalogo_esclude_anche_le_corrispondenze_transitive(self):
        crea = fonti.candidato
        app = [
            crea("a", "1", repo="https://github.com/Test/Editor.git", homepage="https://edit.example/"),
            crea("b", "2", repo="https://github.com/test/editor/releases"),
            crea("c", "3", homepage="http://www.edit.example?tracking=1"),
            crea("c", "4", homepage="http://edit.example/seconda-app"),
        ]
        catalogo = [{"website": "https://edit.example", "repo": "https://github.com/test/prima"}]
        self.assertEqual([r["id_fonte"] for r in fonti.unisci(app, catalogo)], ["4"])

    def test_il_giro_conserva_i_pacchetti_di_fonti_diverse_senza_mescolare_i_testi(self):
        crea = fonti.candidato
        repo = "https://github.com/Autore/Programma"
        a = crea("ecosyste-repos", "1", repo=repo, testo="Testo esterno", metadati="CC-BY-SA-4.0")
        p = fonti.pacchetto("macos", "homebrew", repo + "/releases/download/v1/app.dmg", SHA, "arm64", "user")
        b = crea("homebrew", "2", repo=repo.lower(), pacchetti=[p], testo="Testo MIT", metadati="MIT")
        risultato, = fonti.unisci([a, b, b], [])
        self.assertEqual(risultato["pacchetti"], [p])
        self.assertEqual(risultato["testo_fonte"], "")
        self.assertEqual(risultato["licenza_metadati"], "CC-BY-SA-4.0")

    def test_una_ripresa_richiede_solo_le_risposte_incomplete(self):
        prima, seconda = "https://fonte.example/1", "https://fonte.example/2"
        self.grezzi.update({prima: ["prima"], seconda: KeyboardInterrupt()})

        def fonte(cache, nome, _limite, _oggi):
            for url in (prima, seconda):
                for id_ in cache.json(url):
                    yield fonti.candidato(nome, id_)

        out = self.radice / "out"
        with self.assertRaises(KeyboardInterrupt):
            fonti.giro(self.cache(), out, [], OGGI, 0, {"fonte": fonte})
        self.assertFalse(out.exists())
        self.grezzi[seconda] = ["seconda"]
        esito = fonti.giro(self.cache(), out, [], OGGI, 0, {"fonte": fonte})
        self.assertEqual(self.chiamate, [prima, seconda, seconda])
        self.assertEqual(esito["fonte"]["scritti"], 2)
        righe = (out / "fonte.jsonl").read_text().splitlines()
        self.assertEqual([json.loads(r)["id_fonte"] for r in righe], ["prima", "seconda"])

    def test_una_fonte_fallita_lascia_il_file_del_giro_precedente(self):
        out = self.radice / "out"
        out.mkdir()
        file = out / "fonte.jsonl"
        file.write_text("giro precedente\n")

        def fonte(*_):
            yield fonti.candidato("fonte", "incompleto")
            raise OSError("rete interrotta")

        esito = fonti.giro(self.cache(), out, [], OGGI, 0, {"fonte": fonte})
        self.assertIn("errore", esito["fonte"])
        self.assertEqual(file.read_text(), "giro precedente\n")

    def test_homebrew_mantiene_hash_e_architettura_della_variazione(self):
        self.grezzi[fonti.studio.URL_CASK] = [{
            "token": "editor", "name": ["Editor"], "version": "2",
            "url": "https://github.com/Autore/Editor/releases/download/v2/editor.dmg",
            "sha256": "no_check", "desc": "Un editor",
            "variations": {"arm64_tahoe": {"sha256": SHA}},
        }]
        riga, = fonti.homebrew(self.cache(), "homebrew", 1, OGGI)
        self.assertEqual(riga["repo"], "https://github.com/Autore/Editor")
        self.assertEqual(riga["testo_fonte"], "Un editor")
        p = next(p for p in riga["pacchetti"] if p["arch"] == "arm64")
        self.assertEqual(p["sha256"], SHA)
        self.assertEqual(p["url"], riga["pacchetti"][0]["url"])

    def test_awesome_legge_solo_i_progetti_con_repository_github_attivo(self):
        base = fonti.ECOS.format("awesome") + "lists/"
        repo = {"full_name": "Autore/Editor", "html_url": "https://github.com/Autore/Editor",
                "license": "MIT", "stargazers_count": 7, "archived": False}
        for nome in fonti.LISTE_AWESOME:
            self.grezzi[f"{base}{fonti.quote(nome, safe='')}/projects?per_page=100&page=1"] = HTTPError(
                "u", 404, "x", None, None)
        self.grezzi[f"{base}jaywcjlove%2Fawesome-mac/projects?per_page=100&page=1"] = [
            {"url": "https://krita.org/", "repository": None},
            {"url": "https://github.com/Autore/Editor", "repository": repo},
            {"url": "https://github.com/Autore/Vecchio", "repository": {**repo, "archived": True,
                                                                         "html_url": "https://github.com/Autore/Vecchio"}},
        ]
        cache = self.cache()
        righe = list(fonti.ecos_awesome(cache, "ecosyste-awesome", 0, OGGI))
        self.assertEqual([r["repo"] for r in righe], ["https://github.com/Autore/Editor"])
        self.assertEqual(righe[0]["licenza"], "MIT")
        self.assertEqual(cache.assenti, len(fonti.LISTE_AWESOME) - 1)

    def test_awesome_dichiara_la_fonte_assente_se_nessuna_lista_risponde(self):
        base = fonti.ECOS.format("awesome") + "lists/"
        for nome in fonti.LISTE_AWESOME:
            self.grezzi[f"{base}{fonti.quote(nome, safe='')}/projects?per_page=100&page=1"] = HTTPError(
                "u", 404, "x", None, None)
        with self.assertRaises(fonti.FonteAssente):
            list(fonti.ecos_awesome(self.cache(), "ecosyste-awesome", 0, OGGI))

    def test_nixpkgs_sceglie_il_canale_instabile_e_salta_gli_attributi_annidati(self):
        base = fonti.ECOS.format("packages")
        self.grezzi[base + "registries?per_page=100&page=1"] = [
            {"name": "nixpkgs-24.11", "ecosystem": "nixpkgs", "packages_count": 99},
            {"name": "nixpkgs-unstable", "ecosystem": "nixpkgs", "packages_count": 10},
            {"name": "npmjs.org", "ecosystem": "npm", "packages_count": 1},
        ]
        self.grezzi[base + "registries/nixpkgs-unstable/packages?sort=created_at&order=asc&per_page=100&page=1"] = [
            {"name": "python3Packages.requests", "repository_url": "https://github.com/psf/requests"},
            {"name": "editor", "repository_url": "https://github.com/Autore/Editor",
             "license_expression": "GPL-3.0-or-later", "latest_release_number": "1.2"},
        ]
        self.grezzi[base + "registries/nixpkgs-unstable/packages?sort=created_at&order=desc&per_page=100&page=1"] = (
            self.grezzi[base + "registries/nixpkgs-unstable/packages?sort=created_at&order=asc&per_page=100&page=1"])
        righe = list(fonti.ecos_packages(self.cache(), "ecosyste-nixpkgs", 0, OGGI))
        self.assertEqual([r["id_fonte"] for r in righe], ["editor"])
        self.assertEqual(righe[0]["ultima_release"]["tag"], "1.2")
        with self.assertRaises(fonti.FonteAssente):
            list(fonti.ecos_packages(self.cache(), "ecosyste-scoop", 0, OGGI))

    def test_la_paginazione_si_ferma_al_tetto_dell_api_senza_errore(self):
        url = "https://x.test/api/v1/lista"
        self.grezzi[url + "?per_page=100&page=1"] = [{"n": i} for i in range(100)]
        self.grezzi[url + "?per_page=100&page=2"] = HTTPError("u", 400, "x", None, None)
        with self.assertRaises(HTTPError):
            list(fonti.pagine(self.cache(), url, 0))
        for n in range(2, 101):
            self.grezzi[f"{url}?per_page=100&page={n}"] = [{"n": i} for i in range(100)]
        self.grezzi[url + "?per_page=100&page=101"] = HTTPError("u", 400, "x", None, None)
        self.assertEqual(len(list(fonti.pagine(self.cache(), url, 0))), 10000)

    def test_flathub_riusa_solo_testo_con_licenza_esplicita(self):
        base = fonti.studio.URL_FLATHUB
        self.grezzi.update({
            base: ["example.Editor"],
            base + "/example.Editor": {"name": "Editor", "project_license": "MIT", "summary": "Testo",
                                       "bundle": {"value": "app/example.Editor/x86_64/stable"}},
        })
        cache = self.cache()
        riga, = fonti.flathub(cache, "flathub", 1, OGGI)
        self.assertEqual(riga["testo_fonte"], "")
        self.assertEqual(riga["pacchetti"][0]["arch"], "x64")
        self.assertIsNone(riga["pacchetti"][0]["sha256"])
        cache.scarta(base + "/example.Editor")
        self.grezzi[base + "/example.Editor"]["metadata_license"] = "CC0-1.0"
        riga, = fonti.flathub(cache, "flathub", 1, OGGI)
        self.assertEqual(riga["testo_fonte"], "Testo")

    def test_winget_riusa_i_manifest_e_mantiene_lo_scope(self):
        zip_in_memoria = io.BytesIO()
        with zipfile.ZipFile(zip_in_memoria, "w") as archivio:
            archivio.writestr("Public/index.db", b"indice sintetico")
        base = fonti.studio.RAW_WINGET + "manifests/e/Example/Editor/2/Example.Editor"
        self.grezzi.update({
            fonti.studio.URL_WINGET: zip_in_memoria.getvalue(),
            base + ".installer.yaml": (
                f"PackageVersion: 2\nScope: user\nInstallers:\n- Architecture: x64\n"
                f"  InstallerUrl: https://github.com/Example/Editor/releases/download/v2/editor.exe\n"
                f"  InstallerSha256: {SHA}\n"
            ).encode(),
            base + ".yaml": b"DefaultLocale: en-US\n",
            base + ".locale.en-US.yaml": b"License: MIT\nShortDescription: Un editor\n",
        })
        with patch.object(fonti.studio, "indice_winget", return_value=[
            ("Example.Editor", "Editor", "2", "manifests/e/Example/Editor/2"),
        ]):
            riga, = fonti.winget(self.cache(), "winget", 1, OGGI)
        self.assertEqual(riga["pacchetti"][0]["scope"], "user")
        self.assertEqual(riga["pacchetti"][0]["sha256"], SHA)
        self.assertEqual(riga["repo"], "https://github.com/Example/Editor")

    def test_search_divide_un_intervallo_oltre_il_limite_di_github(self):
        intervalli = []

        def fetch(url, _limite, _headers):
            query = parse_qs(urlsplit(url).query)["q"][0]
            intervalli.append(query.split("created:", 1)[1])
            self.assertIn("stars:>1000", query)
            self.assertIn("pushed:>=2024-12-13", query)
            if len(intervalli) == 1:
                return b'{"total_count": 1500, "items": []}'
            return json.dumps({"total_count": 1, "items": [{
                "full_name": f"example/editor-{len(intervalli)}",
                "html_url": f"https://github.com/example/editor-{len(intervalli)}",
            }]}).encode()

        cache = fonti.Cache(self.radice / "cache", "test", fetch)
        righe = list(fonti.github_search(cache, "github-search", 0, OGGI))
        self.assertEqual(len(righe), 2)
        inizio_recente, _ = intervalli[1].split("..")
        _, fine_vecchio = intervalli[2].split("..")
        self.assertEqual((date.fromisoformat(inizio_recente) - date.fromisoformat(fine_vecchio)).days, 1)

    def test_telegram_legge_i_link_senza_riportare_il_testo(self):
        base = "https://t.me/s/githubtrending"
        self.grezzi[base] = (b'<div class="tgme_widget_message">'
                             b'<a href="https://github.com/Example/Editor">testo della fonte</a></div>')
        riga, = fonti.telegram(self.cache(), "telegram-githubtrending", 1, OGGI, nuove.da_lista)
        self.assertEqual(riga["repo"], "https://github.com/Example/Editor")
        self.assertEqual(riga["testo_fonte"], "")

    def test_gittrend_importa_solo_i_primi_dieci_repository_della_classifica(self):
        # Markdown originale di prova, costruito con identificativi e testi fittizi.
        righe = [
            "## Altri progetti",
            "- [example/prima](https://gittrend.io/repo/example/prima)",
            "## Top trending repositories (as of 2026-12-13)",
            "- [example/falso](https://altrove.example/repo/example/falso)",
            "- [example/editor-0](https://gittrend.io/repo/example/editor-0) testo fittizio",
            "- [EXAMPLE/EDITOR-0](https://gittrend.io/repo/EXAMPLE/EDITOR-0)",
            *(f"- [editor {i}](https://gittrend.io/repo/example/editor-{i})" for i in range(1, 11)),
            "## Altro",
            "- [example/dopo](https://gittrend.io/repo/example/dopo)",
        ]
        self.grezzi[fonti.GITTREND_ROBOTS] = b"User-agent: *\nDisallow: /api/"
        self.grezzi[fonti.GITTREND_ELENCO] = "\n".join(righe).encode()
        out = self.radice / "out"
        gia_in_catalogo = [{"repo": "https://github.com/Example/Editor-0"}]
        sorgenti = {"gittrend": lambda *args: fonti.gittrend(*args, interpreta=nuove.da_trending)}
        esito = fonti.giro(self.cache(), out, gia_in_catalogo, OGGI, 0, sorgenti)
        candidati = [json.loads(r) for r in (out / "gittrend.jsonl").read_text().splitlines()]
        self.assertEqual(esito["gittrend"], {"letti": 10, "scritti": 9})
        self.assertEqual([r["repo"] for r in candidati],
                         [f"https://github.com/example/editor-{i}" for i in range(1, 10)])
        self.assertTrue(all(r["testo_fonte"] == "" and r["pacchetti"] == [] for r in candidati))
        self.assertNotIn(b"testo fittizio", self.cache().bytes(fonti.GITTREND_ELENCO))
        self.assertEqual(self.chiamate, [fonti.GITTREND_ROBOTS, fonti.GITTREND_ELENCO])

    def test_gittrend_usa_github_se_robots_vieta_o_l_elenco_e_inaccessibile(self):
        daily = fonti.GITHUB_TRENDING + "?since=daily"
        self.grezzi[daily] = b'<article class="Box-row"><a href="/example/editor/stargazers">123</a></article>'
        for robots, elenco, motivo in (
            (b"User-agent: *\nDisallow: /llms.txt", None, "robots.txt"),
            (b"User-agent: *\nAllow: /", HTTPError(fonti.GITTREND_ELENCO, 403, "", {}, None), "HTTP 403"),
            (b"User-agent: *\nAllow: /", b"<form>Login</form>", "Top GitTrend assente"),
        ):
            with self.subTest(motivo=motivo), tempfile.TemporaryDirectory() as radice:
                self.chiamate.clear()
                self.grezzi[fonti.GITTREND_ROBOTS] = robots
                self.grezzi[fonti.GITTREND_ELENCO] = elenco
                cache = fonti.Cache(Path(radice), "test", self.fetch)
                with redirect_stderr(io.StringIO()) as rapporto:
                    riga, = fonti.gittrend(cache, "gittrend", 0, OGGI, nuove.da_trending)
                self.assertEqual(riga["repo"], "https://github.com/example/editor")
                self.assertIsNone(riga["stelle"])
                self.assertIn(motivo, rapporto.getvalue())
                richieste = [fonti.GITTREND_ROBOTS, daily]
                if elenco is not None:
                    richieste.insert(1, fonti.GITTREND_ELENCO)
                self.assertEqual(self.chiamate, richieste)
