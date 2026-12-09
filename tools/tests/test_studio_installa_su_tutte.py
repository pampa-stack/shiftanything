"""Le regole di copertura dello studio «installa su tutte» (nessuna rete): chi conta come certo, chi no."""
import importlib.util
import sqlite3
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
PERCORSO = Path(__file__).resolve().parents[1] / "studio_installa_su_tutte.py"
spec = importlib.util.spec_from_file_location("studio_installa_su_tutte", PERCORSO)
st = importlib.util.module_from_spec(spec)
spec.loader.exec_module(st)

SHA = "a" * 64


def scheda(id_, repo="", sito=""):
    return {"id": id_, "name": id_.title(), "repo": repo, "website": sito}


def cask(token, url, homepage, sha=SHA, **extra):
    return {"token": token, "name": [token.title()], "url": url, "homepage": homepage, "sha256": sha, "version": "1.0", **extra}


class TestStudio(unittest.TestCase):
    def test_il_dominio_da_solo_non_basta_serve_anche_il_nome(self):
        schede = [scheda("superset", "https://github.com/apache/superset", "https://superset.apache.org/")]
        casks = [cask("apache-couchdb", "https://dl.apache.org/couchdb.zip", "https://couchdb.apache.org/")]
        self.assertEqual(st.cerca_cask(schede, casks), {})
        casks = [cask("openttd", "https://cdn.openttd.org/openttd.dmg", "https://www.openttd.org/")]
        trovato = st.cerca_cask([scheda("openttd", "https://github.com/OpenTTD/OpenTTD", "https://www.openttd.org/")], casks)
        self.assertEqual((trovato["openttd"]["livello"], trovato["openttd"]["passa"]), ("certo", True))

    def test_un_cask_con_difetti_copre_ma_non_passa(self):
        s = [scheda("foo", "https://github.com/o/foo")]
        for extra, sha, url, difetto in (({"deprecated": True}, SHA, "https://github.com/o/foo/r/foo.dmg", "deprecato"),
                                         ({"disabled": True}, SHA, "https://github.com/o/foo/r/foo.dmg", "disabilitato"),
                                         ({}, "no_check", "https://github.com/o/foo/r/foo.dmg", "senza sha256 (no_check)"),
                                         ({}, SHA, "https://github.com/o/foo/r/foo-x86_64.dmg", "solo Intel"),
                                         ({}, SHA, "http://github.com/o/foo/r/foo.dmg", "non https")):
            r = st.cerca_cask(s, [cask("foo", url, "https://github.com/o/foo", sha, **extra)])["foo"]
            self.assertEqual((r["livello"], r["passa"], r["difetto"]), ("certo", False, difetto))
        ok = st.cerca_cask(s, [cask("foo", "https://github.com/o/foo/r/foo-universal.dmg", "https://github.com/o/foo")])["foo"]
        self.assertTrue(ok["passa"])
        # Solo il nome, senza nessun indirizzo in comune: «per nome», non passa.
        r = st.cerca_cask(s, [cask("foo", "https://altro.example/foo.dmg", "https://altro.example/")])["foo"]
        self.assertEqual((r["livello"], r["passa"]), ("per nome", False))

    def test_flathub_conta_la_copertura_ma_non_passa_mai_lo_standard(self):
        schede = [scheda("syncthing-tray", "https://github.com/Martchus/syncthingtray"), scheda("foo", "https://github.com/o/foo", "https://foo.org/"),
                  scheda("bar", "https://github.com/o/bar")]
        ids = ["io.github.martchus.syncthingtray", "org.foo.Foo", "net.altro.Bar"]
        dettagli = {"org.foo.Foo": {"name": "Foo", "urls": {"homepage": "https://www.foo.org/"}}, "net.altro.Bar": {"name": "Bar", "urls": {}}}
        r = st.cerca_flathub(schede, ids, dettagli.get, lambda nome: [])
        self.assertEqual(r["syncthing-tray"], {"flathub_id": "io.github.martchus.syncthingtray", "livello": "certo", "passa": False})
        self.assertEqual(r["foo"]["livello"], "certo")
        self.assertEqual(r["bar"]["livello"], "per nome")
        self.assertFalse(any(v["passa"] for v in r.values()))
        # Un risultato di ricerca di un'altra app, senza nome né indirizzo in comune, non copre.
        self.assertEqual(st.cerca_flathub([scheda("zzz", "https://github.com/o/zzz")], ids, dettagli.get, lambda nome: ["net.altro.Bar"]), {})

    def test_winget_legge_l_indice_e_l_installer(self):
        with tempfile.TemporaryDirectory() as cartella:
            percorso = Path(cartella) / "index.db"
            banca = sqlite3.connect(percorso)
            banca.executescript("""
                create table pathparts(rowid integer primary key, parent int64, pathpart text);
                create table ids(rowid integer primary key, id text);
                create table names(rowid integer primary key, name text);
                create table versions(rowid integer primary key, version text);
                create table manifest(rowid integer primary key, id int64, name int64, moniker int64, version int64, channel int64, pathpart int64);
                insert into pathparts values (1,null,'manifests'),(2,1,'f'),(3,2,'Foo'),(4,3,'App'),(5,4,'1.9'),(6,5,'ab12'),(7,4,'1.10'),(8,7,'cd34');
                insert into ids values (1,'Foo.App');
                insert into names values (1,'Foo App');
                insert into versions values (1,'1.9'),(2,'1.10');
                insert into manifest values (1,1,1,1,1,1,6),(2,1,1,1,2,1,8);
            """)
            banca.commit()
            banca.close()
            indice = st.indice_winget(percorso)
        self.assertEqual(indice, [("Foo.App", "Foo App", "1.10", "manifests/f/Foo/App/1.10")])  # 1.10 è dopo 1.9
        yaml_ok = "Installers:\n- Architecture: x64\n  InstallerType: nullsoft\n  InstallerUrl: https://github.com/o/fooapp/releases/download/v1/setup.exe\n  InstallerSha256: " + SHA.upper() + "\n"
        r = st.cerca_winget([scheda("fooapp", "https://github.com/o/fooapp")], indice, lambda cartella, id_: yaml_ok)["fooapp"]
        self.assertEqual((r["livello"], r["passa"], r["installabile_oggi"], r["tipo"]), ("certo", True, True, "nullsoft"))
        yaml_msi = yaml_ok.replace("nullsoft", "wix").replace("setup.exe", "setup.msi")
        r = st.cerca_winget([scheda("fooapp", "https://github.com/o/fooapp")], indice, lambda c, i: yaml_msi)["fooapp"]
        self.assertEqual((r["passa"], r["installabile_oggi"]), (False, False))  # msi: coperto, ma non si installa
        yaml_altro = yaml_ok.replace("github.com/o/fooapp", "download.example.org")
        r = st.cerca_winget([scheda("fooapp", "https://github.com/o/fooapp")], indice, lambda c, i: yaml_altro)["fooapp"]
        self.assertEqual((r["livello"], r["passa"]), ("per nome", False))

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
