"""Canali terzi con hash (winget/Homebrew): solo dentro l'autore esatto e con SHA-256."""

import http.server
import sys
import threading
import unittest
from datetime import date
from hashlib import sha256
from io import BytesIO
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import canali_terzi as third
import controllo_automatico as tool

SHA = "a" * 64
OTHER = "b" * 64
DAY = date(2026, 11, 30)
FRESH_DAY = date(2026, 10, 31)  # 30 giorni prima di DAY: ancora fresco
STALE_DAY = date(2026, 10, 30)  # 31 giorni prima di DAY: scaduto


def card(app_id="gimlet", repo="https://github.com/x/gimlet", website="https://gimlet.example", name=None):
    return {"id": app_id, "name": name or app_id, "repo": repo, "website": website, "stars": {"count": 5000}}


def release(repo="x/gimlet", tag="v1.2.3", name="gimlet-1.2.3-win-x64.exe"):
    asset = {"name": name, "size": 10, "digest": f"sha256:{SHA}",
             "browser_download_url": f"https://github.com/{repo}/releases/download/{tag}/{name}"}
    return {"tag_name": tag, "draft": False, "prerelease": False,
            "html_url": f"https://github.com/{repo}/releases/tag/{tag}",
            "published_at": "2026-11-01T10:00:00Z", "assets": [asset]}


def record(source, url, sha=SHA, size=10, kind=None, version="1.2.3", arch="x64", scope=None):
    return {"source": source, "url": url, "sha256": sha, "size": size,
            "kind": kind, "version": version, "arch": arch, "scope": scope}


def resolve_ok(size=10):
    return lambda url, card: (url, size, None)



class StreamingHash(unittest.TestCase):
    def test_il_corpo_deve_coincidere_con_hash_e_dimensione(self):
        class Response(BytesIO):
            status = 200
            headers = {}

        class Opener:
            def open(self, request, timeout):
                self.request = request
                return Response(body)

        body = b"contenuto sintetico"
        url = "https://github.com/x/gimlet/releases/download/v1.2.3/Gimlet.dmg"
        card = {"repo": "https://github.com/x/gimlet"}
        opener = Opener()
        digest = sha256(body).hexdigest()
        self.assertEqual(third.resolve_chain(url, card, opener=opener, expected=(digest, len(body))),
                         (url, len(body), None))
        self.assertNotIn("Range", opener.request.headers)
        for expected in ((sha256(b"altro").hexdigest(), len(body)), (digest, len(body) + 1), (digest, len(body) - 1)):
            with self.subTest(expected=expected):
                _, size, error = third.resolve_chain(url, card, opener=opener, expected=expected)
                self.assertIsNone(size)
                self.assertTrue(error)


class ThirdChannel(unittest.TestCase):
    def test_fuori_dall_autore_rifiutato_anche_con_hash(self):
        row = third.evaluate(card(), 5000, release(), "windows/x64", DAY,
                             record("winget", "https://evil.example/gimlet-setup.exe"))
        self.assertFalse(row["passes"])
        self.assertIn("fuori", row["why"])

    def test_sottodominio_qualsiasi_non_e_il_dominio_dell_autore(self):
        # GRAVE: attacker.element.io non è element.io, anche con lo SHA-256 giusto.
        row = third.evaluate(card(website="https://www.element.io"), 5000, release(), "windows/x64", DAY,
                             record("winget", "https://attacker.element.io/Element-1.12.36.exe"))
        self.assertFalse(row["passes"])
        self.assertIn("fuori", row["why"])

    def test_gitlab_e_sourceforge_contano_anche_il_percorso_del_progetto(self):
        # GRAVE: stesso host condiviso, altro progetto.
        gitlab = {"id": "gimlet", "name": "gimlet", "repo": "https://gitlab.com/gruppo/gimlet",
                  "website": "https://gitlab.com/gruppo/gimlet", "stars": {"count": 5000}}
        self.assertFalse(third.url_inside_author("https://gitlab.com/attacker/x/uploads/setup.exe", gitlab))
        self.assertTrue(third.url_inside_author("https://gitlab.com/gruppo/gimlet/uploads/setup.exe", gitlab))
        forge = {"id": "gimlet", "name": "gimlet", "repo": "https://sourceforge.net/projects/gimlet",
                 "website": "https://sourceforge.net/projects/gimlet", "stars": {"count": 5000}}
        self.assertFalse(third.url_inside_author("https://downloads.sourceforge.net/other/setup.exe", forge))
        self.assertFalse(third.url_inside_author("https://downloads.sourceforge.net/project/gimlet/setup.exe", forge))
        self.assertTrue(third.url_inside_author("https://sourceforge.net/projects/gimlet/files/setup.exe", forge))
        row = third.evaluate(forge, 5000, release(), "windows/x64", DAY,
                             record("winget", "https://gitlab.com/attacker/x/uploads/setup.exe"))
        self.assertFalse(row["passes"])
        self.assertIn("fuori", row["why"])

    def test_punti_e_sequenze_di_escape_non_risalgono(self):
        # GRAVE: /%2e%2e/ decodificato resta dentro il prefisso ma esce dal repo.
        bad = "https://github.com/x/gimlet/releases/download/v1.2.3/%2e%2e/%2e%2e/attacker/x.exe"
        row = third.evaluate(card(), 5000, release(), "windows/x64", DAY, record("winget", bad))
        self.assertFalse(row["passes"])
        plain = "https://github.com/x/gimlet/releases/download/v1.2.3/../x.exe"
        row = third.evaluate(card(), 5000, release(), "windows/x64", DAY, record("winget", plain))
        self.assertFalse(row["passes"])
        query = "https://gimlet.example/files/gimlet-1.2.3-win-x64.exe?file=altro.exe"
        row = third.evaluate(card(), 5000, release(), "windows/x64", DAY, record("winget", query))
        self.assertFalse(row["passes"])

    def test_senza_hash_o_con_hash_diverso_rifiutato(self):
        good = "https://github.com/x/gimlet/releases/download/v1.2.3/gimlet-1.2.3-win-x64.exe"
        self.assertIn("mancante", third.evaluate(card(), 5000, release(), "windows/x64", DAY,
                                                record("winget", good, sha="corto"))["why"])
        self.assertIn("mancante", third.evaluate(card(), 5000, release(), "windows/x64", DAY,
                                                {"source": "winget", "url": good, "size": 10})["why"])

    def test_versione_di_prova_non_lega_la_release_stabile(self):
        # Il manifest 1.2.3-beta non vale per la release stabile v1.2.3.
        beta = record("winget", "https://gimlet.example/gimlet-1.2.3-beta-win-x64.exe", version="1.2.3-beta")
        row = third.evaluate(card(), 5000, release(), "windows/x64", DAY, beta)
        self.assertFalse(row["passes"])
        self.assertIn("prova", row["why"])
        tagged = record("winget", "https://gimlet.example/gimlet-1.2.3-win-x64.exe", version="1.2.3")
        row = third.evaluate(card(), 5000, release(), "windows/x64", DAY, tagged)
        self.assertTrue(row["passes"], row)

    def test_json_annidato_e_varianti_strane_non_abortiscono(self):
        self.assertEqual(third.homebrew_files("[" * 500), [])
        self.assertEqual(third.homebrew_files({"url": 42, "variations": [1, 2]}), [])
        rows = third.homebrew_files({"version": "1.2.3", "url": "https://gimlet.example/a.dmg",
                                     "variations": {"x": "no", "y": {"url": 7}}})
        self.assertEqual(len(rows), 1)

    def test_la_lunghezza_misurata_dal_canale_vale_come_taglia(self):
        # I manifest e i cask non dicono la lunghezza: la misura il redirect.
        no_digest = release()
        no_digest["assets"][0].pop("digest")
        bare = record("winget", "https://gimlet.example/gimlet-1.2.3-win-x64.exe")
        bare["size"] = 0
        candidate = {"gimlet": {"windows/x64": bare}}
        results = tool.evaluate([card()], {}, {"gimlet": no_digest}, {}, DAY,
                                head=lambda url: True, resolve=resolve_ok(size=10),
                                third_party=candidate)
        row = results["windows/x64"]["gimlet"]
        self.assertTrue(row["passes"], row)
        self.assertEqual(row["bytes"], 10)

    def test_hash_dell_altra_arch_non_finisce_nella_voce(self):
        # Il manifest nomina x86 (H1) e x64 (H2): la voce x64 lega H2, non H1.
        manifest = ("PackageVersion: 1.2.3\nInstallers:\n"
                    "- Architecture: x86\n  InstallerUrl: https://gimlet.example/gimlet-1.2.3-win-x86.exe\n"
                    f"  InstallerSha256: {OTHER}\n"
                    "- Architecture: x64\n  InstallerUrl: https://gimlet.example/gimlet-1.2.3-win-x64.exe\n"
                    f"  InstallerSha256: {SHA}\n")
        picked = third.pick(third.winget_installers(manifest), "winget", "windows/x64")
        self.assertEqual((picked["url"], picked["sha256"]),
                         ("https://gimlet.example/gimlet-1.2.3-win-x64.exe", SHA))
        picked["size"] = 10  # la lunghezza si misura con il redirect, come nella pipeline
        row = third.evaluate(card(), 5000, release(), "windows/x64", DAY, picked)
        self.assertTrue(row["passes"], row)
        self.assertEqual(row["sha256"], SHA)

    def test_msi_e_pkg_restano_fuori_msix_compreso(self):
        for url in ("https://github.com/x/gimlet/releases/download/v1.2.3/gimlet-1.2.3-x64.msi",
                    "https://github.com/x/gimlet/releases/download/v1.2.3/gimlet-1.2.3.msix"):
            row = third.evaluate(card(), 5000, release(), "windows/x64", DAY, record("winget", url))
            self.assertFalse(row["passes"], url)
        mac = "https://github.com/x/gimlet/releases/download/v1.2.3/Gimlet-1.2.3-arm64.pkg"
        mac_rec = record("homebrew", mac, arch="arm64")
        self.assertFalse(third.evaluate({**card(), "repo": "https://github.com/x/gimlet"}, 5000,
                                       release(), "macos/arm64", DAY, mac_rec)["passes"])

    def test_dentro_il_repo_con_hash_passa_con_la_sua_fonte(self):
        url = "https://github.com/x/gimlet/releases/download/v1.2.3/gimlet-1.2.3-win-x64.exe"
        row = third.evaluate(card(repo="https://github.com/x/gimlet"), 5000, release(), "windows/x64", DAY,
                             record("winget", url))
        self.assertTrue(row["passes"], row)
        self.assertEqual((row["source"], row["url"], row["sha256"]), ("winget", url, SHA))
        # `owner/repo` non distingue maiuscole, il resto del percorso sì.
        mixed = "https://github.com/OpenTTD/OpenTTD/releases/download/15.3/openttd-15.3-windows-win64.exe"
        card_ot = {"id": "openttd", "name": "OpenTTD", "repo": "https://github.com/OpenTTD/OpenTTD",
                   "website": "https://www.openttd.org", "stars": {"count": 5000}}
        self.assertTrue(third.url_inside_author(mixed, card_ot))

    def test_dominio_esatto_del_sito_con_hash_passa(self):
        url = "https://gimlet.example/files/gimlet-1.2.3-win-x64.exe"
        row = third.evaluate(card(), 5000, release(), "windows/x64", DAY, record("winget", url))
        self.assertTrue(row["passes"], row)
        www = "https://www.gimlet.example/files/gimlet-1.2.3-win-x64.exe"
        row = third.evaluate(card(website="https://gimlet.example"), 5000, release(), "windows/x64", DAY,
                             record("winget", www))
        self.assertTrue(row["passes"], row)

    def test_sottodominio_di_un_host_condiviso_e_un_altro_progetto(self):
        card = {"id": "gimlet", "name": "gimlet", "repo": "https://github.com/x/gimlet",
                "website": "https://x.github.io/gimlet", "stars": {"count": 5000}}
        url = "https://other.github.io/gimlet-1.2.3-win-x64.exe"
        row = third.evaluate(card, 5000, release(), "windows/x64", DAY, record("winget", url))
        self.assertFalse(row["passes"])
        self.assertIn("fuori", row["why"])
        shared = {"id": "normcap", "name": "normcap", "repo": "https://github.com/dynobo/normcap",
                  "website": "https://dynobo.github.io/normcap/", "stars": {"count": 5000}}
        self.assertTrue(third.url_inside_author("https://dynobo.github.io/normcap/NormCap.exe", shared))
        self.assertFalse(third.url_inside_author("https://dynobo.github.io/other/NormCap.exe", shared))

    def test_nome_con_escape_si_legge_e_un_escape_strano_no(self):
        url = "https://gimlet.example/files/Gimlet%20Setup%201.2.3.exe"
        row = third.evaluate(card(name="Gimlet Setup"), 5000, release(name="Gimlet Setup 1.2.3.exe"), "windows/x64", DAY,
                             record("winget", url))
        self.assertTrue(row["passes"], row)
        self.assertEqual(row["asset"], "Gimlet Setup 1.2.3.exe")
        bad = "https://gimlet.example/files/gimlet-1.2.3-win-x64%2F..%2Fevil.exe"
        row = third.evaluate(card(), 5000, release(), "windows/x64", DAY, record("winget", bad))
        self.assertFalse(row["passes"], row)

    def test_tag_che_il_launcher_non_legge_non_prende_il_tasto(self):
        # Il tag "3.6.1rel" non si legge come versione: la voce non lega.
        url = "https://github.com/x/gimlet/releases/download/v1.2.3/gimlet-1.2.3-win-x64.exe"
        bad = release(tag="3.6.1rel")
        row = third.evaluate(card(), 5000, bad, "windows/x64", DAY, record("winget", url, version="3.6.1"))
        self.assertFalse(row["passes"])
        self.assertIn("tag", row["why"])

    def test_versione_a_quattro_numeri_non_uguale_a_tre(self):
        url = "https://github.com/x/gimlet/releases/download/v1.2.3/gimlet-1.2.3-win-x64.exe"
        row = third.evaluate(card(), 5000, release(tag="v1.2.3"), "windows/x64", DAY,
                             record("winget", url, version="1.2.3.1"))
        self.assertFalse(row["passes"])
        self.assertIn("versione", row["why"])

    def test_file_di_un_altra_versione_non_lega_questa_release(self):
        url = "https://github.com/x/gimlet/releases/download/v1.2.3/gimlet-1.2.3-win-x64.exe"
        rec = record("winget", url, version="9.9.9")
        self.assertIn("versione", third.evaluate(card(), 5000, release(), "windows/x64", DAY, rec)["why"])
        rec = record("winget", url, version="1.2.3")
        self.assertTrue(third.evaluate(card(), 5000, release(), "windows/x64", DAY, rec)["passes"])

    def test_senza_versione_dal_manifest_niente_tasto(self):
        url = "https://github.com/x/gimlet/releases/download/v1.2.3/gimlet-1.2.3-win-x64.exe"
        rec = record("winget", url, version=None)
        self.assertIn("versione", third.evaluate(card(), 5000, release(), "windows/x64", DAY, rec)["why"])

    def test_tipo_installer_non_installabile_rifiutato(self):
        url = "https://github.com/x/gimlet/releases/download/v1.2.3/gimlet-1.2.3-win-x64.exe"
        for kind in ("burn", "wix", "msi"):
            rec = record("winget", url, kind=kind)
            row = third.evaluate(card(), 5000, release(), "windows/x64", DAY, rec)
            self.assertFalse(row["passes"], kind)
            self.assertIn("installer", row["why"])

    def test_installer_x86_non_diventa_esito_x64_e_burn_resta_fuori(self):
        # GRAVE: il primo installer con hash non basta; servono architettura e tipo.
        manifest = ("PackageVersion: 1.2.3\nInstallers:\n"
                    f"- Architecture: x86\n  InstallerUrl: https://gimlet.example/a.exe\n  InstallerSha256: {OTHER}\n  InstallerType: burn\n"
                    f"- Architecture: x64\n  InstallerUrl: https://gimlet.example/a64.exe\n  InstallerSha256: {SHA}\n  InstallerType: nullsoft\n")
        picked = third.pick(third.winget_installers(manifest), "winget", "windows/x64")
        self.assertEqual(picked["url"], "https://gimlet.example/a64.exe")
        burn_only = ("PackageVersion: 1.2.3\nInstallers:\n"
                     f"- Architecture: x64\n  InstallerUrl: https://gimlet.example/a.exe\n  InstallerSha256: {SHA}\n  InstallerType: burn\n")
        self.assertIsNone(third.pick(third.winget_installers(burn_only), "winget", "windows/x64"))

    def test_openttd_machine_e_cloudcompare_senza_scope_non_sono_offerti(self):
        for app_id, scope in (("openttd", "machine"), ("cloudcompare", None)):
            name = f"{app_id}-1.2.3-win-x64.exe"
            url = f"https://{app_id}.example/{name}"
            rec = record("winget", url, scope=scope)
            with self.subTest(app=app_id):
                row = third.evaluate(card(app_id, website=f"https://{app_id}.example"), 5000,
                                     release(name=name), "windows/x64", DAY, rec)
                self.assertFalse(row["passes"], row)
                self.assertIn("macchina", row["why"])

    def test_il_cask_indietro_senza_digest_autore_non_rappresenta_l_ultima_release(self):
        latest = release(tag="v1.14.0")
        latest["assets"] = []
        stale = record("homebrew", "https://gimlet.example/Gimlet-1.13.1-arm64.dmg", version="1.13.1")
        row = third.evaluate(card(), 5000, latest, "macos/arm64", DAY, stale)
        self.assertFalse(row["passes"], row)
        self.assertIn("versione", row["why"])

    def test_homebrew_su_arm64_rifiuta_anche_un_solo_file_intel(self):
        cask = {"url": "https://gimlet.example/Gimlet-intel.dmg", "sha256": SHA, "version": "1.2.3"}
        self.assertIsNone(third.pick(third.homebrew_files(cask), "homebrew", "macos/arm64"))

    def test_winget_yaml_tiene_url_e_hash_nella_stessa_voce(self):
        manifest = f"""PackageVersion: 1.2.3
InstallerType: inno
Scope: user
Installers:
  -
    Architecture: x86
    InstallerUrl: >-
      https://gimlet.example/gimlet-x86.exe
    InstallerSha256: {OTHER}
    InstallerSwitches:
      Custom: "Scope: machine"
  -
    Architecture: x64
    InstallerUrl:
      https://gimlet.example/gimlet-x64.exe
    InstallerSha256: {SHA}
"""
        rows = third.winget_installers(manifest)
        self.assertEqual([(row["url"], row["sha256"]) for row in rows],
                         [("https://gimlet.example/gimlet-x86.exe", OTHER),
                          ("https://gimlet.example/gimlet-x64.exe", SHA)])
        self.assertEqual(third.pick(rows, "winget", "windows/x64")["scope"], "user")

    def test_scope_utente_e_scope_implicito_restano_ammessi(self):
        url = "https://github.com/x/gimlet/releases/download/v1.2.3/gimlet-1.2.3-win-x64.exe"
        for scope in ("user", None):
            row = third.evaluate(card(), 5000, release(), "windows/x64", DAY, record("winget", url, scope=scope))
            self.assertTrue(row["passes"], row)
            self.assertEqual(row.get("scope"), scope)

    def test_manifest_indietro_rifiutato_anche_con_hash_giusto(self):
        name = "gimlet-1.13.1-win-x64.exe"
        rec = record("winget", f"https://gimlet.example/{name}", version="1.13.1")
        row = third.evaluate(card(), 5000, release(tag="v1.14.0", name=name), "windows/x64", DAY, rec)
        self.assertFalse(row["passes"], row)
        self.assertIn("versione", row["why"])

    def test_manifest_indietro_rifiutato_con_hash_sbagliato(self):
        name = "gimlet-1.13.1-win-x64.exe"
        rec = record("winget", f"https://gimlet.example/{name}", sha=OTHER, version="1.13.1")
        row = third.evaluate(card(), 5000, release(tag="v1.14.0", name=name), "windows/x64", DAY, rec)
        self.assertFalse(row["passes"], row)
        self.assertIn("versione", row["why"])

    def test_hash_valido_ma_diverso_dal_pubblicato_rifiutato(self):
        # #527.2: un altro SHA-256 valido di 64 cifre non basta quando la
        # release pubblica il digest di quel file: devono coincidere.
        url = "https://github.com/x/gimlet/releases/download/v1.2.3/gimlet-1.2.3-win-x64.exe"
        rec = record("winget", url, sha=OTHER)
        row = third.evaluate(card(), 5000, release(), "windows/x64", DAY, rec)
        self.assertFalse(row["passes"])
        self.assertIn("hash", row["why"])

    def test_manifest_utente_dentro_l_autore_con_64bits_passa(self):
        shutter = card("shutter-encoder", repo="https://github.com/paulpacifico/shutter-encoder",
                       website="https://www.shutterencoder.com/", name="Shutter Encoder")
        url = "https://www.shutterencoder.com/Shutter%20Encoder%2020.5%20Windows%2064bits.exe"
        rec = record("winget", url, version="20.5", scope="user")
        this = release(tag="20.5", name="Shutter Encoder 20.5 Windows 64bits.exe")
        row = third.evaluate(shutter, 5000, this, "windows/x64", DAY, rec)
        self.assertTrue(row["passes"], row)
        self.assertEqual(row.get("scope"), "user")

    def test_manifest_avanti_rifiutato(self):
        # Una versione piu' nuova della release non e' ancora uscita
        # dall'autore: niente tasto finche' non c'e' la release.
        url = "https://gimlet.example/gimlet-1.2.4-win-x64.exe"
        rec = record("winget", url, version="1.2.4")
        row = third.evaluate(card(), 5000, release(), "windows/x64", DAY, rec)
        self.assertFalse(row["passes"])
        self.assertIn("versione", row["why"])

    def test_homebrew_su_arm64_prende_il_file_arm64(self):
        # GRAVE: senza scelta per arch, su arm64 passerebbe la build Intel.
        cask = {"url": "https://gimlet.example/Gimlet-intel.dmg", "sha256": OTHER, "version": "1.2.3",
                "variations": {"sequoia": {"url": "https://gimlet.example/Gimlet-arm64.dmg", "sha256": SHA}}}
        picked = third.pick(third.homebrew_files(cask), "homebrew", "macos/arm64")
        self.assertEqual((picked["url"], picked["sha256"]),
                         ("https://gimlet.example/Gimlet-arm64.dmg", SHA))
        intel_only = {"url": "https://gimlet.example/Gimlet-intel.dmg", "sha256": OTHER, "version": "1.2.3",
                      "variations": {"sequoia": {"url": "https://gimlet.example/Gimlet-intel.dmg", "sha256": OTHER}}}
        self.assertIsNone(third.pick(third.homebrew_files(intel_only), "homebrew", "macos/arm64"))

    def test_le_per_nome_non_si_contano(self):
        self.assertIsNone(third.pick([{"url": "", "sha256": SHA}], "winget", "windows/x64"))
        self.assertIsNone(third.pick([{"url": "https://gimlet.example/a.exe", "sha256": None}], "winget", "windows/x64"))

    def test_winget_yaml_e_homebrew_json_si_leggono(self):
        manifest = ("PackageVersion: 1.2.3\nInstallers:\n"
                    "- Architecture: x64\n  InstallerUrl: https://gimlet.example/a.exe\n"
                    f"  InstallerSha256: {SHA}\n  InstallerType: exe\n")
        rows = third.winget_installers(manifest)
        self.assertEqual(rows[0]["version"], "1.2.3")
        picked = third.pick(rows, "winget", "windows/x64")
        self.assertEqual((picked["url"], picked["kind"]), ("https://gimlet.example/a.exe", "exe"))
        cask = '{"url": "https://gimlet.example/Gimlet.dmg", "sha256": "%s", "version": "1.2.3"}' % SHA
        self.assertEqual(third.pick(third.homebrew_files(cask), "homebrew", "macos/arm64")["url"],
                         "https://gimlet.example/Gimlet.dmg")

    def test_cdn_di_github_dopo_github_va_bene_altrove_no(self):
        card = {"id": "gimlet", "name": "gimlet", "repo": "https://github.com/x/gimlet",
                "website": "https://gimlet.example", "stars": {"count": 5000}}
        cdn = "https://release-assets.githubusercontent.com/x/gimlet.exe"
        self.assertTrue(third._hop_ok(cdn, card, "github.com"))
        self.assertFalse(third._hop_ok(cdn, card, "www.gimlet.example"))

    def test_redirect_fuori_dall_autore_rifiutato_senza_scaricare(self):
        # GRAVE: il dominio della scheda che redirige altrove non vale.
        seen = []

        class Handler(http.server.BaseHTTPRequestHandler):
            def do_HEAD(self):
                seen.append(self.path)
                if self.path == "/start.exe":
                    self.send_response(302)
                    self.send_header("Location", "https://evil.example/stolen.exe")
                else:
                    self.send_response(200)
                    self.send_header("Content-Length", "10")
                self.end_headers()

            def log_message(self, *args):
                pass

        server = http.server.HTTPServer(("127.0.0.1", 0), Handler)
        threading.Thread(target=server.serve_forever, daemon=True).start()
        try:
            port = server.server_address[1]
            url = f"http://127.0.0.1:{port}/start.exe"
            final, total, error = third.resolve_chain(url, card())
            self.assertIsNotNone(error)
        finally:
            server.shutdown()
            server.server_close()

    def test_ogni_indirizzo_si_controlla_anche_quello_github(self):
        # GRAVE: niente scorciatoie, nemmeno per github.com: il secondo salto
        # che esce dall'autore rifiuta, e l'indirizzo ladro non si chiede mai.
        seen = []

        class FakeResponse:
            def __init__(self, status, headers):
                self.status = status
                self.headers = headers

            def __enter__(self):
                return self

            def __exit__(self, *args):
                return False

        class FakeOpener:
            def open(self, req, timeout=None):
                seen.append(req.full_url)
                if req.full_url == "https://github.com/x/gimlet/releases/download/v1.2.3/gimlet.exe":
                    return FakeResponse(302, {"Location": "https://evil.example/stolen.exe"})
                raise AssertionError(f"mai chiesto: {req.full_url}")

        url = "https://github.com/x/gimlet/releases/download/v1.2.3/gimlet.exe"
        final, total, error = third.resolve_chain(url, card(), opener=FakeOpener())
        self.assertIsNotNone(error)
        self.assertIn("autore", error)
        self.assertEqual(seen, [url])

    def test_errore_del_controllo_e_rifiuto(self):
        # GRAVE: se un salto non risponde, niente Installa.
        from urllib.error import HTTPError

        class Unreachable:
            def open(self, req, timeout=None):
                raise OSError("connessione caduta")

        url = "https://github.com/x/gimlet/releases/download/v1.2.3/gimlet.exe"
        final, total, error = third.resolve_chain(url, card(), opener=Unreachable())
        self.assertIsNotNone(error)

        class Broken:
            def open(self, req, timeout=None):
                raise HTTPError(url, 500, "guasto", {}, None)

        final, total, error = third.resolve_chain(url, card(), opener=Broken())
        self.assertIsNotNone(error)

        class FakeResponse:
            def __init__(self, status, headers):
                self.status = status
                self.headers = headers

            def __enter__(self):
                return self

            def __exit__(self, *args):
                return False

        seen = []

        class Downgrade:
            def open(self, req, timeout=None):
                seen.append(req.full_url)
                return FakeResponse(302, {"Location": req.full_url.replace("https://", "http://", 1)})

        start = "https://gimlet.example/gimlet-1.2.3-win-x64.exe"
        final, total, error = third.resolve_chain(start, card(), opener=Downgrade())
        self.assertIsNotNone(error, "http al posto di https non vale")
        self.assertIn("autore", error)
        self.assertEqual(seen, [start], "l'indirizzo http non si chiede mai")

        # #527.1: la prova parte da github.com come gli indirizzi veri: senza
        # il controllo `https://` in `_hop_ok`, il salto alla CDN in chiaro
        # passerebbe per l'eccezione della CDN di GitHub.
        cdn = "https://release-assets.githubusercontent.com/x/gimlet-1.2.3-win-x64.exe"
        seen_cdn = []

        class GithubCdnDowngrade:
            def open(self, req, timeout=None):
                seen_cdn.append(req.full_url)
                if req.full_url == start_github:
                    return FakeResponse(302, {"Location": cdn})
                return FakeResponse(302, {"Location": req.full_url.replace("https://", "http://", 1)})

        start_github = "https://github.com/x/gimlet/releases/download/v1.2.3/gimlet-1.2.3-win-x64.exe"
        final, total, error = third.resolve_chain(start_github, card(), opener=GithubCdnDowngrade())
        self.assertIsNotNone(error, "http al posto di https non vale")
        self.assertIn("autore", error)
        self.assertEqual(seen_cdn, [start_github, cdn], "l'indirizzo http non si chiede mai")

    def test_catena_https_locale_vera(self):
        # Server https vero in locale: la catena dentro l'autore si percorre,
        # il salto ladro si rifiuta prima di chiederlo.
        import os
        import shutil
        import ssl
        import subprocess
        import tempfile
        from urllib.parse import urlparse

        if shutil.which("openssl") is None:
            self.skipTest("serve openssl per il server https di prova")
        tmp = tempfile.mkdtemp(prefix="terzi-https-")
        try:
            key = os.path.join(tmp, "chiave.pem")
            crt = os.path.join(tmp, "cert.pem")
            subprocess.run(["openssl", "req", "-x509", "-newkey", "rsa:2048", "-keyout", key,
                            "-out", crt, "-days", "1", "-nodes", "-subj", "/CN=127.0.0.1",
                            "-addext", "subjectAltName=IP:127.0.0.1"], check=True,
                           capture_output=True, timeout=60)

            seen = []

            class Handler(http.server.BaseHTTPRequestHandler):
                def _send(self, status, headers, body=b""):
                    self.send_response(status)
                    for name, value in headers:
                        self.send_header(name, value)
                    self.end_headers()
                    if self.command == "GET":
                        self.wfile.write(body)

                def do_HEAD(self):
                    self.do_GET()

                def do_GET(self):
                    seen.append(self.path)
                    if self.path == "/partenza.exe":
                        self._send(302, [("Location", f"https://127.0.0.1:{self.server.server_address[1]}/finale.exe")])
                    elif self.path == "/ladra.exe":
                        self._send(302, [("Location", "https://evil.example/rubato.exe")])
                    else:
                        self._send(200, [("Content-Length", "10")], b"0123456789")

                def log_message(self, *args):
                    pass

            server = http.server.HTTPServer(("127.0.0.1", 0), Handler)
            context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
            context.load_cert_chain(crt, key)
            server.socket = context.wrap_socket(server.socket, server_side=True)
            threading.Thread(target=server.serve_forever, daemon=True).start()
            try:
                port = server.server_address[1]
                local = card(website="https://127.0.0.1/")
                old = os.environ.get("SSL_CERT_FILE")
                os.environ["SSL_CERT_FILE"] = crt
                try:
                    final, total, error = third.resolve_chain(f"https://127.0.0.1:{port}/partenza.exe", local)
                    self.assertIsNone(error, error)
                    self.assertEqual(urlparse(final).path, "/finale.exe")
                    self.assertEqual(total, 10)
                    self.assertEqual(seen, ["/partenza.exe", "/finale.exe"], "ogni salto si chiede davvero")
                    seen.clear()
                    final, total, error = third.resolve_chain(f"https://127.0.0.1:{port}/ladra.exe", local)
                    self.assertIsNotNone(error)
                    self.assertEqual(seen, ["/ladra.exe"], "il salto ladro non si chiede")
                finally:
                    if old is None:
                        del os.environ["SSL_CERT_FILE"]
                    else:
                        os.environ["SSL_CERT_FILE"] = old
            finally:
                server.shutdown()
                server.server_close()
        finally:
            shutil.rmtree(tmp, ignore_errors=True)

    def test_nome_file_ambiguo_non_si_rinomina(self):
        # GRAVE: se il nome non dice l'architettura giusta o è di un altro
        # componente, niente Installa (niente scelta da fuori).
        arch = record("winget", "https://gimlet.example/gimlet-1.2.3-win-x86.exe")
        row = third.evaluate(card(), 5000, release(), "windows/x64", DAY, arch)
        self.assertFalse(row["passes"])
        other = record("winget", "https://gimlet.example/veans-1.2.3-win-x64.exe")
        row = third.evaluate(card(), 5000, release(), "windows/x64", DAY, other)
        self.assertFalse(row["passes"])
        self.assertIn("architettura", row["why"])

    def test_versione_nel_nome_del_file_deve_essere_quella_del_file(self):
        # GRAVE: il nome che nomina un'altra versione non vale, anche con hash giusto.
        # Il punto dell'estensione non deve bloccare il match: il nome si legge senza
        # estensione, in qualsiasi posizione tra trattini o underscore.
        for name in ["gimlet-win-x64-2.0.0.exe", "gimlet-2.0.0-win-x64.exe", "2.0.0-gimlet-win-x64.exe",
                     "gimlet-v2.0.0-win-x64.exe", "gimlet-1.2.3.4-win-x64.exe", "gimlet-2.0.0win-x64.exe",
                     "gimlet-2.0.0.-win-x64.exe", "gimlet-v2.0.0_-win-x64.exe", "gimlet-2.0.0.1-win-x64.exe"]:
            stale = record("winget", f"https://gimlet.example/{name}")
            row = third.evaluate(card(), 5000, release(), "windows/x64", DAY, stale)
            self.assertFalse(row["passes"], name)
            self.assertIn("un'altra versione", row["why"])
        latest = record("winget", "https://gimlet.example/latest/win64/gimlet-setup.exe", version="1.2.3")
        row = third.evaluate(card(), 5000, release(), "windows/x64", DAY, latest)
        self.assertTrue(row["passes"], row)
        nodots = record("winget", "https://gimlet.example/gimlet-win-x64.exe")
        row = third.evaluate(card(), 5000, release(), "windows/x64", DAY, nodots)
        self.assertTrue(row["passes"], row)
        for name, version in [("gimlet-win-x64-1.2.3.exe", "1.2.3"), ("1.2.3-gimlet-win-x64.exe", "1.2.3"),
                              ("gimlet-v1.2.3-win-x64.exe", "1.2.3"), ("gimlet-1.2.3.4-win-x64.exe", "1.2.3.4")]:
            matching = record("winget", f"https://gimlet.example/{name}", version=version)
            this = release(tag=f"v{version}")
            row = third.evaluate(card(), 5000, this, "windows/x64", DAY, matching)
            self.assertTrue(row["passes"], (name, row))

    def test_nome_ambiguo_non_si_rinomina_neanche_con_preferred(self):
        # La scelta da fuori non salva un nome di un altro componente: niente tasto.
        no_digest = release()
        no_digest["assets"][0].pop("digest")
        candidate = {"gimlet": {"windows/x64": record("winget", "https://gimlet.example/other-1.2.3-win-x64.exe")}}
        picks = {"gimlet": {"windows/x64": "gimlet-1.2.3-win-x64.exe"}}
        results = tool.evaluate([card()], {}, {"gimlet": no_digest}, picks, DAY,
                                head=lambda url: True, resolve=resolve_ok(), third_party=candidate)
        row = results["windows/x64"]["gimlet"]
        self.assertFalse(row["passes"], row)
        self.assertIn("architettura", row["why"])

    def test_tag_nell_indirizzo_deve_essere_quella_del_file(self):
        # GRAVE: l'indirizzo che nomina un'altra versione non vale.
        stale = record("winget", "https://gimlet.example/releases/2.0.0/gimlet-1.2.3-win-x64.exe")
        row = third.evaluate(card(), 5000, release(), "windows/x64", DAY, stale)
        self.assertFalse(row["passes"])
        self.assertIn("tag", row["why"])
        fresh = record("winget", "https://gimlet.example/releases/1.2.3/gimlet-1.2.3-win-x64.exe")
        row = third.evaluate(card(), 5000, release(), "windows/x64", DAY, fresh)
        self.assertTrue(row["passes"], row)
        nodots = record("winget", "https://gimlet.example/latest/win64/gimlet-setup.exe")
        row = third.evaluate(card(), 5000, release(), "windows/x64", DAY, nodots)
        self.assertTrue(row["passes"], row)

    def test_versione_nel_pezzo_dell_indirizzo_deve_essere_quella_del_file(self):
        # #527.3: anche un pezzo come `release-1.2.3` porta una versione e deve
        # essere quella del file: un nome senza versione non lo salva.
        url = "https://gimlet.example/release-1.2.3/gimlet-win-x64.exe"
        rec = record("winget", url, version="9.9.9")
        row = third.evaluate(card(), 5000, release(tag="v9.9.9"), "windows/x64", DAY, rec)
        self.assertFalse(row["passes"])
        self.assertIn("tag", row["why"])

    def test_cask_indietro_su_mac_ferma_la_pipeline(self):
        cask = {"url": "https://gimlet.example/Gimlet-1.13.1-arm64.dmg", "sha256": SHA, "version": "1.13.1"}
        picked = third.pick(third.homebrew_files(cask), "homebrew", "macos/arm64")
        candidate = {"gimlet": {"macos/arm64": picked}}
        results = tool.evaluate([card()], {}, {"gimlet": release(tag="v1.14.0")}, {}, DAY,
                                head=lambda url: True, resolve=resolve_ok(size=10),
                                third_party=candidate)
        row = results["macos/arm64"]["gimlet"]
        self.assertFalse(row["passes"], row)
        self.assertIn("versione", row["why"])


class ThirdFlow(unittest.TestCase):
    def test_terzo_canale_accende_il_tasto_dove_il_digest_manca(self):
        no_digest = release()
        no_digest["assets"][0].pop("digest")
        url = "https://github.com/x/gimlet/releases/download/v1.2.3/gimlet-1.2.3-win-x64.exe"
        results = tool.evaluate([card()], {}, {"gimlet": no_digest}, {}, DAY,
                                head=lambda url: True, resolve=resolve_ok(),
                                third_party={"gimlet": {"windows/x64": record("winget", url)}})
        row = results["windows/x64"]["gimlet"]
        self.assertTrue(row["passes"], row)
        self.assertEqual(row["source"], "winget")
        auto, results = tool.build([card()], {}, {"gimlet": no_digest}, {}, None, None, DAY,
                                   fetcher=lambda url: None, head=lambda url: True, resolve=resolve_ok(),
                                   third_party={"gimlet": {"windows/x64": record("winget", url)}})
        entry = auto["windows"]["x64"]["gimlet"]
        self.assertEqual((entry["source"], entry["url"], entry["kind"]), ("winget", url, "SetupExe"))
        self.assertTrue(results["windows/x64"]["gimlet"]["offered"])
        tool.validate(auto, {"gimlet"}, {})

    def test_redirect_fuori_dall_autore_spegne_il_tasto(self):
        no_digest = release()
        no_digest["assets"][0].pop("digest")
        url = "https://github.com/x/gimlet/releases/download/v1.2.3/gimlet-1.2.3-win-x64.exe"
        results = tool.evaluate([card()], {}, {"gimlet": no_digest}, {}, DAY,
                                head=lambda url: True,
                                resolve=lambda url, card: (url, 10, "un salto esce dal dominio"),
                                third_party={"gimlet": {"windows/x64": record("winget", url)}})
        self.assertFalse(results["windows/x64"]["gimlet"]["passes"])

    def test_esito_terzo_scade_dopo_30_giorni_come_gli_altri(self):
        fresh = {"date": str(FRESH_DAY), "tag": "v1.2.3", "asset": "gimlet-1.2.3-win-x64.exe", "kind": "SetupExe",
                 "sha256": SHA, "size": 10, "source": "winget", "url": "https://gimlet.example/a.exe",
                 "sample": tool.in_sample("gimlet")}
        self.assertTrue(tool.is_fresh(fresh, DAY))
        old = dict(fresh, date=str(STALE_DAY))
        self.assertFalse(tool.is_fresh(old, DAY))
        tool.validate({"windows": {"x64": {"gimlet": dict(fresh, date="2026-11-30")}}}, {"gimlet"}, {})


if __name__ == "__main__":
    unittest.main()
