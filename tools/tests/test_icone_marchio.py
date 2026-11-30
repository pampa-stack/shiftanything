"""Offline: nessuna icona dei pacchetti nasce dal marchio «A» di ArtCraft (#138).

`docs/brand/LICENSE-brand.txt` ammette quel marchio solo identico e solo dentro ArtCraft Launcher; i pacchetti di
Sh*ftAnything portano l'icona di Sh*ftAnything (`assets/shiftanything/icon.png`, ATTRIBUTION.md). Si legge solo
la repo: niente rete, nessuna libreria oltre la libreria standard.
"""

import hashlib
import json
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
ICONE = ROOT / "assets/app-icon"
SORGENTE = "assets/shiftanything/icon.png"
VIETATE = json.loads((ROOT / "tools/icone-artcraft-vietate.json").read_text(encoding="utf-8"))
# Dove può stare un file icona che un pacchetto porta: la nostra icona, le sue copie ridimensionate, le icone di Tauri.
CARTELLE_AMMESSE = ("assets/app-icon/", "assets/shiftanything/", "apps/shiftanything-tauri-proof/icons/")
PNG, FINE_PNG = b"\x89PNG\r\n\x1a\n", b"IEND\xaeB`\x82"


def sha(dati):
    return hashlib.sha256(dati).hexdigest()


def fotogrammi(dati):
    """I PNG dentro un .ico o un .icns (e il file stesso, se è un PNG)."""
    trovati, inizio = [], 0
    while (a := dati.find(PNG, inizio)) != -1:
        b = dati.find(FINE_PNG, a)
        if b == -1:
            break
        trovati.append(dati[a : b + len(FINE_PNG)])
        inizio = b + len(FINE_PNG)
    return trovati


def icone_dei_pacchetti():
    """Ogni file icona che un pacchetto porta oggi: la cartella dell'app, quella di Sh*ftAnything e quella di Tauri."""
    cartelle = [ICONE, ROOT / "assets/shiftanything", ROOT / "apps/shiftanything-tauri-proof/icons"]
    return sorted(p for c in cartelle for p in c.rglob("*") if p.is_file() and p.suffix in {".png", ".svg", ".ico", ".icns"})


def riferimenti_a_icone():
    """I file icona che i pacchetti nominano: exe di Windows, MSI e finestra Tauri (percorsi dentro la repo)."""
    trovati = []
    build = (ROOT / "apps/artcraft-launcher/build.rs").read_text(encoding="utf-8")
    trovati += [("apps/artcraft-launcher", p) for p in re.findall(r'set_icon\("([^"]+)"\)', build)]
    politica = json.loads((ROOT / "packaging/windows/install-policy.json").read_text(encoding="utf-8"))
    trovati.append((".", politica["icon"]))
    for nome in sorted((ROOT / "apps/shiftanything-tauri-proof").glob("tauri*.json")):
        configurazione = json.loads(nome.read_text(encoding="utf-8"))
        trovati += [("apps/shiftanything-tauri-proof", p) for p in (configurazione.get("bundle") or {}).get("icon", [])]
    return trovati


class IconeMarchioTests(unittest.TestCase):
    def test_the_app_icons_are_the_ones_made_from_our_icon(self):
        manifest = json.loads((ICONE / "SOURCE.json").read_text(encoding="utf-8"))
        self.assertEqual(manifest["source"], SORGENTE)
        self.assertEqual(manifest["source_sha256"], sha((ROOT / SORGENTE).read_bytes()))
        presenti = {str(p.relative_to(ROOT)): sha(p.read_bytes()) for p in ICONE.rglob("*") if p.is_file() and p.suffix in {".png", ".svg", ".ico", ".icns"}}
        # Un file in più o uno cambiato a mano si vede: si rigenera con packaging/icons.sh.
        self.assertEqual(manifest["files"], presenti)

    def test_no_package_icon_is_a_rendering_of_the_artcraft_mark(self):
        file_vietati = set(VIETATE["file"].values())
        frames_vietati = set(VIETATE["fotogrammi"].values())
        icone = icone_dei_pacchetti()
        self.assertTrue(icone)
        for percorso in icone:
            dati = percorso.read_bytes()
            nome = str(percorso.relative_to(ROOT))
            self.assertNotIn(sha(dati), file_vietati, f"{nome} è identico a un'icona nata dal marchio di ArtCraft")
            for fotogramma in fotogrammi(dati):
                self.assertNotIn(sha(fotogramma), frames_vietati | file_vietati, f"{nome} contiene un'icona nata dal marchio di ArtCraft")

    def test_the_packages_name_only_our_icon_files(self):
        riferimenti = riferimenti_a_icone()
        self.assertGreaterEqual(len(riferimenti), 4, "exe di Windows, MSI e le icone di Tauri")
        for base, relativo in riferimenti:
            percorso = (ROOT / base / relativo).resolve()
            self.assertTrue(percorso.is_file(), f"{relativo} non esiste")
            nome = str(percorso.relative_to(ROOT))
            self.assertTrue(nome.startswith(CARTELLE_AMMESSE), f"{nome}: un pacchetto non puo' usare un'icona da qui")

    def test_the_icon_script_does_not_read_the_brand_folder(self):
        righe = (ROOT / "packaging/icons.sh").read_text(encoding="utf-8").splitlines()
        codice = [r for r in righe if not r.lstrip().startswith("#")]
        self.assertIn(SORGENTE, "\n".join(codice).replace("$ROOT/", ""), "icons.sh deve partire da " + SORGENTE)
        for riga in codice:
            self.assertNotIn("docs/brand", riga)
            self.assertNotIn("artcraft-mark", riga)

    def test_no_package_file_names_the_artcraft_marks(self):
        """Dal #151 nessun file di packaging/, dei manifest delle app o di un include_* nomina i file del marchio.
        L'elenco delle superfici note e' vuoto: una nuova fa fallire il test (icons.sh e questo file li nominano solo per vietarli)."""
        marchio = re.compile(r"artcraft-mark|artcraft-logo")
        trovati = set()
        cartelle = [ROOT / "packaging", ROOT / "apps", ROOT / "crates", ROOT / ".github", ROOT / "xtask"]
        for cartella in cartelle:
            for percorso in cartella.rglob("*"):
                if not percorso.is_file() or percorso.suffix in {".png", ".tiff", ".ico", ".icns", ".DS_Store", ".ttf", ".lock"} or "target" in percorso.parts:
                    continue
                try:
                    testo = percorso.read_text(encoding="utf-8")
                except UnicodeDecodeError:
                    continue
                if marchio.search(testo):
                    trovati.add(str(percorso.relative_to(ROOT)))
        # icons.sh nomina il marchio solo nelle righe di commento (e il suo test sopra lo verifica).
        trovati.discard("packaging/icons.sh")
        self.assertEqual(trovati, set())

    def test_nothing_in_the_code_or_the_packages_reads_the_brand_folder(self):
        """Ne' un include_image!/include_bytes! di una finestra ne' uno script di pacchetto legge docs/brand (fuori dai commenti)."""
        letture = []
        for cartella in (ROOT / "crates", ROOT / "apps", ROOT / "packaging", ROOT / "xtask"):
            for percorso in cartella.rglob("*"):
                if not percorso.is_file() or percorso.suffix not in {".rs", ".sh", ".ps1", ".py", ".svg", ".wxs", ".toml", ".json"} or "target" in percorso.parts:
                    continue
                for numero, riga in enumerate(percorso.read_text(encoding="utf-8").splitlines(), 1):
                    if re.search(r"docs[/\\]brand", riga) and not riga.lstrip().startswith(("#", "//", "///", "//!")):
                        letture.append(f"{percorso.relative_to(ROOT)}:{numero}")
        self.assertEqual(letture, [])

    def test_the_generated_package_art_is_not_the_artcraft_art(self):
        """Sfondo del DMG (svg e tiff) e icona nightly del launcher: nessuno ha l'hash di quelli nati dal marchio."""
        vietati = {nome: valore for nome, valore in VIETATE["file"].items() if nome.startswith(("packaging/", "assets/nightly-icons/"))}
        self.assertGreaterEqual(len(vietati), 3)
        for nome, valore in vietati.items():
            self.assertNotEqual(sha((ROOT / nome).read_bytes()), valore, f"{nome} e' ancora quello con il marchio di ArtCraft")

    def test_the_dmg_background_is_drawn_from_our_icon(self):
        svg = (ROOT / "packaging/macos/dmg/background.svg").read_text(encoding="utf-8")
        self.assertIn("assets/shiftanything/icon.png", svg)
        self.assertNotIn("brand", svg)
        # Il testo e' fatto di tracciati (usvg): tre scritte, cioe' tre gruppi di path dentro il gruppo del testo.
        testo = svg[svg.index('<g id="text"'):]
        self.assertEqual(testo.count("<path"), 3, "Sh*ftAnything, LAUNCHER e l'invito a trascinare: nient'altro")

    def test_the_msi_art_draws_no_artcraft_image(self):
        codice = "\n".join(r for r in (ROOT / "packaging/windows/package.ps1").read_text(encoding="utf-8").splitlines() if not r.lstrip().startswith("#"))
        self.assertIn("New-InstallerArt", codice)
        for vietato in ("brand", "wordmark", "artcraft-logo", "artcraft-mark"):
            self.assertNotIn(vietato, codice)

    def test_the_msi_art_preview_draws_the_same_apps_as_the_build(self):
        """packaging/windows/installer-art-preview.py repeats New-InstallerArt: la lista delle app deve essere la stessa.
        Limite: coordinate, corpi dei caratteri e colori non si confrontano (il PowerShell si legge, non si esegue qui)."""
        costruzione = (ROOT / "packaging/windows/package.ps1").read_text(encoding="utf-8")
        anteprima = (ROOT / "packaging/windows/installer-art-preview.py").read_text(encoding="utf-8")
        da_costruzione = re.findall(r"'([a-z-]+)'", costruzione[costruzione.index("$apps ="):costruzione.index("$mark =")])
        blocco = anteprima[anteprima.index("APPS = ("):anteprima.index("def over")]
        self.assertEqual(da_costruzione, re.findall(r'"([a-z-]+)"', blocco))
        self.assertGreaterEqual(len(da_costruzione), 17)

    def test_the_attribution_rows_of_the_dmg_and_the_nightly_icon_name_no_artcraft_mark(self):
        for riga in (ROOT / "ATTRIBUTION.md").read_text(encoding="utf-8").splitlines():
            if riga.startswith(("| `packaging/macos/dmg/`", "| `assets/nightly-icons/artcraft-launcher.png`")):
                self.assertNotIn("artcraft-mark", riga)
                self.assertNotIn("brand/LICENSE", riga)

    def test_the_nightly_launcher_icon_says_where_it_comes_from(self):
        manifest = json.loads((ROOT / "assets/nightly-icons/SOURCES.json").read_text(encoding="utf-8"))["assets"]["artcraft-launcher"]
        self.assertEqual(manifest["output_sha256"], sha((ROOT / "assets/nightly-icons/artcraft-launcher.png").read_bytes()))
        for fonte in manifest["sources"]:
            self.assertFalse(fonte["path"].startswith("docs/brand"))
            self.assertEqual(fonte["sha256"], sha((ROOT / fonte["path"]).read_bytes()), fonte["path"])
        self.assertIn(SORGENTE, [fonte["path"] for fonte in manifest["sources"]])

    def test_the_registry_would_catch_the_old_icons(self):
        """Il registro non e' vuoto e copre l'icona del Windows exe com'era (frame da 256 px compreso)."""
        self.assertIn("assets/app-icon/artcraft-launcher.ico", VIETATE["file"])
        self.assertTrue(any(k.startswith("assets/app-icon/artcraft-launcher.ico#") for k in VIETATE["fotogrammi"]))
        self.assertTrue(any(k.startswith("assets/app-icon/artcraft-launcher.icns#") for k in VIETATE["fotogrammi"]))


if __name__ == "__main__":
    unittest.main()
