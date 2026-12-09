"""Nessun percorso locale né nome di persona nei file che finiscono nell'app o nella release (#497).

    python3 -m unittest tools.tests.test_percorsi_personali  (da radice)

Il primo test guarda il repo vero; con SHIFT_NOMI_PERSONE nell'ambiente cerca anche quei nomi (l'elenco non sta nel repo).
Gli altri provano il controllo su file piantati in una cartella temporanea, con nomi inventati.
"""
import contextlib
import importlib.util
import io
import json
import os
import tempfile
import unittest
from pathlib import Path

PERCORSO = Path(__file__).resolve().parents[1] / "controllo_percorsi_personali.py"
spec = importlib.util.spec_from_file_location("controllo_percorsi_personali", PERCORSO)
cp = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cp)


def repo_finto(radice: Path, file: dict[str, str]) -> None:
    for nome, testo in file.items():
        (radice / nome).parent.mkdir(parents=True, exist_ok=True)
        (radice / nome).write_text(testo, encoding="utf-8")


def lancia(*argomenti, nomi=None):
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


class TestPercorsiPersonali(unittest.TestCase):
    def test_il_repo_non_ha_percorsi_locali_ne_nomi_di_persona(self):
        # Con SHIFT_NOMI_PERSONE nell'ambiente di chi lancia il test, cerca anche quei nomi.
        problemi = cp.controlla(cp.file_del_repo(cp.ROOT), cp.ROOT, cp.nomi_da_ambiente())
        self.assertEqual(problemi, [])
        self.assertGreater(len(cp.file_del_repo(cp.ROOT)), 20)  # il controllo legge davvero i file

    def test_trova_i_tre_tipi_di_percorso_anche_con_le_barre_raddoppiate(self):
        with tempfile.TemporaryDirectory() as cartella:
            radice = Path(cartella)
            repo_finto(radice, {
                "crates/core/a.json": json.dumps({"p": "/Users/mario/Documents/x"}),
                "crates/core/b.json": json.dumps({"p": "/home/lucia/.config"}),
                "crates/core/c.json": json.dumps({"p": "C:\\Users\\Mario\\AppData"}),  # nel file: C:\\Users\\Mario
                "packaging/d.json": '{"p": "D:/Users/Rosa/x"}',
                "apps/shiftanything-tauri-proof/frontend/e.js": "const p = '/Users/giulia';",
                "apps/shiftanything-tauri-proof/frontend/f.html": "<p>/home/carlo</p>",
                "apps/shiftanything-tauri-proof/g.json": '{"p": "/Users/anna"}',
            })
            problemi = cp.controlla(cp.file_del_repo(radice), radice, [])
            trovati = {p.split(":")[0] for p in problemi}
            self.assertEqual(len(trovati), 7, problemi)
            codice, errori = lancia("--repo", str(radice))
            self.assertEqual(codice, 1)
            for nome in ("mario", "lucia", "Mario", "Rosa", "giulia", "carlo", "anna"):
                self.assertNotIn(nome, errori)  # il rapporto non ripete i nomi trovati

    def test_i_nomi_finti_dei_test_e_gli_indirizzi_web_non_sono_persone(self):
        with tempfile.TemporaryDirectory() as cartella:
            radice = Path(cartella)
            repo_finto(radice, {"crates/core/a.json": json.dumps({
                "a": "/Users/testuser/x", "b": "/home/runner/work", "c": "/Users/a/b", "d": "C:\\Users\\A B\\x",
                "e": "https://anythingllm.com/images/home/documentchat-poster.webp", "f": "/home/logo.png",
                "g": "C:\\Users\\<nome>\\x", "h": "/Users/<nome>/x", "i": "/Users/$USER/x", "l": "%USERPROFILE%\\x"})})
            self.assertEqual(cp.controlla(cp.file_del_repo(radice), radice, []), [])

    def test_i_nomi_di_persona_vengono_dall_ambiente_come_parole_intere(self):
        with tempfile.TemporaryDirectory() as cartella:
            radice = Path(cartella)
            repo_finto(radice, {"crates/core/a.json": '{"autore": "Maria Bianchi", "altro": "Mariano"}'})
            codice, _ = lancia("--repo", str(radice))
            self.assertEqual(codice, 0)  # senza elenco non c'è niente da cercare
            codice, errori = lancia("--repo", str(radice), nomi="Maria Bianchi")
            self.assertEqual(codice, 1)
            self.assertIn("a.json:1", errori)
            self.assertNotIn("Bianchi", errori)
            codice, _ = lancia("--repo", str(radice), nomi="Mari\nPaolo")  # «Mari» non è parola intera di «Maria» né «Mariano»
            self.assertEqual(codice, 0)
            codice, _ = lancia("--repo", str(radice), nomi="Paolo\nmariano")  # a capo e minuscole valgono
            self.assertEqual(codice, 1)
            codice, _ = lancia("--repo", str(radice), nomi="bianchi,Paolo")
            self.assertEqual(codice, 1)

    def test_la_cartella_di_release_si_controlla_prima_dell_upload(self):
        with tempfile.TemporaryDirectory() as cartella, tempfile.TemporaryDirectory() as release:
            radice, assets = Path(cartella), Path(release)
            repo_finto(radice, {"crates/core/a.json": "{}"})
            repo_finto(assets, {
                "latest.json": '{"url": "https://github.com/o/r/releases/download/v1/x"}',
                "latest-9BEADA6A1F5971CC.json": '{"note": "firmato da /Users/mario"}',
                "counts.json": "{}", "SHA256SUMS.txt": "abc  x\n", "shift-catalog-v2.signed": "firma\n{}\n",
            })
            codice, errori = lancia("--repo", str(radice), "--assets", str(assets))
            self.assertEqual(codice, 1)
            self.assertIn("latest-9BEADA6A1F5971CC.json:1", errori)
            for nome, testo in (("counts.json", "C:\\\\Users\\\\Rosa"), ("SHA256SUMS.txt", "/home/carlo/x\n"),
                                ("shift-catalog-v2.signed", "firma\n{\"p\": \"/Users/anna/x\"}\n")):
                (assets / "latest-9BEADA6A1F5971CC.json").write_text("{}", encoding="utf-8")
                (assets / nome).write_text(testo, encoding="utf-8")
                codice, errori = lancia("--repo", str(radice), "--assets", str(assets), "--solo-assets")
                self.assertEqual(codice, 1, nome)
                self.assertIn(nome, errori)
                (assets / nome).write_text("{}", encoding="utf-8")
            codice, _ = lancia("--repo", str(radice), "--assets", str(assets), "--solo-assets")
            self.assertEqual(codice, 0)
            # Una cartella che non c'è, o senza nessun file da controllare, non passa in silenzio.
            self.assertEqual(lancia("--repo", str(radice), "--assets", str(assets / "manca"))[0], 2)
            with tempfile.TemporaryDirectory() as vuota:
                self.assertEqual(lancia("--repo", str(radice), "--assets", vuota)[0], 2)


if __name__ == "__main__":
    unittest.main()
