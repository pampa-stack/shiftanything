"""9 dic (ordine di Pampa): nessun testo mostrato dice «Verificata», «Non verificata», «Installabile» e le loro traduzioni.

La garanzia è il controllo automatico degli script: al massimo una riga «Controllata in automatico», oppure niente. I dati interni
(verified-platforms.json, verified-versions.json, auto-checked-platforms.json, ricevute) e gli identificativi nel codice restano:
qui si guarda solo ciò che l'utente legge (interfaccia Tauri, cataloghi i18n del launcher, pagine generate, note di rilascio, README).

    python3 -m unittest tools.tests.test_etichette_assenti
"""

import re
import subprocess
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
FRONTEND = ROOT / "apps" / "shiftanything-tauri-proof" / "frontend"
I18N = ROOT / "crates" / "ui-egui" / "src" / "i18n"

# Le parole dell'ordine, in italiano e in inglese (e «Installable», che è la traduzione di «Installabile»).
LABEL = re.compile(r"verified|unverified|verificat[aeio]\b|installabil|installable", re.IGNORECASE)
# Nel testo scritto a mano della pagina il termine compare nel mezzo di frasi sulle app di terzi («scoperte verificate»,
# «plugin installabili»): lì descrive quell'app, non è un'etichetta nostra. Un'etichetta nostra inizia il testo o l'attributo.
LABEL_AT_START = re.compile(r"(?:>|\"|')\s*(?:Non verificat|Verificat|Installabil|Unverified|Verified|Installable|Not verified)", re.IGNORECASE)

# Le chiavi inglesi che c'erano prima e non devono tornare in nessun catalogo.
REMOVED_KEYS = [
    "Installable",
    "Unverified",
    "Control unverified",
    "No verified evidence",
    "Last verified: {ago}",
    "Previous verified result is stale. Check again before installing.",
    "{latest} has no verified package for this system yet.",
    "Only verified, isolated builds are installable. Turning this off never deletes installed copies or their data.",
]


def code_without_comments(path):
    text = path.read_text(encoding="utf-8")
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return "\n".join(line for line in text.splitlines() if not line.lstrip().startswith("//"))


class NoLabelsInWhatTheUserReads(unittest.TestCase):
    def test_the_pages_scripts_and_styles_of_the_tauri_app_carry_no_label(self):
        for name in ("cards.js", "native.js", "numbers.js", "discoveries.js", "activity.js", "shifter.js", "catalog.js", "creator.js", "design.css", "proof.css"):
            code = code_without_comments(FRONTEND / name)
            literals = re.findall(r"'((?:[^'\\\n]|\\.)*)'|\"((?:[^\"\\\n]|\\.)*)\"|`((?:[^`\\]|\\.)*)`", code)
            shown = [text for group in literals for text in group if text]
            # A lowercase word with no space is an identifier (the proof state `unverified`, `verified_installs`), not text the user reads.
            shown = [text for text in shown if not re.fullmatch(r"[a-z_.\-]+", text) and LABEL.search(text)]
            self.assertEqual(shown, [], f"{name} shows a label")

    def test_the_generated_pages_start_no_text_or_attribute_with_a_label(self):
        for name in ("it.html", "en.html", "index.html"):
            page = (FRONTEND / name).read_text(encoding="utf-8")
            self.assertEqual(LABEL_AT_START.findall(page), [], name)

    def test_the_section_generator_writes_no_label(self):
        text = (ROOT / "tools" / "sezioni_tauri.py").read_text(encoding="utf-8")
        self.assertNotIn("Criteri verificati", text)
        self.assertNotIn("Verified criteria", text)

    def test_the_launcher_catalogs_have_no_label_in_the_english_key_or_the_italian_text(self):
        for tsv in sorted(I18N.glob("*.tsv")):
            for number, line in enumerate(tsv.read_text(encoding="utf-8").splitlines(), 1):
                if line.startswith("#") or not line.strip():
                    continue
                _, key, *translation = line.split("\t")
                self.assertIsNone(LABEL.search(key), f"{tsv.name}:{number} {key}")
                if tsv.name == "it.tsv":
                    self.assertIsNone(LABEL.search("\t".join(translation)), f"it.tsv:{number} {translation}")

    def test_the_removed_rows_are_in_no_catalog_in_any_language(self):
        for tsv in sorted(I18N.glob("*.tsv")):
            keys = {line.split("\t")[1] for line in tsv.read_text(encoding="utf-8").splitlines() if line.count("\t") >= 2 and not line.startswith("#")}
            for key in REMOVED_KEYS:
                self.assertNotIn(key, keys, f"{tsv.name}: {key}")

    def test_no_text_of_the_launcher_code_is_a_label(self):
        # tl!("...") and the strings the tests look for in the launcher sources.
        for path in sorted((ROOT / "crates" / "ui-egui" / "src").glob("*.rs")):
            for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
                for literal in re.findall(r'tl!\("([^"]*)"\)', line):
                    self.assertIsNone(LABEL.search(literal), f"{path.name}:{number} {literal}")

    def test_the_readmes_and_the_release_notes_name_no_label(self):
        for name in ("README.md", "README.it.md"):
            text = (ROOT / name).read_text(encoding="utf-8")
            self.assertEqual([line for line in text.splitlines() if re.search(r"Installabil|Installable|[Vv]erified (packages|list)|pacchett\w* verificat", line)], [], name)
        source = (ROOT / "packaging" / "release-notes.py").read_text(encoding="utf-8")
        printed = "\n".join(line for line in source.splitlines() if "print(" in line)
        self.assertIsNone(LABEL.search(printed.replace("verified-", "")), printed)

    def test_the_filter_is_called_by_what_it_does(self):
        script = (FRONTEND / "catalog.js").read_text(encoding="utf-8")
        self.assertIn("'Si installano qui' : 'Can be installed here'", script)
        self.assertNotIn("Installabili qui", script)


if __name__ == "__main__":
    unittest.main()
