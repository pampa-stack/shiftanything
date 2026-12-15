"""La PR automatica alla pagina del sito dopo ogni release.

    python3 -m unittest tools.tests.test_sito_aggiorna  (da radice)

Prova il generatore della riserva (packaging/sito-aggiorna.py) con file finti
e il sottocomando `sito` di packaging/pubblica-release.sh con un `gh` finto e
un finto checkout del sito: la PR si apre solo a release pubblicata e con la
riserva rigenerata.
"""
import importlib.util
import json
import os
import struct
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import isola_git  # noqa: E402,F401  (git isolato dalla configurazione dell'utente, #144)

RADICE = Path(__file__).resolve().parents[2]
SCRIPT = str(RADICE / "packaging" / "pubblica-release.sh")
GEN = RADICE / "packaging" / "sito-aggiorna.py"

spec = importlib.util.spec_from_file_location("sito_aggiorna", GEN)
sito = importlib.util.module_from_spec(spec)
spec.loader.exec_module(sito)

TAG = "v9.9.9"
VERSIONE = "9.9.9"
PESI = {"mac": 61_000_000, "deb": 52_000_000,
        "portatile": 57_000_000, "windows": 51_000_000}
SUFFISSI = {"mac": "macos-arm64.dmg", "deb": "linux-amd64.deb",
            "portatile": "linux-amd64.tar.gz", "windows": "windows-x64-setup.exe"}


def blob(vecchia):
    pacchetti = {chiave: {"url": f"https://github.com/pampa-stack/shiftanything/releases/download/v{vecchia}/ShiftAnything-{vecchia}-{suffisso}",
                           "bytes": 50_000_000}
                 for chiave, suffisso in (("mac", SUFFISSI["mac"]), ("deb", SUFFISSI["deb"]),
                                          ("portable", SUFFISSI["portatile"]), ("windows", SUFFISSI["windows"]))}
    return {"sources": {"release": "https://api.github.com/repos/pampa-stack/shiftanything/releases/latest",
                        "counts": "https://github.com/pampa-stack/shiftanything/releases/latest/download/counts.json"},
            "release": {"version": vecchia, "date": "2026-12-09", "nota": f"Sh*ftAnything {vecchia} beta",
                        "packages": pacchetti,
                        "checksum": f"https://github.com/pampa-stack/shiftanything/releases/download/v{vecchia}/SHA256SUMS.txt",
                        "url": f"https://github.com/pampa-stack/shiftanything/releases/tag/v{vecchia}"},
            "counts": {"mac": 233, "linux": 364, "windows": 243},
            "builtAt": "2026-12-09T10:26:55.931361+00:00", "catalog": 618,
            "commit": "40d15932ca5fece38317101e40ec1c26df9df2bb"}


def html_finto(vecchia, prosa=""):
    return f"""<html><body>
<p>Scegli il pacchetto per il tuo sistema. I file sono quelli della release del <span data-shift-date>9 dicembre 2026</span>.</p><p data-shift-nota>Sh*ftAnything {vecchia} beta</p>{prosa}
<span data-shift-version>v{vecchia}</span>
<h2>La <em>v{".".join(vecchia.split(".")[:2])} dal vivo.</em></h2>
<span data-shift-size="mac">50,0 MB</span>
<a data-shift-download="mac" href="https://github.com/pampa-stack/shiftanything/releases/download/v{vecchia}/ShiftAnything-{vecchia}-macos-arm64.dmg">Mac</a>
<a data-shift-download="deb" href="https://github.com/pampa-stack/shiftanything/releases/download/v{vecchia}/ShiftAnything-{vecchia}-linux-amd64.deb">Ubuntu</a>
<a data-shift-download="portable" href="https://github.com/pampa-stack/shiftanything/releases/download/v{vecchia}/ShiftAnything-{vecchia}-linux-amd64.tar.gz">portatile</a>
<a data-shift-download="windows" href="https://github.com/pampa-stack/shiftanything/releases/download/v{vecchia}/ShiftAnything-{vecchia}-windows-x64-setup.exe">Windows</a>
<a data-shift-checksum href="https://github.com/pampa-stack/shiftanything/releases/download/v{vecchia}/SHA256SUMS.txt">checksum</a>
<a data-shift-release href="https://github.com/pampa-stack/shiftanything/releases/tag/v{vecchia}">release</a>
<span data-shift-count="mac">233</span><span data-shift-count="linux">364</span><span data-shift-count="windows">243</span>
<script type="application/json" id="shiftanything-data">{json.dumps(blob(vecchia), separators=(",", ":"))}</script>
</body></html>
"""


def tsx_finto(vecchia):
    return f"""const repository = "https://github.com/pampa-stack/shiftanything";
const RISERVA_VERSIONE = "{vecchia}";
const RISERVA_FORMATI = {{
  mac: {{ formato: "macos-arm64.dmg", peso: "50000000" }},
  linux: {{ formato: "linux-amd64.deb", peso: "50000000" }},
  portatile: {{ formato: "linux-amd64.tar.gz", peso: "50000000" }},
  windows: {{ formato: "windows-x64-setup.exe", peso: "50000000" }},
}};
"""


def release_finta(tag=TAG, bozza=False, checksum=True):
    attivi = [{"name": f"ShiftAnything-{tag[1:]}-{suffisso}", "size": PESI[chiave], "state": "uploaded"}
              for chiave, suffisso in SUFFISSI.items()]
    if checksum:
        attivi.append({"name": "SHA256SUMS.txt", "size": 600, "state": "uploaded"})
    return {"tagName": tag, "name": f"Sh*ftAnything {tag[1:]} beta",
            "publishedAt": "2026-12-15T10:00:00Z", "isDraft": bozza,
            "assets": attivi}


def webp_minima():
    """Una WebP 1x1 che passa tools/controllo_catture.py: firma, misura, niente segni."""
    corpo = b"\x00\x00\x00\x00" + (0).to_bytes(3, "little") + (0).to_bytes(3, "little")
    return b"RIFF" + struct.pack("<I", 12 + len(corpo)) + b"WEBP" + b"VP8X" + struct.pack("<I", len(corpo)) + corpo


def counts_finti(versione=VERSIONE):
    return {"version": versione, "commit": "b" * 40, "catalog": 1298,
            "install": {"mac": 540, "linux": 753, "windows": 558}}


def scrivi(radice, file):
    for nome, contenuto in file.items():
        percorso = radice / nome
        percorso.parent.mkdir(parents=True, exist_ok=True)
        percorso.write_text(contenuto, encoding="utf-8")


GH_FINTO = """#!/bin/sh
# Rifiuta qualunque chiamata senza --repo: il comando vero non deve mai
# girare sul repo sbagliato (di base, `gh` prende quello della cartella).
case "$*" in
  *" --repo "*) ;;
  *) printf 'gh finto: manca --repo in: %s\\n' "$*" >&2; exit 1;;
esac
printf '%s\\n' "$*" >> "$GH_LOG"
testa=""; prec=""
for a in "$@"; do
  if [ "$prec" = "--head" ]; then testa="$a"; fi
  prec="$a"
done
case "$1 $2" in
  "release view") cat "$GH_RELEASE_JSON";;
  "release download")
    dir=""; prec=""
    for a in "$@"; do
      if [ "$prec" = "--dir" ]; then dir="$a"; fi
      prec="$a"
    done
    cp "$GH_COUNTS" "$dir/counts.json";;
  "pr list")
    if [ -n "$GH_PR_LISTA" ] && [ -f "$GH_PR_LISTA" ]; then cat "$GH_PR_LISTA"; exit 0; fi
    if [ -f "$GH_PR_DB" ] && grep -qx "$testa" "$GH_PR_DB" 2>/dev/null; then
      printf 'https://github.com/pampa-stack/promptica-it/pull/999\\n'
    fi;;
  "pr create")
    printf '%s\\n' "$testa" >> "$GH_PR_DB"
    printf 'https://github.com/pampa-stack/promptica-it/pull/999\\n';;
esac
exit 0
"""


class TestSitoAggiorna(unittest.TestCase):
    def argomenti(self, tmp, extra=(), release=None, counts=None, vecchia="0.27.1"):
        tmp = Path(tmp)
        scrivi(tmp, {"pagina.html": html_finto(vecchia), "page.tsx": tsx_finto(vecchia),
                     "release.json": json.dumps(release if release is not None else release_finta()),
                     "counts.json": json.dumps(counts if counts is not None else counts_finti())})
        return ["--html", str(tmp / "pagina.html"), "--tsx", str(tmp / "page.tsx"),
                "--release-json", str(tmp / "release.json"), "--counts", str(tmp / "counts.json"),
                *extra]

    def test_rigenera_la_riserva_e_il_corpo_della_pr(self):
        with tempfile.TemporaryDirectory() as t:
            args = self.argomenti(t, ["--corpo", str(Path(t) / "corpo.md")])
            self.assertEqual(sito.main(args), 0)
            html = (Path(t) / "pagina.html").read_text(encoding="utf-8")
            self.assertNotIn("0.27.1", html)
            self.assertIn("v9.9.9", html)
            self.assertIn("15 dicembre 2026", html)
            self.assertIn("Sh*ftAnything 9.9.9 beta", html)
            self.assertIn('"counts":{"mac":540,"linux":753,"windows":558}', html)
            tsx = (Path(t) / "page.tsx").read_text(encoding="utf-8")
            self.assertIn('RISERVA_VERSIONE = "9.9.9"', tsx)
            self.assertIn('peso: "61000000"', tsx)
            self.assertNotIn("0.27.1", tsx)
            corpo = (Path(t) / "corpo.md").read_text(encoding="utf-8")
            self.assertIn("v9.9.9", corpo)

    def test_prova_a_secco_non_scrive_niente(self):
        with tempfile.TemporaryDirectory() as t:
            args = self.argomenti(t, ["--corpo", str(Path(t) / "corpo.md"), "--dry-run"])
            self.assertEqual(sito.main(args), 0)
            self.assertIn("0.27.1", (Path(t) / "pagina.html").read_text(encoding="utf-8"))
            self.assertIn("0.27.1", (Path(t) / "page.tsx").read_text(encoding="utf-8"))

    def test_rifiuta_bozza_pacchetto_mancante_e_conteggi_sbagliati(self):
        with tempfile.TemporaryDirectory() as t:
            args = self.argomenti(t, release=release_finta(bozza=True))
            self.assertEqual(sito.main(args), 2)
        with tempfile.TemporaryDirectory() as t:
            rotta = release_finta()
            rotta["assets"] = [a for a in rotta["assets"] if "windows" not in a["name"]]
            self.assertEqual(sito.main(self.argomenti(t, release=rotta)), 2)
        with tempfile.TemporaryDirectory() as t:
            sbagliati = counts_finti()
            sbagliati["install"] = {"mac": 540, "linux": 753}
            self.assertEqual(sito.main(self.argomenti(t, counts=sbagliati)), 2)

    def test_non_tocca_una_pagina_gia_aggiornata(self):
        with tempfile.TemporaryDirectory() as t:
            args = self.argomenti(t, vecchia=VERSIONE)
            self.assertEqual(sito.main(args), 2)


class TestSitoComando(unittest.TestCase):
    def ambiente(self, tmp, release=None):
        tmp = Path(tmp)
        scrivi(tmp, {"gh-finto": GH_FINTO,
                     "release.json": json.dumps(release if release is not None else release_finta()),
                     "counts.json": json.dumps(counts_finti())})
        (tmp / "gh-finto").chmod(0o755)
        for nome in ("catalogo-480.webp", "catalogo-960.webp", "catalogo-1440.webp",
                     "scheda-handy-480.webp", "scheda-handy-960.webp", "scheda-handy-1440.webp",
                     "mie-app-480.webp", "mie-app-960.webp", "mie-app-1440.webp"):
            (tmp / "catture" / nome).parent.mkdir(parents=True, exist_ok=True)
            (tmp / "catture" / nome).write_bytes(webp_minima())
        origine = tmp / "origine.git"
        subprocess.run(["git", "init", "--bare", "--quiet", str(origine)], check=True)
        sito_repo = tmp / "sito"
        subprocess.run(["git", "clone", "--quiet", str(origine), str(sito_repo)], check=True)
        subprocess.run(["git", "-C", str(sito_repo), "config", "user.email", "prova@esempio.it"], check=True)
        subprocess.run(["git", "-C", str(sito_repo), "config", "user.name", "Prova"], check=True)
        scrivi(sito_repo, {"public/sito/shiftanything.html": html_finto("0.27.1"),
                           "app/shiftanything/page.tsx": tsx_finto("0.27.1")})
        (sito_repo / "public" / "sito" / "arte" / "shiftanything" / "catture").mkdir(parents=True, exist_ok=True)
        subprocess.run(["git", "-C", str(sito_repo), "add", "-A"], check=True)
        subprocess.run(["git", "-C", str(sito_repo), "commit", "--quiet", "-m", "base"], check=True)
        subprocess.run(["git", "-C", str(sito_repo), "branch", "-M", "main"], check=True)
        subprocess.run(["git", "-C", str(sito_repo), "push", "--quiet", "-u", "origin", "main"], check=True)
        (tmp / "pr-db.txt").write_text("", encoding="utf-8")
        return {**os.environ, "SHIFT_GH": str(tmp / "gh-finto"), "GH_LOG": str(tmp / "gh.log"),
                "GH_RELEASE_JSON": str(tmp / "release.json"), "GH_COUNTS": str(tmp / "counts.json"),
                "GH_PR_DB": str(tmp / "pr-db.txt"),
                "SHIFT_NOMI_PERSONE": "Nome Prova, Altra Persona"}

    def gh_chiamato(self, tmp):
        log = Path(tmp) / "gh.log"
        return log.read_text(encoding="utf-8").splitlines() if log.is_file() else []

    def test_apre_la_pr_con_la_riserva_rigenerata(self):
        with tempfile.TemporaryDirectory() as t:
            ambiente = self.ambiente(t)
            sito_repo = str(Path(t) / "sito")
            r = subprocess.run([SCRIPT, "sito", TAG, "--promptica", sito_repo,
                                "--catture", str(Path(t) / "catture")],
                               env=ambiente, capture_output=True, text=True)
            self.assertEqual(r.returncode, 0, r.stderr)
            chiamate = self.gh_chiamato(t)
            self.assertTrue(any(c.startswith("release view") for c in chiamate), chiamate)
            self.assertTrue(any(c.startswith("release download") for c in chiamate), chiamate)
            pr = [c for c in chiamate if c.startswith("pr create")]
            self.assertEqual(len(pr), 1)
            self.assertIn("--repo pampa-stack/promptica-it", pr[0])
            self.assertIn("--base main", pr[0])
            self.assertIn("--head auto/shiftanything-v9.9.9", pr[0])
            rami = subprocess.run(["git", "--git-dir", str(Path(t) / "origine.git"), "branch"],
                                  capture_output=True, text=True).stdout
            self.assertIn("auto/shiftanything-v9.9.9", rami)
            clonato = subprocess.run(["git", "--git-dir", str(Path(t) / "origine.git"),
                                      "show", "auto/shiftanything-v9.9.9:public/sito/shiftanything.html"],
                                     capture_output=True, text=True).stdout
            self.assertIn("v9.9.9", clonato)
            self.assertNotIn("0.27.1", clonato)

    def test_prova_a_secco_stampa_la_pr_senza_aprirla(self):
        with tempfile.TemporaryDirectory() as t:
            ambiente = self.ambiente(t)
            sito_repo = str(Path(t) / "sito")
            r = subprocess.run([SCRIPT, "sito", TAG, "--promptica", sito_repo, "--dry-run"],
                               env=ambiente, capture_output=True, text=True)
            self.assertEqual(r.returncode, 0, r.stderr)
            self.assertIn("la PR che aprirebbe", r.stdout)
            self.assertIn("auto/shiftanything-v9.9.9", r.stdout)
            chiamate = self.gh_chiamato(t)
            self.assertFalse(any(c.startswith("pr create") for c in chiamate), chiamate)
            rami = subprocess.run(["git", "--git-dir", str(Path(t) / "origine.git"), "branch"],
                                  capture_output=True, text=True).stdout
            self.assertNotIn("auto/shiftanything", rami)

    def test_con_la_bozza_non_apre_niente(self):
        with tempfile.TemporaryDirectory() as t:
            ambiente = self.ambiente(t, release=release_finta(bozza=True))
            sito_repo = str(Path(t) / "sito")
            r = subprocess.run([SCRIPT, "sito", TAG, "--promptica", sito_repo],
                               env=ambiente, capture_output=True, text=True)
            self.assertNotEqual(r.returncode, 0)
            self.assertFalse(any(c.startswith("pr create") for c in self.gh_chiamato(t)))

    def test_argomenti_sbagliati_si_fermano_prima_di_gh(self):
        with tempfile.TemporaryDirectory() as t:
            ambiente = self.ambiente(t)
            sito_repo = str(Path(t) / "sito")
            for argomenti in ([], ["sito"], ["sito", "9.9.9", "--promptica", sito_repo],
                              ["sito", TAG], ["sito", TAG, "--promptica", str(Path(t) / "manca")]):
                r = subprocess.run([SCRIPT, *argomenti], env=ambiente,
                                   capture_output=True, text=True)
                self.assertNotEqual(r.returncode, 0, argomenti)
            self.assertEqual(self.gh_chiamato(t), [])

    def test_tutte_le_chiamate_gh_hanno_il_repo_fisso(self):
        with tempfile.TemporaryDirectory() as t:
            ambiente = self.ambiente(t)
            sito_repo = str(Path(t) / "sito")
            r = subprocess.run([SCRIPT, "sito", TAG, "--promptica", sito_repo,
                                "--catture", str(Path(t) / "catture")],
                               env=ambiente, capture_output=True, text=True)
            self.assertEqual(r.returncode, 0, r.stderr)
            chiamate = self.gh_chiamato(t)
            self.assertGreaterEqual(len(chiamate), 3, chiamate)
            for chiamata in chiamate:
                self.assertIn("--repo ", chiamata, chiamata)
            viste = [c for c in chiamate if c.startswith("release view")]
            self.assertTrue(all("--repo pampa-stack/shiftanything" in c for c in viste), chiamate)
            scarichi = [c for c in chiamate if c.startswith("release download")]
            self.assertTrue(all("--repo pampa-stack/shiftanything" in c for c in scarichi), chiamate)

    def gira(self, t, ambiente, extra=()):
        return subprocess.run([SCRIPT, "sito", TAG, "--promptica", str(Path(t) / "sito"), *extra],
                              env=ambiente, capture_output=True, text=True)

    def test_rilancio_stesso_tag_riusa_ramo_e_pr(self):
        with tempfile.TemporaryDirectory() as t:
            ambiente = self.ambiente(t)
            extra = ("--catture", str(Path(t) / "catture"))
            primo = self.gira(t, ambiente, extra)
            self.assertEqual(primo.returncode, 0, primo.stderr)
            secondo = self.gira(t, ambiente, extra)
            self.assertEqual(secondo.returncode, 0, secondo.stderr)
            chiamate = self.gh_chiamato(t)
            creazioni = [c for c in chiamate if c.startswith("pr create")]
            self.assertEqual(len(creazioni), 1, chiamate)
            rami = subprocess.run(["git", "--git-dir", str(Path(t) / "origine.git"), "branch"],
                                  capture_output=True, text=True).stdout
            self.assertIn("auto/shiftanything-v9.9.9", rami)

    def test_ramo_online_senza_pr_apre_solo_la_pr(self):
        with tempfile.TemporaryDirectory() as t:
            ambiente = self.ambiente(t)
            subprocess.run(["git", "-C", str(Path(t) / "sito"), "push", "--quiet",
                            "origin", "main:auto/shiftanything-v9.9.9"], check=True)
            subprocess.run(["git", "-C", str(Path(t) / "sito"), "branch",
                            "auto/shiftanything-v9.9.9", "main"], check=True)
            r = self.gira(t, ambiente, ("--catture", str(Path(t) / "catture")))
            self.assertEqual(r.returncode, 0, r.stderr)
            chiamate = self.gh_chiamato(t)
            self.assertEqual(len([c for c in chiamate if c.startswith("pr create")]), 1, chiamate)

    def test_pr_gia_aperta_non_ne_apre_un_altra(self):
        with tempfile.TemporaryDirectory() as t:
            ambiente = self.ambiente(t)
            lista = Path(t) / "pr-lista.txt"
            lista.write_text("https://github.com/pampa-stack/promptica-it/pull/999\n", encoding="utf-8")
            ambiente["GH_PR_LISTA"] = str(lista)
            r = self.gira(t, ambiente, ("--catture", str(Path(t) / "catture")))
            self.assertEqual(r.returncode, 0, r.stderr)
            chiamate = self.gh_chiamato(t)
            self.assertTrue(any(c.startswith("pr list") for c in chiamate), chiamate)
            self.assertFalse(any(c.startswith("pr create") for c in chiamate), chiamate)

    def test_senza_catture_il_titolo_non_parla_di_schermate(self):
        with tempfile.TemporaryDirectory() as t:
            ambiente = self.ambiente(t)
            sito_repo = str(Path(t) / "sito")
            secco = subprocess.run([SCRIPT, "sito", TAG, "--promptica", sito_repo, "--dry-run"],
                                   env=ambiente, capture_output=True, text=True)
            self.assertEqual(secco.returncode, 0, secco.stderr)
            self.assertNotIn("schermate aggiornate", secco.stdout)
            self.assertIn("riserva aggiornata", secco.stdout)
            pieno = self.gira(t, ambiente)
            self.assertEqual(pieno.returncode, 0, pieno.stderr)
            self.assertIn("--repo pampa-stack/promptica-it",
                          [c for c in self.gh_chiamato(t) if c.startswith("pr create")][0])

    def test_con_catture_il_titolo_le_nomina(self):
        with tempfile.TemporaryDirectory() as t:
            ambiente = self.ambiente(t)
            sito_repo = str(Path(t) / "sito")
            secco = subprocess.run([SCRIPT, "sito", TAG, "--promptica", sito_repo,
                                    "--catture", str(Path(t) / "catture"), "--dry-run"],
                                   env=ambiente, capture_output=True, text=True)
            self.assertEqual(secco.returncode, 0, secco.stderr)
            self.assertIn("schermate aggiornate", secco.stdout)

    def test_catture_sospette_fermano_il_comando(self):
        with tempfile.TemporaryDirectory() as t:
            ambiente = self.ambiente(t)
            (Path(t) / "catture" / "catalogo-480.webp").write_bytes(b"webp-finto")
            r = self.gira(t, ambiente, ("--catture", str(Path(t) / "catture")))
            self.assertNotEqual(r.returncode, 0)
            self.assertFalse(any(c.startswith("pr create") for c in self.gh_chiamato(t)))


class TestSitoVersioni(TestSitoAggiorna):
    def test_tag_piu_vecchio_della_pagina_rifiutato(self):
        with tempfile.TemporaryDirectory() as t:
            args = self.argomenti(t, release=release_finta(tag="v0.26.0"),
                                  counts=counts_finti(versione="0.26.0"))
            self.assertEqual(sito.main(args), 2)

    def test_checksum_solo_se_l_asset_esiste(self):
        with tempfile.TemporaryDirectory() as t:
            args = self.argomenti(t, ["--corpo", str(Path(t) / "corpo.md")],
                                  release=release_finta(checksum=False))
            self.assertEqual(sito.main(args), 0)
            html = (Path(t) / "pagina.html").read_text(encoding="utf-8")
            self.assertNotIn("SHA256SUMS", html)

    def test_checksum_presente_con_l_asset(self):
        with tempfile.TemporaryDirectory() as t:
            args = self.argomenti(t)
            self.assertEqual(sito.main(args), 0)
            html = (Path(t) / "pagina.html").read_text(encoding="utf-8")
            self.assertIn("releases/download/v9.9.9/SHA256SUMS.txt", html)

    def test_versione_sostituita_solo_nei_punti_previsti(self):
        with tempfile.TemporaryDirectory() as t:
            prosa = "<p>Passa dalla 0.27.1 senza perdere niente, fino alla 0.27.1.</p>"
            args = self.argomenti(t, vecchia="0.27.1")
            (Path(t) / "pagina.html").write_text(html_finto("0.27.1", prosa=prosa), encoding="utf-8")
            self.assertEqual(sito.main(args), 0)
            html = (Path(t) / "pagina.html").read_text(encoding="utf-8")
            self.assertIn("fino alla 0.27.1", html)
            self.assertIn("v9.9.9", html)

    def test_span_col_markup_diverso_ferma_il_comando(self):
        with tempfile.TemporaryDirectory() as t:
            args = self.argomenti(t)
            pagina = Path(t) / "pagina.html"
            rotto = pagina.read_text(encoding="utf-8").replace(
                '<span data-shift-count="linux">364</span>',
                '<span data-shift-count="linux" class="x">364</span>')
            pagina.write_text(rotto, encoding="utf-8")
            self.assertEqual(sito.main(args), 2)

    def test_span_ignoto_ferma_il_comando(self):
        with tempfile.TemporaryDirectory() as t:
            args = self.argomenti(t)
            pagina = Path(t) / "pagina.html"
            rotto = pagina.read_text(encoding="utf-8").replace(
                '<span data-shift-count="linux">364</span>',
                '<span data-shift-count="amiga">364</span>')
            pagina.write_text(rotto, encoding="utf-8")
            self.assertEqual(sito.main(args), 2)

    def test_nota_con_accenti_e_barre_non_rompe_la_pagina(self):
        with tempfile.TemporaryDirectory() as t:
            rotta = release_finta()
            rotta["name"] = "Sh*ftAnything 9.9.9 bèta \\ novità"
            args = self.argomenti(t, release=rotta)
            self.assertEqual(sito.main(args), 0)
            html = (Path(t) / "pagina.html").read_text(encoding="utf-8")
            self.assertIn("bèta", html)

    def test_tag_malato_niente_traceback(self):
        with tempfile.TemporaryDirectory() as t:
            rotta = release_finta()
            rotta["tagName"] = None
            args = self.argomenti(t, release=rotta)
            self.assertEqual(sito.main(args), 2)


if __name__ == "__main__":
    unittest.main()
