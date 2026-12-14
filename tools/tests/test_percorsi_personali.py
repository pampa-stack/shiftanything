"""Nessun percorso locale né nome di persona nei file che finiscono nell'app o nella release (#497, #507).

    python3 -m unittest tools.tests.test_percorsi_personali  (da radice)

Il primo test guarda il repo vero; con SHIFT_NOMI_PERSONE nell'ambiente cerca anche quei nomi (l'elenco non sta nel repo).
Gli altri provano il controllo su file piantati in cartelle temporanee, con nomi inventati.
"""
import contextlib
import importlib.util
import io
import json
import os
import re
import shutil
import subprocess
import tarfile
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest import mock

PERCORSO = Path(__file__).resolve().parents[1] / "controllo_percorsi_personali.py"
spec = importlib.util.spec_from_file_location("controllo_percorsi_personali", PERCORSO)
cp = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cp)
RADICE = Path(__file__).resolve().parents[2]
NOMI = "Mario Rossi"  # un nome inventato


def scrivi(radice: Path, file: dict) -> None:
    for nome, contenuto in file.items():
        (radice / nome).parent.mkdir(parents=True, exist_ok=True)
        if isinstance(contenuto, bytes):
            (radice / nome).write_bytes(contenuto)
        else:
            (radice / nome).write_text(contenuto, encoding="utf-8")


def lancia(*argomenti, nomi=NOMI):
    """main() con l'ambiente scelto; torna (codice, errori scritti)."""
    vecchio = os.environ.pop(cp.VARIABILE_NOMI, None)
    if nomi is not None:
        os.environ[cp.VARIABILE_NOMI] = nomi
    errori = io.StringIO()
    try:
        with contextlib.redirect_stderr(errori), contextlib.redirect_stdout(io.StringIO()):
            codice = cp.main(list(argomenti))
    finally:
        os.environ.pop(cp.VARIABILE_NOMI, None)
        if vecchio is not None:
            os.environ[cp.VARIABILE_NOMI] = vecchio
    return codice, errori.getvalue()


def trovati(testo):
    return cp.cerca(testo, [])


def tar_gz(membri: dict) -> bytes:
    uscita = io.BytesIO()
    with tarfile.open(fileobj=uscita, mode="w:gz") as archivio:
        for nome, dati in membri.items():
            info = tarfile.TarInfo(nome)
            info.size = len(dati)
            archivio.addfile(info, io.BytesIO(dati))
    return uscita.getvalue()


def deb(membri: dict, tar_nome="data.tar.gz", dati_tar=None) -> bytes:
    def voce(nome, corpo):
        testa = f"{nome + '/':<16}{0:<12}{0:<6}{0:<6}{'100644':<8}{len(corpo):<10}`\n".encode()
        return testa + corpo + (b"\n" if len(corpo) % 2 else b"")
    return b"!<arch>\n" + voce("debian-binary", b"2.0\n") + voce(tar_nome, dati_tar if dati_tar is not None else tar_gz(membri))


class TestPercorsiPersonali(unittest.TestCase):
    def test_binari_url_non_sono_percorsi_windows(self):
        for testo in ("https://ruffle.rs/", "https://docs.rs/rustls/latest/",
                      "https://raw.githubusercontent.com/x/y/main/src/cli.rs", "file:///x/src/main.rs",
                      "contributorshttps://vikunja.io/a/src/main.rs",
                      "tauri://window-created/cargo\\registry\\src\\index.crates.io-1949cf8c6b5b557f\\tauri-2.12.5\\src\\window\\plugin.rs"):
            with self.subTest(testo=testo):
                self.assertEqual(cp.cerca_binario_testo(testo, []), [])

    def test_binari_percorsi_relativi_non_sono_cartelle_di_persone(self):
        for testo in ('"c": ["netbox/users/models/tokens.py:28"]',
                      "\x00/cargo/registry/src/index.crates.io-1949cf8c6b5b557f/serde-1.0.229/src/private/de.rs\x00"):
            with self.subTest(testo=testo):
                self.assertEqual(cp.cerca_binario_testo(testo, []), [])

    def test_binari_percorsi_assoluti_attaccati_restano_rilevati(self):
        for testo in ("\x00\x01zz/Users/pampa/progetti/src/main.rs", '"/Users/pampa/progetti/x"',
                      "xx/home/runner/work/a/src/lib.rs", "/opt/x/src/main.rs", "\x00/mnt/data/home/alice/file\x00",
                      "\x00/usr/local/opt/build/src/main.rs\x00", "C://Users/alice/file\x00",
                      "C://work/src/main.rs\x00", '\x00"zz/home/alice/file\x00', "zzC://work/src/main.rs\x00",
                      '"zz/home/alice/file"', "httpS://work/src/main.rs\x00", "\x00/home/models/project/config.json\x00", "\x00/Users/models/x\x00", "\x00/cargo/registry/x/opt/build/src/main.rs\x00",
                      "https://x.io/a C:\\w\\src\\main.rs"):
            with self.subTest(testo=testo):
                self.assertTrue(cp.cerca_binario_testo(testo, []))

    def test_binari_il_nome_sul_certificato_apple_non_conta(self):
        nomi = cp._modelli_nomi(["Mario Rossi", "Rossi"])
        firma = "\x0c8Developer ID Application: Mario Rossi (AB12CD34EF)1\x13"
        self.assertEqual(cp.cerca_binario_testo(firma, nomi), [])
        self.assertTrue(cp.cerca_binario_testo(firma + "\x00autore Mario Rossi\x00", nomi))
        self.assertTrue(cp.cerca_binario_testo("Developer ID Application: Mario Rossi", nomi))
        self.assertTrue(cp.cerca_binario_testo("Developer ID Application: Acme, autore Mario Rossi (AB12CD34EF)", nomi))
        self.assertTrue(cp.cerca_binario_testo("Developer ID Application: Acme Mario Rossi (AB12CD34EF)", nomi))

    def test_binari_percorsi_windows_restano_rilevati(self):
        for testo in (r"C:\sq\cargo\registry\src\a.rs", "c:/x/src/main.rs",
                      r"C:\Users\Mario\x", "(D:/a/b.rs", "zzC:/x/src/main.rs",
                      "file:///C:/Users/Mario/x"):
            with self.subTest(testo=testo):
                self.assertTrue(cp.cerca_binario_testo(testo, []))

    def test_il_repo_non_ha_percorsi_locali_ne_nomi_di_persona(self):
        # Con SHIFT_NOMI_PERSONE nell'ambiente di chi lancia il test, cerca anche quei nomi.
        elenco = cp.file_del_repo(cp.ROOT)
        self.assertGreater(len(elenco), 30)
        self.assertEqual(cp.controlla(elenco, cp.ROOT, cp.nomi_da_ambiente()), [])

    def test_trova_i_tre_tipi_di_percorso_anche_con_le_barre_raddoppiate(self):
        with tempfile.TemporaryDirectory() as cartella:
            radice = Path(cartella)
            scrivi(radice, {
                "crates/core/a.json": json.dumps({"p": "/Users/mario/Documents/x"}),
                "crates/core/b.json": json.dumps({"p": "/home/lucia/.config"}),
                "crates/core/c.json": json.dumps({"p": "C:\\Users\\Mario\\AppData"}),
                "packaging/d.json": '{"p": "D:/Users/Rosa/x"}',
                "apps/shiftanything-tauri-proof/frontend/e.js": "const p = '/Users/giulia';",
                "apps/shiftanything-tauri-proof/frontend/f.html": "<p>/home/carlo</p>",
                "apps/shiftanything-tauri-proof/g.json": '{"p": "/Users/anna"}',
            })
            problemi = cp.controlla(cp.file_del_repo(radice), radice, [])
            self.assertEqual(len({p.split(":")[0] for p in problemi}), 7, problemi)
            codice, errori = lancia("--repo", str(radice))
            self.assertEqual(codice, 1)
            for nome in ("mario", "lucia", "Mario", "Rosa", "giulia", "carlo", "anna"):
                self.assertNotIn(nome, errori)  # il rapporto non ripete i nomi trovati

    def test_le_forme_di_percorso_che_sfuggivano(self):
        for testo in ("file:///Users/pampa/Documents/x", "//Users/pampa", "/mnt/c/Users/pampa/x", "/c/Users/pampa", "/users/pampa/x",
                      "/HOME/pampa/x", "/cygdrive/c/Users/pampa/Documents", "%5C%2FUsers%5C%2Fpampa", "%255C%252FUsers%255C%252Fpampa", "C:\\users\\pampa", "c:/USERS/pampa", "C:\\\\Users\\\\pampa",
                      "\\/Users\\/pampa", "\\u002FUsers\\u002Fpampa", "\\u002fUsers\\u002fpampa", "%2FUsers%2Fpampa", "%2fusers%2fpampa",
                      "C%3A%5CUsers%5Cpampa", "/Users/Nicolò/Documents", "/Users/Nicol\\u00f2/Documents", "C:\\Users\\Nicolò\\x",
                      "/home/app.js/cache", "/Users/notes.md", "/home/runner/work/x", "/Users/runner/work/x"):
            self.assertTrue(trovati(testo), testo)

    def test_i_nomi_finti_e_gli_indirizzi_web_non_sono_persone(self):
        for testo in ("/Users/testuser/x", "/Users/a/b", "C:\\Users\\A B\\x", "https://anythingllm.com/images/home/documentchat-poster.webp",
                      "/home/logo.png", "/home/index.html", "C:\\Users\\<nome>\\x", "/Users/<nome>/x", "/Users/$USER/x", "%USERPROFILE%\\x",
                      "/Users/{user}/x", "https://example.com/users/profile", "/usr/home-assistant/x", "C:\\Users\\Public\\Desktop", "/Users/Shared/x"):
            self.assertEqual(trovati(testo), [], testo)

    def test_i_nomi_di_persona_vengono_dall_ambiente_come_parole_intere(self):
        with tempfile.TemporaryDirectory() as cartella:
            radice = Path(cartella)
            scrivi(radice, {"crates/core/a.json": '{"autore": "Maria Bianchi", "altro": "Mariano"}'})
            codice, errori = lancia("--repo", str(radice), nomi="Maria Bianchi")
            self.assertEqual(codice, 1)
            self.assertIn("a.json:1", errori)
            self.assertNotIn("Bianchi", errori)
            self.assertEqual(lancia("--repo", str(radice), nomi="Mari\nPaolo")[0], 0)  # «Mari» non è parola intera
            self.assertEqual(lancia("--repo", str(radice), nomi="Paolo\nmariano")[0], 1)
            self.assertEqual(lancia("--repo", str(radice), nomi="bianchi,Paolo")[0], 1)
            # Anche con le scritture protette dei JSON.
            scrivi(radice, {"crates/core/b.json": '{"x": "Maria\\u0020Bianchi"}'})
            self.assertEqual(lancia("--repo", str(radice), nomi="Maria Bianchi")[0], 1)

    def test_senza_l_elenco_dei_nomi_il_controllo_non_passa(self):
        with tempfile.TemporaryDirectory() as cartella:
            radice = Path(cartella)
            scrivi(radice, {"crates/core/a.json": "{}"})
            for valore in (None, "", "   ", ",\n , "):
                codice, errori = lancia("--repo", str(radice), nomi=valore)
                self.assertEqual(codice, 2, repr(valore))
                self.assertIn(cp.VARIABILE_NOMI, errori)

    def test_i_binari_si_leggono_in_utf8_e_in_utf16le(self):
        pulito = b"\x7fELF" + b"\x00" * 100 + b"/rustc/abc/library/core/src/lib.rs" + b"\xff" * 50
        percorso_in_utf8 = b"\x00\x01zz/Users/pampa/progetti/shift/src/main.rs\x00"  # attaccato ad altre stringhe
        windows_utf16 = "C:\\Users\\Mario\\progetti\\src\\main.rs".encode("utf-16-le")
        nome_utf16 = "Mario Rossi".encode("utf-16-le")
        with tempfile.TemporaryDirectory() as cartella:
            r = Path(cartella)
            scrivi(r, {"pulito.bin": pulito, "utf8.bin": pulito + percorso_in_utf8, "utf16.exe": b"MZ" + pulito + windows_utf16,
                       "utf16-dispari.exe": b"MZ\x00" + windows_utf16, "nome16.exe": b"MZ" + pulito + nome_utf16,
                       "unix16.exe": "/home/pampa/x/y.rs".encode("utf-16-le")})
            self.assertEqual(lancia("--solo-assets", "--file", str(r / "pulito.bin"))[0], 0)
            for nome in ("utf8.bin", "utf16.exe", "utf16-dispari.exe", "nome16.exe", "unix16.exe"):
                codice, errori = lancia("--solo-assets", "--file", str(r / nome))
                self.assertEqual(codice, 1, nome)
                self.assertIn(nome, errori)
                for segreto in ("pampa", "Mario", "progetti", cartella):
                    self.assertNotIn(segreto, errori)
            self.assertIn("UTF-16", lancia("--solo-assets", "--file", str(r / "utf16.exe"))[1])

    def test_i_binari_in_blocchi_non_perdono_un_percorso_a_cavallo(self):
        with tempfile.TemporaryDirectory() as cartella, mock.patch.object(cp, "BLOCCO", 64), mock.patch.object(cp, "SOVRAPPOSIZIONE", 40):
            r = Path(cartella)
            for riempimento in range(50, 80):
                scrivi(r, {"b.bin": b"x" * riempimento + b"/Users/pampa/progetti/src/lib.rs" + b"y" * 30})
                self.assertEqual(lancia("--solo-assets", "--file", str(r / "b.bin"))[0], 1, riempimento)

    def test_gli_archivi_si_aprono_dall_interno(self):
        sporco = b"\x00ab/Users/pampa/progetti/src/main.rs\x00"
        with tempfile.TemporaryDirectory() as cartella:
            r = Path(cartella)
            scrivi(r, {"app.tar.gz": tar_gz({"Sh*ftAnything.app/Contents/MacOS/ShiftAnything": b"\xcf\xfa" + sporco}),
                       "pulito.tar.gz": tar_gz({"a/b": b"niente"}),
                       "portatile.deb": deb({"./usr/bin/shiftanything": sporco}),
                       "pulito.deb": deb({"./usr/bin/shiftanything": b"niente"})})
            with zipfile.ZipFile(r / "win.zip", "w") as z:
                z.writestr("shiftanything.exe", sporco)
            for nome in ("app.tar.gz", "portatile.deb", "win.zip"):
                codice, errori = lancia("--solo-assets", "--file", str(r / nome))
                self.assertEqual(codice, 1, nome)
                self.assertIn("!", errori)  # etichetta: archivio!file
            for nome in ("pulito.tar.gz", "pulito.deb"):
                self.assertEqual(lancia("--solo-assets", "--file", str(r / nome))[0], 0, nome)
            # Un .deb con data.tar.zst: senza zstd il controllo si ferma e lo dice, non salta.
            scrivi(r, {"zst.deb": deb({}, "data.tar.zst", b"\x28\xb5\x2f\xfd finto")})
            with mock.patch.object(cp.shutil, "which", return_value=None):
                codice, errori = lancia("--solo-assets", "--file", str(r / "zst.deb"))
            self.assertEqual(codice, 2)
            self.assertIn("zstd", errori)
            # Un archivio rotto si ferma, non passa.
            scrivi(r, {"rotto.tar.gz": b"non e un archivio"})
            self.assertEqual(lancia("--solo-assets", "--file", str(r / "rotto.tar.gz"))[0], 2)

    def test_la_cartella_di_release_si_controlla_tutta_prima_dell_upload(self):
        with tempfile.TemporaryDirectory() as cartella, tempfile.TemporaryDirectory() as release:
            radice, assets = Path(cartella), Path(release)
            scrivi(radice, {"crates/core/a.json": "{}"})
            scrivi(assets, {"latest.json": '{"url": "https://github.com/o/r/releases/download/v1/x"}', "SHA256SUMS.txt": "abc  x\n",
                            "ShiftAnything-1.0-macos-arm64.dmg": b"dmg\x00compresso", "ShiftAnything.exe": b"MZ"})
            self.assertEqual(lancia("--repo", str(radice), "--assets", str(assets))[0], 0)
            for nome, contenuto in (("ShiftAnything.exe", b"MZ" + "C:\\Users\\Rosa\\b\\main.rs".encode("utf-16-le")),
                                    ("ShiftAnything-1.0-macos-arm64.dmg", b"xx/Users/carlo/b/main.rs\x00"),
                                    ("SHA256SUMS.txt", "/home/anna/x\n"), ("shift-catalog-v2.signed", 'firma\n{"p": "/Users/anna/x"}\n'),
                                    ("note/release-notes.md", "Corretto in /Users/pampa/src/x.rs\n"), ("latest-9BEADA6A.json", '{"p": "\\/Users\\/anna\\/x"}')):
                scrivi(assets, {nome: contenuto})
                codice, errori = lancia("--repo", str(radice), "--assets", str(assets), "--solo-assets")
                self.assertEqual(codice, 1, nome)
                self.assertIn(nome.split("/")[-1], errori)
                self.assertIn("assets/", errori)
                for segreto in ("anna", "carlo", "Rosa", "pampa", cartella, release):
                    self.assertNotIn(segreto, errori)  # nessun percorso assoluto, nessun nome nel rapporto
                (assets / nome).unlink()
            self.assertEqual(lancia("--repo", str(radice), "--assets", str(assets), "--solo-assets")[0], 0)

    def test_catalogo_firmato_e_note_di_release_con_la_seconda_passata(self):
        with tempfile.TemporaryDirectory() as cartella:
            r = Path(cartella)
            scrivi(r, {"shift-catalog-v2.signed": "c2lnbmF0dXJl\n" + json.dumps({"p": "/Users/pampa/x"}) + "\n",
                       "release-notes.md": "## Novità\n- Mario Rossi ha corretto il bug\n", "pulite.md": "## Novità\n- corretto\n"})
            for nome in ("shift-catalog-v2.signed", "release-notes.md"):
                codice, errori = lancia("--solo-assets", "--file", str(r / nome))
                self.assertEqual(codice, 1, nome)
                self.assertIn(nome, errori)
            self.assertEqual(lancia("--solo-assets", "--file", str(r / "pulite.md"))[0], 0)

    def test_il_rapporto_non_scrive_percorsi_assoluti_nemmeno_negli_errori(self):
        with tempfile.TemporaryDirectory() as cartella:
            r = Path(cartella)
            for argomenti in (["--solo-assets", "--assets", str(r / "manca")], ["--solo-assets", "--assets", cartella],
                              ["--solo-assets", "--file", str(r / "manca.bin")]):
                codice, errori = lancia(*argomenti)
                self.assertEqual(codice, 2)
                self.assertNotIn(cartella, errori)
                self.assertNotIn("/", errori.replace("e/o", ""))

    def test_i_file_dell_app_che_prima_non_si_aprivano(self):
        with tempfile.TemporaryDirectory() as cartella:
            r = Path(cartella)
            for nome in ("apps/shiftanything-tauri-proof/frontend/stile.css", "apps/shiftanything-tauri-proof/frontend/media/logo.svg",
                         "apps/shiftanything-tauri-proof/frontend/sotto/cartella/x.mjs", "assets/catalog-media/manifest.json"):
                scrivi(r, {nome: "/* /Users/pampa/progetti/x */"})
                self.assertIn(nome, [p.relative_to(r).as_posix() for p in cp.file_del_repo(r)])
                self.assertEqual(lancia("--repo", str(r))[0], 1, nome)
                (r / nome).unlink()
            self.assertEqual(lancia("--repo", str(r))[0], 0)

    def test_i_percorsi_di_build_del_compilatore_si_trovano_anche_senza_un_nome(self):
        # Quello che c'era nella v0.27.1: C:\\sq\\cargo\\registry su Windows, /home/.../.cargo su Linux, /Users/.../.cargo su Mac.
        sporchi = ["C:\\sq\\cargo\\registry\\src\\index.crates.io-1949cf8c6b5b557f\\aho-corasick-1.1.5\\src\\packed\\pattern.rs",
                   "D:/build/cargo/git/checkouts/tauri-abc/src/lib.rs", "/opt/ci/.cargo/registry/src/index.crates.io-1/x-1.0/src/lib.rs",
                   "C:\\sq\\src\\shiftanything\\crates\\core\\src\\lib.rs", "/Volumes/lavoro/rustup/toolchains/stable/lib/rustlib/src/rust/library/core/src/x.rs"]
        remappati = ["/cargo/registry/src/index.crates.io-1949cf8c6b5b557f/aho-corasick-1.1.5/src/packed/pattern.rs",
                     "/shiftanything/crates/core/src/lib.rs", "/rustc/0123456789abcdef0123456789abcdef01234567/library/core/src/fmt/mod.rs",
                     "/rustup/toolchains/stable/lib/rustlib/src/rust/library/core/src/x.rs", "/build-home/x/lib.rs"]
        with tempfile.TemporaryDirectory() as cartella:
            r = Path(cartella)
            for i, testo in enumerate(sporchi):
                for codifica in ("utf-8", "utf-16-le"):
                    scrivi(r, {f"s{i}.{codifica}.exe": b"MZ\x00" + testo.encode(codifica)})
                    codice, errori = lancia("--solo-assets", "--file", str(r / f"s{i}.{codifica}.exe"), nomi="zzzzqq")
                    self.assertEqual(codice, 1, (testo, codifica))
                    self.assertIn("percorso di build", errori)
                    self.assertNotIn("sq", errori.replace("percorso", ""))  # nessuna parte del percorso nel rapporto
            for i, testo in enumerate(remappati):
                scrivi(r, {f"r{i}.exe": b"MZ\x00panic " + testo.encode() + b"\x00" + testo.encode("utf-16-le")})
                self.assertEqual(lancia("--solo-assets", "--file", str(r / f"r{i}.exe"), nomi="zzzzqq")[0], 0, testo)

    def test_il_setup_nsis_si_apre_con_7z_e_senza_7z_si_ferma(self):
        with tempfile.TemporaryDirectory() as cartella:
            r = Path(cartella)
            # Un finto 7zz: «estrae» scrivendo nella cartella -o un file con il contenuto messo in SETUP_DENTRO.
            scrivi(r, {"bin/7zz": "#!/bin/sh\nfor a in \"$@\"; do case \"$a\" in -o*) d=\"${a#-o}\";; esac; done\n"
                                    "printf '%s' \"$SETUP_DENTRO\" > \"$d/ShiftAnything.exe\"\n",
                       "ShiftAnything-1.0-windows-x64-setup.exe": b"MZ compresso"})
            os.chmod(r / "bin/7zz", 0o755)
            setup = str(r / "ShiftAnything-1.0-windows-x64-setup.exe")
            vecchio = dict(os.environ)
            try:
                os.environ["PATH"] = str(r / "bin") + os.pathsep + os.environ["PATH"]
                os.environ["SETUP_DENTRO"] = "panic C:\\sq\\cargo\\registry\\src\\x-1.0\\src\\lib.rs"
                codice, errori = lancia("--solo-assets", "--file", setup, nomi="zzzzqq")
                self.assertEqual(codice, 1)
                self.assertIn("setup.exe!ShiftAnything.exe", errori)
                os.environ["SETUP_DENTRO"] = "panic /cargo/registry/src/x-1.0/src/lib.rs"
                self.assertEqual(lancia("--solo-assets", "--file", setup, nomi="zzzzqq")[0], 0)
            finally:
                os.environ.clear()
                os.environ.update(vecchio)
            with mock.patch.object(cp.shutil, "which", return_value=None):
                codice, errori = lancia("--solo-assets", "--file", setup, nomi="zzzzqq")
            self.assertEqual(codice, 2)
            self.assertIn("7zz", errori)

    def test_nessun_nome_finto_che_nasconda_un_vero(self):
        # I nomi finti sono solo quelli dei test: il runner di GitHub Actions è un percorso di build e va tolto con il remap.
        self.assertEqual(cp.NOMI_FINTI - {"public", "default", "default user", "all users", "shared"}, {"testuser", "a", "a b"})

    def test_i_nomi_con_spazio_nei_binari_in_utf16_e_utf8(self):
        casi = ["C:\\Users\\Mario Rossi\\AppData\\Local\\ShiftAnything", "/Users/Mario Rossi/Documents/x", "D:\\Users\\Anna Maria De Luca\\x\\y"]
        with tempfile.TemporaryDirectory() as cartella:
            r = Path(cartella)
            for i, testo in enumerate(casi):
                for codifica in ("utf-16-le", "utf-8"):
                    scrivi(r, {f"n{i}.{codifica}.exe": b"MZ\x00zz" + testo.encode(codifica) + b"\x00"})
                    codice, errori = lancia("--solo-assets", "--file", str(r / f"n{i}.{codifica}.exe"), nomi="Pampa")
                    self.assertEqual(codice, 1, (testo, codifica))
                    for segreto in ("Mario", "Rossi", "Anna", "Luca"):
                        self.assertNotIn(segreto, errori)
            # I profili di sistema non sono persone.
            scrivi(r, {"sistema.exe": "C:\\Users\\Public\\Desktop\\x".encode("utf-16-le") + "C:\\Users\\Default User\\AppData\\".encode()})
            self.assertEqual(lancia("--solo-assets", "--file", str(r / "sistema.exe"), nomi="Pampa")[0], 0)

    def test_i_txt_e_gli_altri_file_di_testo_del_frontend_si_leggono(self):
        with tempfile.TemporaryDirectory() as cartella:
            r = Path(cartella)
            for nome in ("fonts/OFL-Inter.txt", "LEGGIMI.md", "mappa.js.map", "x.webmanifest", "dati/a.xml"):
                scrivi(r, {f"apps/shiftanything-tauri-proof/frontend/{nome}": "autore /Users/pampa/progetti\n"})
                self.assertEqual(lancia("--repo", str(r))[0], 1, nome)
                (r / "apps/shiftanything-tauri-proof/frontend" / nome).unlink()
            self.assertEqual(lancia("--repo", str(r))[0], 0)

    def test_note_e_catalogo_in_utf16_le_be_con_e_senza_bom(self):
        # Ticket #514: le note e il catalogo firmato in UTF-16 passavano in UTF-8.
        contenuti = {"release-notes.md": "## Novità\npercorso /Users/pampa/progetti/x\n",
                     "shift-catalog-v2.signed": "firma\n" + json.dumps({"p": "/Users/pampa/x"}) + "\n"}
        for codifica in ("utf-16-le", "utf-16-be"):
            for con_bom in (False, True):
                with tempfile.TemporaryDirectory() as cartella:
                    r = Path(cartella)
                    for nome, testo in contenuti.items():
                        dati = b""
                        if con_bom:
                            dati += b"\xff\xfe" if codifica == "utf-16-le" else b"\xfe\xff"
                        dati += testo.encode(codifica)
                        scrivi(r, {nome: dati})
                        codice, errori = lancia("--solo-assets", "--file", str(r / nome))
                        self.assertEqual(codice, 1, (codifica, con_bom, nome))
                        self.assertIn(nome, errori)
                        self.assertNotIn("pampa", errori)
                    scrivi(r, {"pulite.md": ("## Novità\n- corretto\n").encode(codifica)})
                    self.assertEqual(lancia("--solo-assets", "--file", str(r / "pulite.md"))[0], 0, (codifica, con_bom))

    def test_nomi_con_apostrofo_e_trattino_nei_percorsi_windows(self):
        # Ticket #514: `C:\Users\Mario D'Angelo\...` in UTF-16 si fermava all'apostrofo; il trattino c'era già.
        casi = ["C:\\Users\\Mario D'Angelo\\AppData\\Local", "C:\\Users\\Anne-Marie\\AppData\\Local",
                "C:\\Users\\Mario D’Angelo\\AppData\\Local", "/Users/Mario D'Angelo/Documents/x"]
        with tempfile.TemporaryDirectory() as cartella:
            r = Path(cartella)
            for i, testo in enumerate(casi):
                for codifica in ("utf-8", "utf-16-le", "utf-16-be"):
                    scrivi(r, {f"w{i}.{codifica}.exe": b"MZ\x00zz" + testo.encode(codifica) + b"\x00"})
                    codice, errori = lancia("--solo-assets", "--file", str(r / f"w{i}.{codifica}.exe"), nomi="zzzzqq")
                    self.assertEqual(codice, 1, (testo, codifica))
                    for segreto in ("Mario", "Angelo", "Anne", "Marie"):
                        self.assertNotIn(segreto, errori)
            # Un apostrofo nel testo normale non è un percorso.
            for testo in ("l'utente ha scritto una nota", "l'app si apre", "d'amore e d'accordo"):
                self.assertEqual(trovati(testo), [], testo)
            scrivi(r, {"nota.md": "l'utente ha scritto una nota\n"})
            self.assertEqual(lancia("--solo-assets", "--file", str(r / "nota.md"), nomi="zzzzqq")[0], 0)

    def test_map_webmanifest_csv_senza_barra_finale_si_leggono_come_testo(self):
        # Ticket #514: `.map`, `.webmanifest` e `.csv` si leggevano come binari e senza `/` dopo il nome passavano.
        with tempfile.TemporaryDirectory() as cartella:
            r = Path(cartella)
            for nome, contenuto in (("mappa.js.map", '{"file":"/Users/pampa"}'),
                                    ("x.webmanifest", '{"name":"/Users/pampa"}'),
                                    ("dati.csv", "percorso,/Users/pampa")):
                scrivi(r, {f"apps/shiftanything-tauri-proof/frontend/{nome}": contenuto})
                self.assertEqual(lancia("--repo", str(r), nomi="Mario Rossi")[0], 1, nome)
                (r / "apps/shiftanything-tauri-proof/frontend" / nome).unlink()
            self.assertEqual(lancia("--repo", str(r), nomi="Mario Rossi")[0], 0)

    def test_l_apostrofo_nel_codice_js_non_e_un_percorso(self):
        # Revisione Gemini sulla #523: l'apostrofo vale solo tra due lettere, mai davanti a un operatore.
        for testo in ("'/home/logo.png'+'/api'", "const x = '/home/logo.png' + '/api/v1';"):
            self.assertEqual(trovati(testo), [], testo)
        # Una virgoletta fuori non nasconde un vero percorso dentro la stringa.
        self.assertTrue(trovati("'/Users/pampa'+'/x'"))
        with tempfile.TemporaryDirectory() as cartella:
            r = Path(cartella)
            scrivi(r, {"apps/shiftanything-tauri-proof/frontend/a.js": "fetch('/home/logo.png'+'/api/v1');\n"})
            self.assertEqual(lancia("--repo", str(r), nomi="Mario Rossi")[0], 0)

    def test_l_apostrofo_nei_binari_js_non_e_un_percorso_ma_d_angelo_si(self):
        # Ticket #525 (revisione Gemini della #523, difetto 1): NOME_BIN lasciava
        # l'apostrofo ovunque e '/home/logo.png'+'/api' in un binario diventava un percorso.
        # L'apostrofo vale solo tra due lettere: il codice JS resta codice,
        # C:\Users\Mario D'Angelo\AppData e /Users/Mario D'Angelo/... restano percorsi.
        # Passa da controlla_flusso su un file binario vero. Copre NOME_BIN, UNIX_BIN e WINDOWS_BIN.
        self.assertIsNone(cp.UNIX_BIN.search("'/home/logo.png'+'/api'"), "UNIX_BIN sul codice JS")
        self.assertIsNone(cp.UNIX_BIN.search("fetch('/home/logo.png'+'/api/v1');"), "UNIX_BIN sul codice JS")
        self.assertIsNotNone(re.fullmatch(cp.NOME_BIN, "Mario D'Angelo"), "NOME_BIN con apostrofo tra due lettere")
        self.assertIsNotNone(cp.WINDOWS_BIN.search("C:\\Users\\Mario D'Angelo\\AppData\\"), "WINDOWS_BIN con apostrofo")
        self.assertIsNotNone(cp.UNIX_BIN.search("/Users/Mario D'Angelo/Documents/x"), "UNIX_BIN con apostrofo")
        with tempfile.TemporaryDirectory() as cartella:
            r = Path(cartella)
            js = b"fetch('/home/logo.png'+'/api/v1');"
            unix_vero = b"/Users/Mario D'Angelo/Documents/x"
            windows_vero = b"C:\\Users\\Mario D'Angelo\\AppData\\Local"
            non_testo = b"\x7fELF\x00\xff\x00\xfe" * 8
            scrivi(r, {"misto.exe": b"MZ\x00" + non_testo + js + b"\x00\xff\x01\x02" * 4 + unix_vero + b"\x00\xff"
                       + windows_vero + b"\x00\xff\xfe"})
            modelli = cp._modelli_nomi(["zzzzqq"])
            with (r / "misto.exe").open("rb") as flusso:
                problemi = cp.controlla_flusso(flusso, "misto.exe", modelli)
            unix = [p for p in problemi if "percorso /Users o /home" in p]
            windows = [p for p in problemi if "percorso C:" in p]
            self.assertEqual(len(unix), 1, problemi)  # solo /Users/Mario D'Angelo/..., non il codice JS
            self.assertTrue(windows, problemi)  # C:\Users\Mario D'Angelo\AppData si trova
            for segreto in ("Mario", "Angelo", "logo", cartella):
                self.assertNotIn(segreto, "\n".join(problemi))
            # Solo il codice JS tra byte non di testo: il binario e pulito.
            scrivi(r, {"pulito.exe": b"MZ\x00" + non_testo + js + b"\x00\xff\x01\x02"})
            with (r / "pulito.exe").open("rb") as flusso:
                self.assertEqual(cp.controlla_flusso(flusso, "pulito.exe", modelli), [])

    def test_un_nul_in_un_file_di_testo_non_nasconde_il_percorso(self):
        # Revisione Gemini sulla #523: si cerca in UTF-8 e UTF-16 LE/BE, non in una sola decodifica.
        with tempfile.TemporaryDirectory() as cartella:
            r = Path(cartella)
            scrivi(r, {"nota.md": b"ini\x00/Users/pampa/progetti\n"})
            codice, errori = lancia("--solo-assets", "--file", str(r / "nota.md"))
            self.assertEqual(codice, 1)
            self.assertIn("nota.md", errori)
            self.assertNotIn("pampa", errori)

    def test_si_cerca_in_tutte_le_decodifiche(self):
        # Revisione Gemini sulla #523: un file misto UTF-8 e UTF-16 BE si trova in entrambe le letture.
        with tempfile.TemporaryDirectory() as cartella:
            r = Path(cartella)
            scrivi(r, {"mista.md": "visto /Users/pampa/qui\n".encode() + "fatto /home/anna/li\n".encode("utf-16-be")})
            codice, errori = lancia("--solo-assets", "--file", str(r / "mista.md"))
            self.assertEqual(codice, 1)
            self.assertIn("mista.md:1: percorso", errori)
            self.assertIn("mista.md:2: percorso", errori)
            self.assertNotIn("pampa", errori)

    def test_i_nomi_dell_elenco_si_trovano_anche_in_utf16(self):
        # Revisione Gemini sulla #523: i nomi si cercano in UTF-16 LE e BE, nei binari e nei file di testo.
        with tempfile.TemporaryDirectory() as cartella:
            r = Path(cartella)
            for codifica in ("utf-16-le", "utf-16-be"):
                scrivi(r, {f"n-{codifica}.exe": b"MZ\x00zz" + "fatto da Mario Rossi".encode(codifica) + b"\x00"})
                codice, errori = lancia("--solo-assets", "--file", str(r / f"n-{codifica}.exe"), nomi="Mario Rossi")
                self.assertEqual(codice, 1, codifica)
                self.assertNotIn("Rossi", errori)
                scrivi(r, {f"nota-{codifica}.md": "fatto da Mario Rossi\n".encode(codifica)})
                codice, errori = lancia("--solo-assets", "--file", str(r / f"nota-{codifica}.md"), nomi="Mario Rossi")
                self.assertEqual(codice, 1, codifica)
                self.assertNotIn("Rossi", errori)
            # Un file misto UTF-8 e UTF-16 BE: si trovano i nomi di entrambe le letture.
            scrivi(r, {"nomi.md": "di Mario Rossi\n".encode() + "di Anna Bianchi\n".encode("utf-16-be")})
            codice, errori = lancia("--solo-assets", "--file", str(r / "nomi.md"), nomi="Mario Rossi,Anna Bianchi")
            self.assertEqual(codice, 1)
            self.assertIn("nomi.md:1: nome", errori)
            self.assertIn("nomi.md:2: nome", errori)

    def test_i_percorsi_di_build_con_apostrofo_si_trovano(self):
        # Revisione Gemini sulla #523: `C:\Users\Mario D'Angelo\.cargo\...` è comunque un percorso di build.
        sporco = "C:\\Users\\Mario D'Angelo\\.cargo\\registry\\src\\x-1.0\\src\\lib.rs"
        with tempfile.TemporaryDirectory() as cartella:
            r = Path(cartella)
            for codifica in ("utf-8", "utf-16-le"):
                scrivi(r, {f"b-{codifica}.exe": b"MZ\x00" + sporco.encode(codifica)})
                codice, errori = lancia("--solo-assets", "--file", str(r / f"b-{codifica}.exe"), nomi="zzzzqq")
                self.assertEqual(codice, 1, codifica)
                self.assertIn("percorso di build", errori)
                self.assertNotIn("Angelo", errori)


@unittest.skipUnless(shutil.which("bash"), "serve bash")
class TestRemap(unittest.TestCase):
    def bash(self, comando, ambiente=None):
        env = {"PATH": os.environ["PATH"], "HOME": "/home/quellochecompila", "CARGO_HOME": "/home/quellochecompila/.cargo",
               "RUSTUP_HOME": "/opt/rustup-di-prova", **(ambiente or {})}
        return subprocess.run(["bash", "-c", comando], env=env, capture_output=True, text=True, check=False, cwd=RADICE)

    def test_remap_paths_mette_il_sorgente_cargo_e_rustup_con_l_ordine_giusto(self):
        r = self.bash('. packaging/remap-paths.sh; printf "%s" "$RUSTFLAGS"')
        self.assertEqual(r.returncode, 0, r.stderr)
        flags = r.stdout.split()
        self.assertIn(f"--remap-path-prefix={RADICE}=/shiftanything", flags)
        self.assertIn("--remap-path-prefix=/home/quellochecompila/.cargo=/cargo", flags)
        self.assertIn("--remap-path-prefix=/opt/rustup-di-prova=/rustup", flags)
        # rustc applica l'ultima regola che corrisponde: la home (la più generica) viene prima delle altre.
        self.assertLess(flags.index("--remap-path-prefix=/home/quellochecompila=/build-home"), flags.index(f"--remap-path-prefix={RADICE}=/shiftanything"))
        # Due volte non si ripete, e le flag già presenti restano.
        due = self.bash('RUSTFLAGS="-C target-cpu=native"; . packaging/remap-paths.sh; . packaging/remap-paths.sh; printf "%s" "$RUSTFLAGS"')
        self.assertTrue(due.stdout.startswith("-C target-cpu=native "))
        self.assertEqual(due.stdout.count(f"--remap-path-prefix={RADICE}="), 1)

    def test_un_binario_con_il_percorso_del_sorgente_non_si_impacchetta(self):
        with tempfile.TemporaryDirectory() as cartella:
            sporco, pulito = Path(cartella) / "sporco", Path(cartella) / "pulito"
            sporco.write_bytes(b"\x00panic at " + str(RADICE).encode() + b"/src/main.rs\x00")
            pulito.write_bytes(b"\x00panic at /shiftanything/src/main.rs\x00")
            self.assertEqual(self.bash(f'. packaging/remap-paths.sh; shift_check_no_source_path "{sporco}"').returncode, 1)
            self.assertEqual(self.bash(f'. packaging/remap-paths.sh; shift_check_no_source_path "{pulito}"').returncode, 0)

    def test_le_build_e_gli_script_di_release_usano_remap_e_controllo(self):
        leggi = lambda p: (RADICE / p).read_text(encoding="utf-8")
        self.assertIn("shift_check_no_source_path", leggi("packaging/macos/local-app.sh"))
        self.assertIn("shift_check_no_source_path", leggi("packaging/linux/local-deb.sh"))
        self.assertIn("remap-paths.sh", leggi("packaging/macos/README.md"))
        ps1 = leggi("packaging/windows/release-nsis.ps1")
        self.assertIn("--remap-path-prefix", ps1)
        self.assertIn("SHIFT_NOMI_PERSONE", ps1)
        self.assertIn("controllo_percorsi_personali.py", ps1)
        sh = leggi("packaging/package-tauri-updater.sh")
        self.assertIn('--file "$work/extracted/$app_name/Contents/MacOS/ShiftAnything"', sh)
        self.assertIn('--file "$work/linux-shiftanything"', sh)
        self.assertIn("remap-paths.sh", leggi("packaging/RELEASE.md"))
        self.assertIn("pubblica-release.sh", leggi("packaging/RELEASE.md"))
        self.assertIn("pubblica-release.sh", leggi("docs/catalogo-remoto.md"))
        self.assertNotRegex(leggi("docs/catalogo-remoto.md"), r"(?m)^gh release (create|upload)")  # non si carica più a mano



class TestPubblicaRelease(unittest.TestCase):
    """Lo script che pubblica, lanciato davvero con file finti e un `gh` finto: se il controllo non c'è, il `gh` finto viene chiamato."""
    SCRIPT = str(RADICE / "packaging" / "pubblica-release.sh")
    COMMIT = "a" * 40

    def preparazione(self, tmp, assets, note="## Novità\n- corretto un difetto\n", catalogo=None):
        tmp = Path(tmp)
        scrivi(tmp, {"gh-finto": "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$GH_LOG\"\n[ \"$1 $2\" = 'release view' ] && exit \"${GH_VIEW:-0}\"\nexit 0\n",
                     "assets/placeholder.txt": "x\n", "note.md": note})
        os.chmod(tmp / "gh-finto", 0o755)
        for nome, contenuto in (assets or {}).items():
            scrivi(tmp / "assets", {nome: contenuto})
        for nome, contenuto in (catalogo or {}).items():
            scrivi(tmp, {nome: contenuto})
        return {**os.environ, "SHIFT_GH": str(tmp / "gh-finto"), "GH_LOG": str(tmp / "gh.log"), "SHIFT_NOMI_PERSONE": NOMI}

    def lancia_script(self, ambiente, *argomenti):
        return subprocess.run([self.SCRIPT, *argomenti], env=ambiente, capture_output=True, text=True, check=False)

    def gh_chiamato(self, tmp):
        log = Path(tmp) / "gh.log"
        return log.read_text(encoding="utf-8").splitlines() if log.is_file() else []

    def test_una_release_pulita_arriva_a_gh_con_bozza_commit_e_note(self):
        with tempfile.TemporaryDirectory() as t:
            ambiente = self.preparazione(t, {"latest.json": "{}", "SHA256SUMS.txt": "abc  x\n"})
            r = self.lancia_script(ambiente, "release", "v0.27.2", str(Path(t) / "assets"), str(Path(t) / "note.md"), self.COMMIT)
            self.assertEqual(r.returncode, 0, r.stderr)
            chiamate = self.gh_chiamato(t)
            self.assertEqual(len(chiamate), 1)
            self.assertTrue(chiamate[0].startswith(f"release create v0.27.2 --draft --target {self.COMMIT} --title"), chiamate[0])
            self.assertIn("--notes-file", chiamate[0])
            self.assertIn("latest.json", chiamate[0])

    def test_un_percorso_nelle_note_nel_catalogo_o_nei_file_ferma_tutto_prima_di_gh(self):
        sporco = {"note": "## Novità\n- corretto in /Users/pampa/progetti/shift/src/x.rs\n", "catalogo": 'firma\n{"p": "C:\\\\Users\\\\Mario\\\\x"}\n',
                  "file": "C:\\Users\\Mario Rossi\\AppData\\Local".encode("utf-16-le")}
        with tempfile.TemporaryDirectory() as t:
            tmp = Path(t)
            # Le note.
            ambiente = self.preparazione(t, {"latest.json": "{}"}, note=sporco["note"])
            r = self.lancia_script(ambiente, "release", "v0.27.2", str(tmp / "assets"), str(tmp / "note.md"), self.COMMIT)
            self.assertNotEqual(r.returncode, 0)
            self.assertEqual(self.gh_chiamato(t), [])
            self.assertIn("note.md", r.stderr)
            self.assertNotIn("pampa", r.stderr)
            # Un file della cartella (anche un binario con il nome in UTF-16, con lo spazio).
            ambiente = self.preparazione(t, {"setup.exe": b"MZ\x00" + sporco["file"]}, note="pulite\n")
            r = self.lancia_script(ambiente, "release", "v0.27.2", str(tmp / "assets"), str(tmp / "note.md"), self.COMMIT)
            self.assertNotEqual(r.returncode, 0)
            self.assertEqual(self.gh_chiamato(t), [])
            # Il catalogo firmato.
            ambiente = self.preparazione(t, {}, catalogo={"shift-catalog-v2.signed": sporco["catalogo"]})
            r = self.lancia_script(ambiente, "catalogo", str(tmp / "shift-catalog-v2.signed"))
            self.assertNotEqual(r.returncode, 0)
            self.assertEqual(self.gh_chiamato(t), [])
            self.assertIn("shift-catalog-v2.signed", r.stderr)

    def test_il_feed_leggero_si_carica_con_l_indice_per_ultimo(self):
        with tempfile.TemporaryDirectory() as t:
            tmp = Path(t)
            ambiente = self.preparazione(t, {}, catalogo={"f.signed": "firma\n{}\n", "f.signed.gz": "gz", "f.indice.json": "{}\n"})
            r = self.lancia_script(ambiente, "catalogo", str(tmp / "f.signed"), str(tmp / "f.signed.gz"), str(tmp / "f.indice.json"))
            self.assertEqual(r.returncode, 0, r.stderr)
            caricamenti = [riga for riga in self.gh_chiamato(t) if riga.startswith("release upload")]
            self.assertEqual(len(caricamenti), 2)
            self.assertIn("f.signed.gz", caricamenti[0])
            self.assertNotIn("indice", caricamenti[0])
            self.assertIn("f.indice.json", caricamenti[1])

    def test_il_catalogo_pulito_si_carica_e_la_release_catalogo_si_crea_se_manca(self):
        with tempfile.TemporaryDirectory() as t:
            ambiente = {**self.preparazione(t, {}, catalogo={"shift-catalog-v1.signed": "firma\n{}\n", "shift-catalog-v2.signed": "firma\n{}\n"}), "GH_VIEW": "1"}
            r = self.lancia_script(ambiente, "catalogo", str(Path(t) / "shift-catalog-v1.signed"), str(Path(t) / "shift-catalog-v2.signed"))
            self.assertEqual(r.returncode, 0, r.stderr)
            chiamate = self.gh_chiamato(t)
            self.assertEqual([c.split(" catalogo")[0] for c in chiamate], ["release view", "release create", "release upload"])
            self.assertTrue(chiamate[2].endswith("--clobber"))

    def test_ogni_chiamata_a_gh_passa_il_repository_esplicito(self):
        """#636: senza `--repo`, in un clone con un altro remote `gh` pubblicherebbe sul repository sbagliato."""
        def repo_di(chiamata):
            parti = chiamata.split()
            return parti[parti.index("--repo") + 1] if "--repo" in parti else None
        with tempfile.TemporaryDirectory() as t:
            tmp = Path(t)
            ambiente = {**self.preparazione(t, {"latest.json": "{}"}, catalogo={"shift-catalog-v1.signed": "firma\n{}\n"}), "GH_VIEW": "1"}
            ambiente.pop("SHIFT_REPO", None)
            self.assertEqual(self.lancia_script(ambiente, "release", "v0.27.2", str(tmp / "assets"), str(tmp / "note.md"), self.COMMIT).returncode, 0)
            self.assertEqual(self.lancia_script(ambiente, "catalogo", str(tmp / "shift-catalog-v1.signed")).returncode, 0)
            chiamate = self.gh_chiamato(t)
            self.assertEqual(len(chiamate), 4, chiamate)  # release create, view, create, upload
            for c in chiamate:
                self.assertEqual(repo_di(c), "pampa-stack/shiftanything", c)
            # Un altro valore, scelto da chi lancia, arriva a tutte le chiamate.
            (tmp / "gh.log").unlink()
            ambiente["SHIFT_REPO"] = "altro/repo"
            self.assertEqual(self.lancia_script(ambiente, "catalogo", str(tmp / "shift-catalog-v1.signed")).returncode, 0)
            self.assertEqual({repo_di(c) for c in self.gh_chiamato(t)}, {"altro/repo"})

    def test_senza_l_elenco_dei_nomi_non_si_pubblica_niente(self):
        with tempfile.TemporaryDirectory() as t:
            ambiente = self.preparazione(t, {"latest.json": "{}"})
            for valore in (None, "", "  "):
                if valore is None:
                    ambiente.pop("SHIFT_NOMI_PERSONE", None)
                else:
                    ambiente["SHIFT_NOMI_PERSONE"] = valore
                r = self.lancia_script(ambiente, "release", "v0.27.2", str(Path(t) / "assets"), str(Path(t) / "note.md"), self.COMMIT)
                self.assertNotEqual(r.returncode, 0, repr(valore))
                self.assertEqual(self.gh_chiamato(t), [], repr(valore))

    def test_argomenti_sbagliati_si_fermano_prima_di_gh(self):
        with tempfile.TemporaryDirectory() as t:
            ambiente = self.preparazione(t, {"latest.json": "{}"})
            note, cartella = str(Path(t) / "note.md"), str(Path(t) / "assets")
            for argomenti in ([], ["boh"], ["release", "v0.27.2"], ["release", "0.27.2", cartella, note, self.COMMIT],
                              ["release", "v0.27.2", cartella, note, "abc"], ["catalogo"], ["catalogo", note]):
                self.assertNotEqual(self.lancia_script(ambiente, *argomenti).returncode, 0, argomenti)
            self.assertEqual(self.gh_chiamato(t), [])


if __name__ == "__main__":
    unittest.main()
