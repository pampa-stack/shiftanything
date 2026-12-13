"""Le regole di copertura dello studio «installa su tutte» (nessuna rete): chi conta come certo, chi passa, chi non è misurato."""
import importlib.util
import io
import sqlite3
import sys
import tempfile
import unittest
import urllib.error
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
PERCORSO = Path(__file__).resolve().parents[1] / "studio_installa_su_tutte.py"
spec = importlib.util.spec_from_file_location("studio_installa_su_tutte", PERCORSO)
st = importlib.util.module_from_spec(spec)
spec.loader.exec_module(st)

SHA = "a" * 64
NL = st.NON_LETTO


def scheda(id_, repo="", sito=""):
    return {"id": id_, "name": id_.title(), "repo": repo, "website": sito}


def cask(token, url, homepage="", sha=SHA, **extra):
    return {"token": token, "name": [token.title()], "url": url, "homepage": homepage, "sha256": sha, "version": "1.0", **extra}


def yaml_installer(*righe):
    """righe: (architettura, tipo, url, sha)."""
    testo = "Installers:\n"
    for arch, tipo, url, sha in righe:
        testo += f"- Architecture: {arch}\n  InstallerType: {tipo}\n  InstallerUrl: {url}\n  InstallerSha256: {sha}\n"
    return testo


class TestCertoGuardaIlFile(unittest.TestCase):
    def test_la_homepage_nel_repo_non_certifica_un_file_su_un_altro_host(self):
        s = [scheda("foo", "https://github.com/o/foo", "https://foo.example/")]
        r = st.cerca_cask(s, [cask("foo", "https://mirror.example/foo.dmg", "https://github.com/o/foo")])["foo"]
        self.assertEqual((r["livello"], r["passa"]), ("per nome", False))
        r = st.cerca_cask(s, [cask("foo", "https://github.com/o/foo/releases/download/v1/foo.dmg", "https://altro.example/")])["foo"]
        self.assertEqual((r["livello"], r["passa"], r["installabile_oggi"]), ("certo", True, True))
        # Un altro repository con lo stesso inizio non è il repository (primi due segmenti esatti).
        r = st.cerca_cask(s, [cask("foo", "https://github.com/o/foo-extras/releases/download/v1/foo.dmg")])["foo"]
        self.assertEqual(r["livello"], "per nome")

    def test_il_sito_dell_autore_e_l_host_esatto_o_un_sottodominio_con_lo_stesso_nome(self):
        s = scheda("openttd", "https://github.com/OpenTTD/OpenTTD", "https://www.openttd.org/")
        self.assertTrue(st.file_dell_autore(s, "https://cdn.openttd.org/openttd.dmg", True))
        self.assertFalse(st.file_dell_autore(s, "https://cdn.openttd.org/openttd.dmg", False))  # un dominio da solo non basta
        self.assertFalse(st.file_dell_autore(s, "https://openttd.org.evil.example/openttd.dmg", True))
        self.assertFalse(st.file_dell_autore(s, "https://notopenttd.org/openttd.dmg", True))

    def test_le_piattaforme_condivise_non_si_accorciano_al_dominio(self):
        for ospite in ("gitlab.io", "pages.dev", "sourceforge.net", "github.io", "netlify.app"):
            mio = scheda("foo", "", f"https://mio.{ospite}/")
            self.assertTrue(st.sito_sul_dominio_dell_autore(mio, f"https://mio.{ospite}/foo.dmg"), ospite)  # l'host esatto è suo
            self.assertFalse(st.sito_sul_dominio_dell_autore(mio, f"https://altro.{ospite}/foo.dmg"), ospite)  # un altro autore
            self.assertFalse(st.sito_sul_dominio_dell_autore(scheda("foo", "", f"https://{ospite}/"), f"https://altro.{ospite}/x"), ospite)

    def test_solo_intel_con_confini_di_parola(self):
        self.assertFalse(st.solo_intel("https://github.com/charmbracelet/freeze/releases/download/v1/freeze-arm64.dmg"))
        self.assertTrue(st.solo_intel("https://github.com/charmbracelet/freeze/releases/download/v1/freeze-x86_64.dmg"))
        for nome in ("foo-universal.dmg", "foo-apple-silicon.dmg", "foo-x64-arm64.dmg", "foo-aarch64.dmg"):
            self.assertFalse(st.solo_intel("https://x.example/" + nome), nome)
        for nome in ("foo-intel.dmg", "foo-amd64.zip", "foo-x64.dmg"):
            self.assertTrue(st.solo_intel("https://x.example/" + nome), nome)
        s = [scheda("freeze", "https://github.com/charmbracelet/freeze")]
        r = st.cerca_cask(s, [cask("freeze", "https://github.com/charmbracelet/freeze/releases/download/v1/freeze-x86_64.dmg")])["freeze"]
        self.assertEqual((r["livello"], r["passa"], r["difetto"]), ("certo", False, "solo Intel"))

    def test_tra_piu_cask_dello_stesso_programma_si_tiene_il_migliore(self):
        s = [scheda("foo", "https://github.com/o/foo")]
        url = "https://github.com/o/foo/releases/download/v1/foo.dmg"
        casks = [cask("foo", url, deprecated=True), cask("foo-bin", url), cask("foo-vecchio", url, sha="no_check")]
        r = st.cerca_cask(s, casks)["foo"]
        self.assertEqual((r["token"], r["passa"]), ("foo-bin", True))

    def test_i_difetti_del_cask_coprono_ma_non_passano(self):
        s = [scheda("foo", "https://github.com/o/foo")]
        base = "https://github.com/o/foo/releases/download/v1/foo"
        for extra, sha, url, difetto in (({"deprecated": True}, SHA, base + ".dmg", "deprecato"), ({"disabled": True}, SHA, base + ".dmg", "disabilitato"),
                                         ({}, "no_check", base + ".dmg", "senza sha256 (no_check)"), ({}, SHA, base + "-x64.dmg", "solo Intel")):
            r = st.cerca_cask(s, [cask("foo", url, sha=sha, **extra)])["foo"]
            self.assertEqual((r["livello"], r["passa"], r["difetto"]), ("certo", False, difetto))
        r = st.cerca_cask(s, [cask("foo", base + ".pkg")])["foo"]
        self.assertEqual((r["passa"], r["installabile_oggi"]), (True, False))  # passa lo standard, ma un .pkg non si installa ancora


class TestFlathub(unittest.TestCase):
    def test_l_id_io_github_da_solo_non_basta_serve_l_indirizzo_letto_e_l_id_verificato(self):
        s = [scheda("foo", "https://github.com/o/foo", "https://foo.example/")]
        ids = ["io.github.o.foo"]
        verificato = {"flathub::verification::verified": True}
        casi = [({"name": "Foo", "urls": {"homepage": "https://altro.example/"}, "metadata": verificato}, "per nome"),
                ({"name": "Foo", "urls": {}, "metadata": verificato}, "per nome"),
                ({"name": "Foo", "urls": {"vcs_browser": "https://github.com/o/foo"}, "metadata": {}}, "indirizzo giusto, id non verificato"),
                ({"name": "Foo", "urls": {"vcs_browser": "https://github.com/o/foo"}, "metadata": {"flathub::verification::verified": "false"}},
                 "indirizzo giusto, id non verificato"),
                ({"name": "Foo", "urls": {"vcs_browser": "https://github.com/o/foo"}, "metadata": verificato}, "certo"),
                ({"name": "Foo", "urls": {"homepage": "https://www.foo.example/"}, "metadata": {"flathub::verification::verified": "true"}}, "certo")]
        for dettaglio, atteso in casi:
            r = st.cerca_flathub(s, ids, lambda i, d=dettaglio: d, lambda nome: [])["foo"]
            self.assertEqual((r["livello"], r["passa"]), (atteso, False), dettaglio)

    def test_un_dettaglio_non_letto_non_abbassa_il_numero_in_silenzio(self):
        r = st.cerca_flathub([scheda("foo", "https://github.com/o/foo")], ["io.github.o.foo"], lambda i: NL, lambda nome: [])["foo"]
        self.assertEqual((r["livello"], r["non_misurato"]), ("non misurato", True))
        # Un risultato di ricerca senza nome né indirizzo in comune non copre.
        self.assertEqual(st.cerca_flathub([scheda("zzz", "https://github.com/o/zzz")], [], lambda i: {"name": "Altro", "urls": {}}, lambda n: ["net.x.Altro"]), {})


class TestWinget(unittest.TestCase):
    def lancia(self, testo, s=None):
        return st.cerca_winget([s or scheda("fooapp", "https://github.com/o/fooapp")], [("Foo.fooapp", "fooapp", "1.0", "manifests/f/Foo/fooapp/1.0")],
                               lambda cartella, id_: testo)["fooapp"]

    def test_si_guarda_solo_l_installer_x64_che_passa_non_uno_arm64(self):
        testo = yaml_installer(("arm64", "nullsoft", "https://github.com/o/fooapp/releases/download/a.exe", SHA),
                               ("x64", "nullsoft", "https://mirror.example/setup.exe", "b" * 64))
        r = self.lancia(testo)
        self.assertEqual((r["livello"], r["passa"], r["installabile_oggi"], r["sha256"]), ("per nome", False, False, "b" * 64))
        # L'installer arm64 da solo non passa nemmeno con un file dell'autore.
        r = self.lancia(yaml_installer(("arm64", "nullsoft", "https://github.com/o/fooapp/releases/download/a.exe", SHA)))
        self.assertEqual((r["passa"], r["sha256"]), (False, None))

    def test_tra_piu_installer_x64_si_sceglie_l_exe_dell_autore_non_il_primo_msi(self):
        base = "https://github.com/o/fooapp/releases/download/v1/"
        r = self.lancia(yaml_installer(("x64", "wix", base + "app.msi", "c" * 64), ("x64", "nullsoft", base + "app-setup.exe", "d" * 64)))
        self.assertEqual((r["tipo"], r["sha256"], r["passa"], r["installabile_oggi"]), ("nullsoft", "d" * 64, True, True))
        # Un installer dell'autore batte uno di un mirror anche se questo è un exe.
        r = self.lancia(yaml_installer(("x64", "nullsoft", "https://mirror.example/a.exe", "e" * 64), ("x64", "wix", base + "app.msi", "c" * 64)))
        self.assertEqual((r["tipo"], r["livello"]), ("wix", "certo"))

    def test_passa_e_installabile_sono_due_cose_e_installabile_richiede_passa(self):
        base = "https://github.com/o/fooapp/releases/download/v1/"
        r = self.lancia(yaml_installer(("neutral", "wix", base + "setup.exe", SHA)))  # tipo msi/wix, ma il file è dell'autore e ha l'hash
        self.assertEqual((r["passa"], r["installabile_oggi"]), (True, False))
        r = self.lancia(yaml_installer(("x64", "nullsoft", "https://mirror.example/setup.exe", SHA)))  # exe NSIS ma di un mirror
        self.assertEqual((r["passa"], r["installabile_oggi"]), (False, False))
        r = self.lancia(yaml_installer(("x64", "inno", base + "setup.exe", "")))  # nessun hash
        self.assertEqual((r["passa"], r["installabile_oggi"]), (False, False))

    def test_un_yaml_non_letto_non_diventa_per_nome(self):
        r = st.cerca_winget([scheda("fooapp", "https://github.com/o/fooapp")], [("Foo.fooapp", "fooapp", "1.0", "m/f")], lambda c, i: NL)["fooapp"]
        self.assertEqual((r["livello"], r["non_misurato"], r["passa"]), ("non misurato", True, False))
        self.assertEqual(st.cerca_winget([scheda("fooapp", "https://github.com/o/fooapp")], [("Foo.fooapp", "fooapp", "1.0", "m/f")], lambda c, i: None), {})

    def test_l_ordine_delle_versioni(self):
        k = st.versione_chiave
        self.assertLess(k("v1.0.0"), k("2.0.0"))
        self.assertLess(k("1.2.3-rc1"), k("1.2.3"))
        self.assertLess(k("1.9"), k("1.10"))
        self.assertLess(k("1.2.3-beta"), k("1.2.3"))
        self.assertLess(k("nightly"), k("0.0.1"))  # senza numeri iniziali viene prima di tutte
        self.assertLess(k("2.0"), k("v2.0.1"))

    def test_l_indice_prende_la_versione_piu_alta(self):
        with tempfile.TemporaryDirectory() as cartella:
            percorso = Path(cartella) / "index.db"
            banca = sqlite3.connect(percorso)
            banca.executescript("""
                create table pathparts(rowid integer primary key, parent int64, pathpart text);
                create table ids(rowid integer primary key, id text);
                create table names(rowid integer primary key, name text);
                create table versions(rowid integer primary key, version text);
                create table manifest(rowid integer primary key, id int64, name int64, moniker int64, version int64, channel int64, pathpart int64);
                insert into pathparts values (1,null,'manifests'),(2,1,'f'),(3,2,'Foo'),(4,3,'App'),(5,4,'v1.0.0'),(6,5,'ab12'),(7,4,'2.0.0'),(8,7,'cd34'),
                                             (9,4,'2.0.0-rc1'),(10,9,'ef56');
                insert into ids values (1,'Foo.App');
                insert into names values (1,'Foo App');
                insert into versions values (1,'v1.0.0'),(2,'2.0.0'),(3,'2.0.0-rc1');
                insert into manifest values (1,1,1,1,1,1,6),(2,1,1,1,2,1,8),(3,1,1,1,3,1,10);
            """)
            banca.commit()
            banca.close()
            self.assertEqual(st.indice_winget(percorso), [("Foo.App", "Foo App", "2.0.0", "manifests/f/Foo/App/2.0.0")])


class TestCorrezioniSecondaTornata(unittest.TestCase):
    base = "https://github.com/o/fooapp/releases/download/v1/"

    def test_due_pacchetti_winget_certi_in_ogni_ordine_vince_quello_installabile(self):
        yamls = {"m/a": yaml_installer(("x64", "wix", self.base + "app.msi", "c" * 64)),
                 "m/z": yaml_installer(("x64", "nullsoft", self.base + "setup.exe", "d" * 64))}
        for ordine in (["m/a", "m/z"], ["m/z", "m/a"]):
            indice = [(f"Aaa.fooapp" if c == "m/a" else "Zzz.fooapp", "fooapp", "1.0", c) for c in ordine]
            r = st.cerca_winget([scheda("fooapp", "https://github.com/o/fooapp")], indice, lambda c, i: yamls[c])["fooapp"]
            self.assertEqual((r["livello"], r["installabile_oggi"]), ("certo", True), ordine)

    def test_winget_il_certo_batte_il_per_nome_in_ogni_ordine(self):
        yamls = {"m/a": yaml_installer(("x64", "nullsoft", "https://mirror.example/a.exe", "c" * 64)),
                 "m/z": yaml_installer(("x64", "wix", self.base + "app.msi", "d" * 64))}
        for ordine in (["m/a", "m/z"], ["m/z", "m/a"]):
            indice = [("Aaa.fooapp" if c == "m/a" else "Zzz.fooapp", "fooapp", "1.0", c) for c in ordine]
            r = st.cerca_winget([scheda("fooapp", "https://github.com/o/fooapp")], indice, lambda c, i: yamls[c])["fooapp"]
            self.assertEqual(r["livello"], "certo", ordine)

    def test_un_candidato_winget_non_letto_rende_la_riga_non_misurata_se_nessuno_e_certo(self):
        yamls = {"m/a": NL, "m/z": yaml_installer(("x64", "nullsoft", "https://mirror.example/a.exe", "d" * 64))}
        indice = [("Aaa.fooapp", "fooapp", "1.0", "m/a"), ("Zzz.fooapp", "fooapp", "1.0", "m/z")]
        r = st.cerca_winget([scheda("fooapp", "https://github.com/o/fooapp")], indice, lambda c, i: yamls[c])["fooapp"]
        self.assertEqual((r["livello"], r["non_misurato"]), ("non misurato", True))
        yamls["m/z"] = yaml_installer(("x64", "nullsoft", self.base + "a.exe", "d" * 64))  # un altro candidato certo: la riga resta certa
        r = st.cerca_winget([scheda("fooapp", "https://github.com/o/fooapp")], indice, lambda c, i: yamls[c])["fooapp"]
        self.assertEqual(r["livello"], "certo")

    def test_flathub_un_id_non_letto_con_un_omonimo_letto_resta_non_misurato(self):
        s = [scheda("foo", "https://github.com/o/foo")]
        ids = ["io.github.o.foo", "org.foo.Foo"]
        dettagli = {"io.github.o.foo": NL, "org.foo.Foo": {"name": "Foo", "urls": {}, "metadata": {}}}
        r = st.cerca_flathub(s, ids, lambda i: dettagli[i], lambda n: [])["foo"]
        self.assertEqual((r["livello"], r["non_misurato"]), ("non misurato", True))

    def test_flathub_la_ricerca_che_fallisce_non_e_nessuna_app(self):
        s = [scheda("foo", "https://github.com/o/foo")]
        r = st.cerca_flathub(s, [], lambda i: None, lambda n: NL).get("foo")
        self.assertTrue(r and r["non_misurato"])
        self.assertEqual(st.cerca_flathub(s, [], lambda i: None, lambda n: []), {})

    def test_solo_intel_guarda_il_nome_del_file_non_il_percorso(self):
        self.assertTrue(st.solo_intel("https://github.com/arm/tool/releases/download/v1/tool-x86_64.dmg"))  # `arm` è l'autore, non il file
        self.assertTrue(st.solo_intel("https://github.com/o/tool/releases/download/v1/tool-x86_64.dmg?arm=1#aarch64"))
        self.assertFalse(st.solo_intel("https://github.com/o/tool/releases/download/v1/tool-x86_64-arm64.dmg"))

    def test_le_versioni_di_prova_sono_parole_intere(self):
        for v in ("1.2.3-source", "1.0-device", "2.0-prefix"):
            self.assertFalse(st.PRE.search(v), v)
        for v in ("1.2.3-rc1", "1.0-pre", "2.0-dev", "1.0-beta.2"):
            self.assertTrue(st.PRE.search(v), v)


class TestRete(unittest.TestCase):
    def errore(self, codice, retry=None):
        return urllib.error.HTTPError("https://x.example", codice, "x", {"Retry-After": retry} if retry else {}, io.BytesIO(b""))

    def risposta(self, corpo):
        r = mock.MagicMock()
        r.__enter__.return_value.read.return_value = corpo
        return r

    def test_la_cache_accetta_solo_nomi_di_file_semplici(self):
        with tempfile.TemporaryDirectory() as t:
            cache = Path(t)
            (cache / "nested").mkdir()
            rete = st.Rete(cache, 10, pausa=0)
            with mock.patch.object(st, "urlopen", return_value=self.risposta(b"{}")) as richiesta:
                for nome in ("nested/manifest.json", r"nested\manifest.json", "D:manifest.json"):
                    with self.subTest(nome=nome):
                        self.assertIs(rete.leggi("https://x.example/manifest", nome), NL)
                richiesta.assert_not_called()
            self.assertEqual(rete.fatte, 0)

    def test_la_cache_non_legge_un_collegamento_simbolico(self):
        with tempfile.TemporaryDirectory() as t:
            root = Path(t)
            cache = root / "cache"
            cache.mkdir()
            file = root / "manifest.json"
            file.write_bytes(b"{}")
            (cache / file.name).symlink_to(file)
            rete = st.Rete(cache, 10, pausa=0)
            with mock.patch.object(st, "urlopen") as richiesta:
                self.assertIs(rete.leggi("https://x.example/manifest", file.name), NL)
                richiesta.assert_not_called()

    def test_scarica_rifiuta_un_link_nella_cache_da_aggiornare(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            cache = root / "cache"
            cache.mkdir()
            outside = root / "documento.json"
            outside.write_bytes(b"originale")
            (cache / "cask.json").symlink_to(outside)
            with mock.patch.object(st, "urlopen", return_value=self.risposta(b"{}")) as richiesta:
                with self.assertRaises(ValueError):
                    st.scarica("https://x.example/cask", cache / "cask.json", giorni=0)
                richiesta.assert_not_called()
            self.assertEqual(outside.read_bytes(), b"originale")

    def test_un_429_si_aspetta_una_volta_poi_e_non_letto_e_il_404_e_assente(self):
        with tempfile.TemporaryDirectory() as t:
            rete = st.Rete(Path(t), 10, pausa=0)
            with mock.patch.object(st, "urlopen", side_effect=[self.errore(429, "1"), self.risposta(b'{"a": 1}')]) as u, mock.patch.object(st.time, "sleep"):
                self.assertEqual(rete.leggi("https://x.example/a", "a.json"), b'{"a": 1}')
                self.assertEqual(u.call_count, 2)
            with mock.patch.object(st, "urlopen", side_effect=[self.errore(429), self.errore(429)]), mock.patch.object(st.time, "sleep"):
                self.assertIs(rete.leggi("https://x.example/b", "b.json"), NL)
            with mock.patch.object(st, "urlopen", side_effect=self.errore(404)):
                self.assertIsNone(rete.leggi("https://x.example/c", "c.json"))
            with mock.patch.object(st, "urlopen", side_effect=OSError("rete")):
                self.assertIs(rete.leggi("https://x.example/d", "d.json"), NL)
            self.assertEqual(rete.fallite, 2)

    def test_il_tetto_ferma_le_richieste_e_la_cache_non_le_conta(self):
        with tempfile.TemporaryDirectory() as t:
            rete = st.Rete(Path(t), 2, pausa=0)
            with mock.patch.object(st, "urlopen", return_value=self.risposta(b"{}")) as u, mock.patch.object(st.time, "sleep"):
                self.assertEqual(rete.leggi("https://x.example/1", "1.json"), b"{}")
                self.assertEqual(rete.leggi("https://x.example/1", "1.json"), b"{}")  # dalla cache: nessuna richiesta
                self.assertEqual(rete.leggi("https://x.example/2", "2.json"), b"{}")
                self.assertIs(rete.leggi("https://x.example/3", "3.json"), NL)  # oltre il tetto: non letto, non assente
                self.assertEqual((u.call_count, rete.fatte, rete.fallite), (2, 2, 1))


class TestFormati(unittest.TestCase):
    def test_formati_che_passano_ma_il_launcher_non_installa(self):
        esiti = {"systems": {
            "macos/arm64": {"a": {"passes": True, "asset": "A-1.0.pkg"}, "b": {"passes": True, "asset": "b-macos-arm64.tar.gz"},
                            "c": {"passes": True, "asset": "c-arm64.dmg"}, "d": {"passes": False, "why": "x"}},
            "windows/x64": {"e": {"passes": True, "asset": "e-x64.msix"}, "f": {"passes": True, "asset": "f-win64.exe"}},
            "linux/x64": {"g": {"passes": True, "asset": "g-linux-amd64.rpm"}}}}
        self.assertEqual(st.formati_non_installati(esiti),
                         {"macos/arm64": {".pkg": ["a"], ".tar.gz": ["b"]}, "windows/x64": {".msix": ["e"]}, "linux/x64": {".rpm": ["g"]}})


if __name__ == "__main__":
    unittest.main()
