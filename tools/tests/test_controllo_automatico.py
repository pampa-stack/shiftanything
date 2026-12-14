"""Il controllo automatico (#208): lo standard da script, e «Installa» solo dove il launcher sa installare quel pacchetto."""

import io
import json
import os
import shutil
import struct
import subprocess
import sys
import tempfile
import unittest
from datetime import date, timedelta
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import controllo_automatico as tool
from controllo_github import Releases
import lettura_archivio_linux as archivio
import lettura_statica_mac as lettura
import standard_installabile as standard
from dipendenze_prove import richiede_jsonschema

SHA = "a" * 64
OTHER = "b" * 64
DAY = date(2026, 11, 30)
DIGEST = {"name": "alpha-1.2.3-linux-x86_64.AppImage", "size": 10, "digest": f"sha256:{SHA}",
          "browser_download_url": "https://github.com/x/alpha/releases/download/v1.2.3/alpha-1.2.3-linux-x86_64.AppImage"}
PLAIN = {"name": "beta-1.0-linux-x86_64.AppImage", "size": 10,
         "browser_download_url": "https://github.com/x/beta/releases/download/v1.0/beta-1.0-linux-x86_64.AppImage"}
MANIFEST = {"name": "SHA256SUMS.txt", "size": 100, "browser_download_url": "https://github.com/x/beta/releases/download/v1.0/SHA256SUMS.txt"}


def release(repo, tag, *assets, prerelease=False, published="2026-11-01T10:00:00Z"):
    return {"tag_name": tag, "draft": False, "prerelease": prerelease, "html_url": f"https://github.com/{repo}/releases/tag/{tag}",
            "published_at": published, "assets": list(assets)}


def card(app_id, stars=5000, repo=None, name=None):
    return {"id": app_id, "name": name or app_id, "repo": repo or f"https://github.com/x/{app_id}", "stars": {"count": stars}}


def asset(repo, tag, name, digest=SHA):
    row = {"name": name, "size": 10, "browser_download_url": f"https://github.com/{repo}/releases/download/{tag}/{name}"}
    return {**row, "digest": f"sha256:{digest}"} if digest else row


def candidate_github(data):
    class GitHub:
        calls = points = 0

        def read(self, repos, save):
            self.calls += 1
            for repo in repos:
                save(repo, {**data, "license": "MIT", "stars": 9})
            return {}

    return GitHub()


def write_candidate(path, package=None):
    source = path / "homebrew.jsonl"
    row = {"fonte": "homebrew", "id_fonte": "gimlet", "nome": "gimlet",
           "repo": "https://github.com/x/gimlet", "pacchetti": [], "ultima_release": {"tag": "1.2.3"}}
    if package:
        row["pacchetti"].append({"sistema": "macos", "canale": "homebrew", "url": package["browser_download_url"],
                                 "sha256": SHA, "arch": "arm64", "scope": "user"})
    source.write_text(json.dumps(row) + "\n", encoding="utf-8")
    return source


def reading(rule="nessuna", sha=SHA, **app):
    found = {"bundle_id": "org.gimlet.app", "bundle_name": "Gimlet", "team": "ABCDE12345", "minimum_macos": "13.0", "version": "1.2.3"}
    return {"sha256": sha, "rule": rule, "why": "" if rule == "nessuna" else "motivo", "app": {**found, **app}}


class Standard(unittest.TestCase):
    """I criteri: stelle, release stabile e recente, pacchetto del componente, hash."""

    APPIMAGE = asset("x/gimlet", "v1.2.3", "gimlet-1.2.3-linux-x86_64.AppImage")

    def row(self, data, stars=5000, system="linux/x64", day=DAY):
        return standard.evaluate(card("gimlet"), stars, data, system, day)

    def test_chi_ha_tutto_passa(self):
        row = self.row(release("x/gimlet", "v1.2.3", self.APPIMAGE))
        self.assertTrue(row["passes"], row["why"])
        self.assertEqual((row["asset"], row["sha256"]), (self.APPIMAGE["name"], SHA))

    def test_una_scheda_repo_non_offre_installa_anche_con_un_asset_omonimo(self):
        project = {**card("gimlet"), "delivery": "repo"}
        data = release("x/gimlet", "v1.2.3", self.APPIMAGE)
        auto, results = tool.build([project], {}, {"gimlet": data}, today=DAY,
                                   head=lambda url: self.fail("una scheda repo non legge il pacchetto"))
        self.assertFalse(auto)
        self.assertFalse(results["linux/x64"]["gimlet"]["passes"])
        self.assertIn("gimlet", tool.repo_list([project], {}, results))

    def test_le_stelle_non_escludono_un_pacchetto_installabile(self):
        data = release("x/gimlet", "v1.2.3", self.APPIMAGE)
        self.assertTrue(self.row(data, stars=1)["passes"])
        self.assertTrue(self.row(data, stars=None)["passes"])

    def test_una_release_vecchia_o_non_stabile_non_passa(self):
        old = release("x/gimlet", "v1.2.3", self.APPIMAGE, published="2023-01-01T00:00:00Z")
        self.assertIn("più vecchia", self.row(old)["why"])
        self.assertFalse(self.row(release("x/gimlet", "v1.2.3", self.APPIMAGE, prerelease=True))["passes"])
        self.assertFalse(self.row(release("x/gimlet", "v2.0.0-rc1", self.APPIMAGE))["passes"])
        self.assertFalse(self.row({"missing": True})["passes"])

    def test_il_confine_dei_tre_anni(self):
        def aged(days):
            published = f"{(DAY - timedelta(days=days)).isoformat()}T12:00:00Z"
            return self.row(release("x/gimlet", "v1.2.3", self.APPIMAGE, published=published))["passes"]

        self.assertEqual((aged(1095), aged(1096)), (True, False))

    def test_senza_hash_pubblicato_niente(self):
        data = release("x/gimlet", "v1.2.3", asset("x/gimlet", "v1.2.3", self.APPIMAGE["name"], digest=None))
        self.assertEqual(self.row(data)["why"], "nessun hash pubblicato per il pacchetto")

    def test_il_solo_manifesto_non_basta_e_un_file_di_un_altro_repository_neanche(self):
        plain = asset("x/gimlet", "v1.2.3", self.APPIMAGE["name"], digest=None)
        sums = asset("x/gimlet", "v1.2.3", "SHA256SUMS.txt", digest=None)
        self.assertEqual(self.row(release("x/gimlet", "v1.2.3", plain, sums))["why"], "nessun hash pubblicato per il pacchetto")
        foreign = asset("other/gimlet", "v1.2.3", self.APPIMAGE["name"])
        self.assertFalse(self.row(release("x/gimlet", "v1.2.3", foreign))["passes"])

    def test_un_pacchetto_di_un_altro_componente_si_rifiuta(self):
        # #447: nella release di Vikunja c'è anche `veans`, un altro programma.
        vikunja = card("vikunja", repo="https://github.com/go-vikunja/vikunja", name="Vikunja")
        veans = asset("go-vikunja/vikunja", "v2.8.0", "veans-v2.8.0-darwin-10.15-arm64-full.zip")
        own = asset("go-vikunja/vikunja", "v2.8.0", "Vikunja.Desktop-v2.8.0-mac-arm64.dmg", digest=OTHER)
        alone = standard.evaluate(vikunja, 5000, release("go-vikunja/vikunja", "v2.8.0", veans), "macos/arm64", DAY)
        self.assertEqual(alone["why"], "solo pacchetti di un altro componente")
        both = standard.evaluate(vikunja, 5000, release("go-vikunja/vikunja", "v2.8.0", veans, own), "macos/arm64", DAY,
                                 preferred=veans["name"])
        self.assertEqual(both["asset"], own["name"], "neanche se la scelta arriva da fuori")

    def test_nomi_dello_stesso_programma_e_nomi_di_altri(self):
        names = standard.aliases(card("open-webui", name="Open WebUI"))
        for mine in ("open-webui-1.2.0-x86_64.AppImage", "OpenWebUI_1.2.0_amd64.AppImage", "Open.WebUI.Desktop-Setup.exe",
                     "windows-x86_64-installer.zip"):
            self.assertTrue(standard.same_component(mine, names), mine)
        for other in ("open-webui-cli-1.2.0-linux-amd64.tar.gz", "pipelines-1.2.0-linux-amd64.zip", "open-webui-server.AppImage"):
            self.assertFalse(standard.same_component(other, names), other)

    def test_codexbar_desktop_non_e_il_componente_della_barra_menu(self):
        repo = "steipete/CodexBar"
        scheda = card("codexbar", repo=f"https://github.com/{repo}", name="CodexBar")
        linux = asset(repo, "v1.0", "CodexBarDesktop-v1.0-linux-x86_64.tar.gz")
        mac = asset(repo, "v1.0", "CodexBar-macos-universal-1.0.zip")
        data = release(repo, "v1.0", linux, mac)
        self.assertFalse(standard.evaluate(scheda, 5000, data, "linux/x64", DAY, preferred=linux["name"])["passes"])
        self.assertEqual(standard.evaluate(scheda, 5000, data, "macos/arm64", DAY)["asset"], mac["name"])

    def test_il_nome_del_file_puo_avere_spazi_dentro_come_nel_launcher(self):
        # Come `valid_file_name` in Rust: spazi dentro, mai ai bordi, niente `..` ne' nomi da Windows.
        self.assertTrue(tool.asset_name_ok("Shutter Encoder 20.5 Windows 64bits.exe"))
        self.assertTrue(tool.asset_name_ok("gimlet-1.2.3-win-x64.exe"))
        for bad in ("", " condotto.exe", "condotto.exe ", ".condotto.exe", "-condotto.exe", "condotto..exe",
                    "CON.exe", "prn.txt", "a" * 201, "condotto\xe9.exe", "condotto/c.exe"):
            self.assertFalse(tool.asset_name_ok(bad), bad)

    def test_64bits_e_32bits_sono_parole_di_architettura(self):
        # Il nome scritto dall'autore dice "64bits": e' il programma, non un altro componente.
        names = standard.aliases(card("shutter-encoder", name="Shutter Encoder"))
        self.assertTrue(standard.same_component("Shutter Encoder 20.5 Windows 64bits.exe", names))
        self.assertTrue(standard.same_component("shutter-encoder-20.5-linux-64bits.AppImage", names))
        self.assertTrue(standard.same_component("app-1.0-win-32bits.exe", standard.aliases(card("app", name="App"))))
        other = standard.aliases(card("open-webui", name="Open WebUI"))
        self.assertFalse(standard.same_component("open-webui-64bits-cli-1.2.0-linux-amd64.tar.gz", other))

    def test_sistema_e_chip_giusti(self):
        files = ["gimlet-linux-arm64.AppImage", "gimlet-windows-x64.exe", "gimlet-macos-x64.dmg", "gimlet-1.0.tar.gz"]
        data = release("x/gimlet", "v1.0", *[asset("x/gimlet", "v1.0", name) for name in files])
        self.assertFalse(self.row(data)["passes"], "niente per Linux x64")
        self.assertFalse(self.row(data, system="macos/arm64")["passes"], "il dmg è solo Intel")
        self.assertEqual(self.row(data, system="windows/x64")["asset"], "gimlet-windows-x64.exe")


class Flusso(unittest.TestCase):
    """`build` senza rete: cosa accende il tasto, cosa registra una regola, cosa non entra."""

    def build(self, cards, releases_by_id, mac=None, verified=None, previous=None, manifests=None, head=lambda url: True, day=DAY):
        return tool.build(cards, verified or {}, releases_by_id, {}, mac or {}, previous, day,
                          fetcher=lambda url: (manifests or {}).get(url), head=head)

    def linux(self, name="gimlet-1.2.3-linux-x86_64.AppImage", *more):
        return {"gimlet": release("x/gimlet", "v1.2.3", asset("x/gimlet", "v1.2.3", name), *more)}

    def test_un_appimage_che_passa_accende_il_tasto(self):
        auto, results = self.build([card("gimlet")], self.linux())
        self.assertEqual(auto["linux"]["x64"]["gimlet"], {
            "date": "2026-11-30", "tag": "v1.2.3", "asset": "gimlet-1.2.3-linux-x86_64.AppImage", "kind": "AppImage",
            "sha256": SHA, "size": 10, "source": "digest", "sample": tool.in_sample("gimlet")})
        self.assertTrue(results["linux/x64"]["gimlet"]["offered"])
        tool.validate(auto, {"gimlet"}, {})

    def test_un_deb_passa_lo_standard_ma_non_ha_il_tasto(self):
        auto, results = self.build([card("gimlet")], self.linux("gimlet_1.2.3_amd64.deb"))
        self.assertEqual(auto, {})
        self.assertEqual((results["linux/x64"]["gimlet"]["passes"], results["linux/x64"]["gimlet"]["offered"]), (True, False))

    def test_file_che_non_si_scarica_o_sha256sums_diverso_non_passa(self):
        auto, _ = self.build([card("gimlet")], self.linux(), head=lambda url: False)
        self.assertEqual(auto, {})
        manifest = asset("x/gimlet", "v1.2.3", "SHA256SUMS.txt")
        text = f"{OTHER}  gimlet-1.2.3-linux-x86_64.AppImage\n"
        auto, results = self.build([card("gimlet")], self.linux("gimlet-1.2.3-linux-x86_64.AppImage", manifest),
                                   manifests={manifest["browser_download_url"]: text})
        self.assertEqual(auto, {})
        self.assertIn("non coincidono", results["linux/x64"]["gimlet"]["why"])

    def test_manifesto_pubblicato_deve_includere_il_pacchetto_in_modo_stretto(self):
        nome = "gimlet-1.2.3-linux-x86_64.AppImage"
        manifest = asset("x/gimlet", "v1.2.3", "SHA256SUMS.txt")
        releases = self.linux(nome, manifest)
        for file in ("altro.AppImage", nome):
            with self.subTest(file=file):
                auto, esiti = tool.build([card("gimlet")], {}, releases, today=DAY,
                                         fetcher=lambda _: f"{SHA}  {file}",
                                         head=lambda _: True, require_listed=True)
                self.assertEqual(esiti["linux/x64"]["gimlet"]["passes"], file == nome)
                self.assertEqual("gimlet" in auto.get("linux", {}).get("x64", {}), file == nome)

    def mac(self, rule="nessuna", name="Gimlet-1.2.3-arm64.dmg", **app):
        return self.build([card("gimlet")], {"gimlet": release("x/gimlet", "v1.2.3", asset("x/gimlet", "v1.2.3", name))},
                          mac={"gimlet": reading(rule, **app)})

    def test_mac_notarizzata_porta_la_sua_identita(self):
        auto, _ = self.mac()
        entry = auto["macos"]["arm64"]["gimlet"]
        self.assertEqual(entry["mac"], {"bundle_id": "org.gimlet.app", "bundle_name": "Gimlet", "team": "ABCDE12345",
                                        "minimum_macos": "13.0"})
        self.assertNotIn("rule", entry)
        tool.validate(auto, {"gimlet"}, {})

    def test_clipy_resta_senza_offerta_dopo_la_lettura_mac(self):
        repo = "Clipy/Clipy"
        name = "Clipy_1.4.2.dmg"
        cards = [card("clipy", repo=f"https://github.com/{repo}")]
        found = {"clipy": release(repo, "1.4.2", asset(repo, "1.4.2", name))}
        mac = {"clipy": reading(version="1.4.2", bundle_id="com.clipy-app.Clipy", bundle_name="Clipy")}
        auto, results = self.build(cards, found, mac=mac)
        self.assertFalse(results["macos/arm64"]["clipy"]["offered"])
        self.assertIn("Accessibilità", results["macos/arm64"]["clipy"]["note"])
        self.assertNotIn("clipy", auto.get("macos", {}).get("arm64", {}))

        previous = {"macos": {"arm64": {"clipy": {"date": DAY.isoformat(), "asset": name}}}}
        auto, _ = self.build(cards, found, mac=mac, previous=previous)
        kept = auto["macos"]["arm64"]["clipy"]
        self.assertEqual(kept["asset"], name)
        self.assertFalse(tool.is_fresh(kept, DAY))

    def test_mac_con_una_regola_mancante_la_scrive_e_non_offre(self):
        auto, results = self.mac("installatore_pkg")
        entry = auto["macos"]["arm64"]["gimlet"]
        self.assertEqual((entry["rule"], entry["mac"]["bundle_id"]), ("installatore_pkg", "org.gimlet.app"))
        self.assertFalse(results["macos/arm64"]["gimlet"]["offered"])
        self.assertEqual(tool.counts({}, auto, DAY)["macos/arm64"], {"prima": 0, "dopo": 0})
        tool.validate(auto, {"gimlet"}, {})

    def test_mac_con_una_regola_che_il_launcher_ha_conta_il_tasto(self):
        auto, _ = self.mac("licenza_dmg_con_consenso")
        self.assertEqual(tool.counts({}, auto, DAY)["macos/arm64"], {"prima": 0, "dopo": 1})
        tool.validate(auto, {"gimlet"}, {})

    def test_senza_apple_niente_team_e_il_programma_nudo_ha_il_suo_nome(self):
        auto, _ = self.mac("apri_senza_firma_con_consenso", signature="non_developer_id")
        self.assertNotIn("team", auto["macos"]["arm64"]["gimlet"]["mac"])
        bare = {"sha256": SHA, "rule": "eseguibile_senza_app", "why": "motivo", "app": None,
                "inner": None, "programs": ["bin/helper", "bin/gimlet"]}
        auto, _ = self.build([card("gimlet")], {"gimlet": release("x/gimlet", "v1", asset("x/gimlet", "v1", "gimlet-macos-arm64.zip"))},
                             mac={"gimlet": bare})
        self.assertEqual(auto["macos"]["arm64"]["gimlet"]["mac"], {"program": "bin/gimlet"})
        tool.validate(auto, {"gimlet"}, {})

    def test_mac_non_firmata_o_non_letta_resta_fuori(self):
        self.assertEqual(self.mac("fuori")[0], {})
        auto, results = self.build([card("gimlet")], {"gimlet": release("x/gimlet", "v1.2.3", asset("x/gimlet", "v1.2.3", "Gimlet-arm64.dmg"))},
                                   mac={"gimlet": reading(sha=OTHER)})
        self.assertEqual(auto, {}, "la lettura di un altro file non vale")

    def test_due_schede_della_stessa_app_ne_accendono_una(self):
        cards = [card("gimlet"), card("gamma")]
        found = {i: release(f"x/{i}", "v1.2.3", asset(f"x/{i}", "v1.2.3", f"{i}-arm64.dmg")) for i in ("gimlet", "gamma")}
        auto, results = self.build(cards, found, mac={"gimlet": reading(), "gamma": reading()})
        self.assertEqual(list(auto["macos"]["arm64"]), ["gimlet"])
        self.assertIn("gimlet", results["macos/arm64"]["gamma"]["note"])

    def test_versione_diversa_o_identita_gia_presa_non_hanno_il_tasto(self):
        # Trovati installando davvero: il launcher li avrebbe rifiutati dopo il tasto.
        for version in ("10.0.3 (build 6610)", "2.4.1.2_stable", "1.2.2"):
            self.assertEqual(self.mac(version=version)[0], {}, version)
        found = {"gimlet": release("x/gimlet", "v1.2.3", asset("x/gimlet", "v1.2.3", "Gimlet-arm64.dmg"))}
        auto, results = tool.build([card("gimlet")], {}, found, {"_bundles": {"org.gimlet.app": "compiled"}},
                                   {"gimlet": reading()}, None, DAY, fetcher=lambda url: None, head=lambda url: True)
        self.assertEqual(auto, {})
        self.assertIn("compiled", results["macos/arm64"]["gimlet"]["note"])

    def test_con_il_consenso_un_numero_di_versione_illeggibile_non_ha_il_tasto(self):
        found = {"gimlet": release("x/gimlet", "v2.2.1.6", asset("x/gimlet", "v2.2.1.6", "Gimlet-arm64.dmg"))}
        auto, results = self.build([card("gimlet")], found, mac={"gimlet": reading("apri_senza_firma_con_consenso")})
        self.assertEqual(auto, {})
        self.assertIn("v2.2.1.6", results["macos/arm64"]["gimlet"]["note"])

    def test_un_esito_che_non_passa_piu_resta_scaduto(self):
        auto, _ = self.build([card("gimlet")], self.linux())
        later, _ = self.build([card("gimlet")], {"gimlet": {"missing": True}}, previous=auto)
        entry = later["linux"]["x64"]["gimlet"]
        self.assertFalse(tool.is_fresh(entry, DAY), "non offre più niente")
        self.assertEqual(entry["asset"], auto["linux"]["x64"]["gimlet"]["asset"], "ma l'app installata resta descritta")
        proven, _ = self.build([card("gimlet")], {}, previous=auto, verified={"linux": {"x64": ["gimlet"]}})
        self.assertEqual(proven, {}, "una prova vera lo sostituisce")

    def test_windows_ha_il_tasto_per_i_formati_che_l_installazione_generica_prende(self):
        for name, kind in (("gimlet-setup-x64.exe", "SetupExe"), ("gimlet-win-x64.zip", "PortableZip")):
            data = {"gimlet": release("x/gimlet", "v1", asset("x/gimlet", "v1", name))}
            auto, results = self.build([card("gimlet")], data)
            self.assertEqual((results["windows/x64"]["gimlet"]["passes"], results["windows/x64"]["gimlet"]["offered"]), (True, True), name)
            self.assertEqual(auto["windows"]["x64"]["gimlet"]["kind"], kind, name)

    def test_ambito_utente_del_canale_terzo_passa_la_validazione(self):
        """Codex #537: un manifest winget con ambito utente è legittimo (installa per utente
        senza chiedere nulla) e non deve far fallire la generazione dei dati."""
        entry = {"date": "2026-11-30", "tag": "v1.2.3", "asset": "gimlet-1.2.3-win-x64.exe", "kind": "SetupExe",
                 "sha256": "a" * 64, "size": 10, "source": "winget",
                 "url": "https://github.com/x/gimlet/releases/download/v1.2.3/gimlet-1.2.3-win-x64.exe",
                 "scope": "user", "sample": tool.in_sample("gimlet")}
        tool.validate({"windows": {"x64": {"gimlet": entry}}}, {"gimlet"}, {})
        for change, reason in (({"scope": "tutti"}, "ambito"),
                               ({"scope": "machine"}, "macchina"),
                               ({"file_version": "1.2.2"}, "versione della release")):
            with self.subTest(change=change), self.assertRaisesRegex(tool.Refused, reason):
                tool.validate({"windows": {"x64": {"gimlet": dict(entry, **change)}}}, {"gimlet"}, {})

    def test_windows_offre_gli_msi_con_ambito_letto(self):
        row = {"passes": True, "asset": "gimlet-x64.msi", "tag": "v1", "sha256": "a" * 64, "bytes": 10, "suffix": ".msi"}
        per_utente = {"gimlet": {"sha256": "a" * 64, "per_user": True, "why": ""}}
        entry, why = tool.entry_of("gimlet", "windows/x64", row, {}, DAY, windows=per_utente)
        self.assertEqual((entry["kind"], why), ("Msi", ""))
        per_macchina = {"gimlet": {"sha256": "a" * 64, "per_user": False, "why": "ALLUSERS=1: installazione per macchina"}}
        entry, why = tool.entry_of("gimlet", "windows/x64", row, {}, DAY, windows=per_macchina)
        self.assertEqual((entry["scope"], why), ("machine", ""))
        tool.validate({"windows": {"x64": {"gimlet": entry}}}, {"gimlet"}, {})
        azione = {"gimlet": {**per_macchina["gimlet"], "why": "azione da amministratore: esempio"}}
        self.assertIsNone(tool.entry_of("gimlet", "windows/x64", row, {}, DAY, windows=azione)[0])
        entry, why = tool.entry_of("gimlet", "windows/x64", row, {}, DAY)
        self.assertEqual((entry, why), (None, "pacchetto Windows non ancora letto"))
        scambiato = {**row, "sha256": "b" * 64}
        entry, why = tool.entry_of("gimlet", "windows/x64", scambiato, {}, DAY, windows=per_utente)
        self.assertEqual((entry, why), (None, "pacchetto Windows non ancora letto"))
        for name in ("gimlet-win-x64.7z", "gimlet-x64.msix"):
            row = {"passes": True, "asset": name, "tag": "v1", "sha256": "a" * 64, "bytes": 10, "suffix": Path(name).suffix}
            entry, why = tool.entry_of("gimlet", "windows/x64", row, {}, DAY)
            self.assertIsNone(entry, name)
            self.assertIn("non installa", why)

    def test_windows_da_esiti_offre_gli_msi_di_ambito_noto_e_dice_le_voci(self):
        esiti = {"summary": {"windows/x64": {}}, "systems": {"windows/x64": {
            "a": {"passes": True, "asset": "a-setup-x64.exe", "tag": "v1", "sha256": "a" * 64, "bytes": 10, "why": ""},
            "b": {"passes": True, "asset": "b-x64.7z", "tag": "v1", "sha256": "b" * 64, "bytes": 10, "why": ""},
            "c": {"passes": False, "why": "nessun pacchetto per questo sistema e chip"},
            "w": {"passes": True, "asset": "w-x64.msi", "tag": "v1", "sha256": "c" * 64, "bytes": 10, "why": ""},
            "m": {"passes": True, "asset": "m-x64.msi", "tag": "v1", "sha256": "d" * 64, "bytes": 10, "why": ""},
            "p": {"passes": True, "asset": "p-x64.msi", "tag": "v1", "sha256": "e" * 64, "bytes": 10, "why": ""},
            "q": {"passes": True, "asset": "q-x64.msi", "tag": "v1", "sha256": "f" * 64, "bytes": 10, "why": ""}}}}
        cards = [card("a"), card("b"), card("c"), card("w"), card("m"), card("p"), card("q")]
        before = {"linux": {"x64": {"keep": {"date": "2026-11-30"}}}, "windows": {"x64": {"old": {"date": "2026-11-01"}}}}

        def fake(app_id, repo, row):
            if app_id == "p":
                return False, "ALLUSERS=1: installazione per macchina"
            if app_id == "q":
                raise OSError("rete assente")
            return True, ""

        merged = tool.windows_da_esiti(esiti, cards, {"windows": {"x64": ["w"]}}, before, DAY, fetch=fake)
        self.assertEqual(sorted(merged["windows"]["x64"]), ["a", "m", "p"], "solo ciò che passa, è installabile e non è già provato; il vecchio esito si rifà")
        self.assertEqual(merged["linux"], before["linux"])
        self.assertEqual(esiti["summary"]["windows/x64"]["passa, con tasto"], 3)
        self.assertEqual(esiti["summary"]["windows/x64"]["passa, senza tasto"], 3, "b è un .7z, w è già provata, q non si legge")
        self.assertEqual(esiti["systems"]["windows/x64"]["b"]["offered"], False)
        self.assertEqual(merged["windows"]["x64"]["p"]["scope"], "machine")
        self.assertEqual(esiti["systems"]["windows/x64"]["q"]["note"], "MSI non ancora letto: rete assente")

    def test_windows_da_esiti_scarta_il_pacchetto_che_dal_vivo_scrive_per_macchina(self):
        vivo = "799544a17624f130eb8892405ad4dbd7c49fe60a01826367a867e3798c968ca6"
        row = {"passes": True, "asset": "Vikunja.Desktop-v2.8.0.msi", "tag": "v2.8.0",
               "sha256": vivo, "bytes": 129032192, "why": ""}
        esiti = {"summary": {"windows/x64": {}}, "systems": {"windows/x64": {"vikunja": dict(row)}}}
        merged = tool.windows_da_esiti(esiti, [card("vikunja")], {}, {}, DAY,
                                       fetch=lambda app_id, repo, row: (True, ""))
        self.assertNotIn("vikunja", merged["windows"]["x64"], "promette per utente ma dal vivo scrive per macchina")
        self.assertEqual(esiti["systems"]["windows/x64"]["vikunja"]["offered"], False)
        self.assertIn("prova7", esiti["systems"]["windows/x64"]["vikunja"]["note"])

    def test_la_scelta_del_launcher_si_chiede_una_volta_e_solo_per_le_release_stabili(self):
        asked = []

        def selector(command, stdin=None):
            if command == "candidates":
                return [{"id": i, "repo": f"x/{i}", "targets": ["linux/x64"]} for i in ("gimlet", "gamma")]
            if command == "bundles":
                return {"org.taken": "other"}
            asked.append(set(json.loads(stdin)))
            return {"gimlet": {"targets": {"linux/x64": {"asset": "a.AppImage", "kind": "AppImage"}}}}

        found = {"gimlet": release("x/gimlet", "v1", asset("x/gimlet", "v1", "a.AppImage")), "gamma": release("x/gamma", "v1", prerelease=True)}
        self.assertEqual(tool.launcher_picks(found, selector), {"gimlet": {"linux/x64": "a.AppImage"}, "_bundles": {"org.taken": "other"}})
        self.assertEqual(asked, [{"gimlet"}])

    def test_un_repository_che_non_risponde_non_ferma_gli_altri(self):
        class GitHub:
            def read(self, repos, save):
                self_asked = set(repos)
                if "x/other" in self_asked:
                    save("x/other", release("x/other", "v1"))
                return {"x/gimlet": "GitHub API non disponibile"}

        with tempfile.TemporaryDirectory() as folder:
            found, errors = tool.grouped_releases([card("gimlet"), card("other")], standard.BatchReleaseCache(Path(folder), DAY), GitHub())
        self.assertEqual((list(found), list(errors)), (["other"], ["gimlet"]))

    def test_la_cache_riprende_dopo_il_primo_gruppo(self):
        repos = [f"example/project-{i}" for i in range(101)]
        batches = []

        def interrupted(batch, save):
            batches.append(batch)
            if len(batches) > 1:
                raise KeyboardInterrupt
            for repo in batch:
                save(repo, {"missing": True})
            return {}

        def finish(batch, save):
            self.assertEqual(batch, repos[-1:])
            save(batch[0], {"missing": True})
            return {}

        with tempfile.TemporaryDirectory() as folder:
            cache = standard.BatchReleaseCache(Path(folder), DAY)
            with self.assertRaises(KeyboardInterrupt):
                cache.batch(repos, interrupted)
            found, errors = standard.BatchReleaseCache(Path(folder), DAY).batch(repos, finish)
            self.assertEqual(set(found), set(repos))
            self.assertFalse(errors)

    def test_read_candidates_unisce_repo_e_homepage_anche_attraverso_un_terzo_record(self):
        rows = [
            {"fonte": "github", "id_fonte": "gimlet", "nome": "Gimlet", "repo": "https://github.com/x/gimlet"},
            {"fonte": "homebrew", "id_fonte": "gimlet", "nome": "Gimlet", "homepage": "https://example.test/gimlet/",
             "licenza": "MIT", "pacchetti": [{"canale": "homebrew"}]},
            {"fonte": "winget", "id_fonte": "gimlet", "nome": "Gimlet", "homepage": "https://example.test/gimlet",
             "repo": "https://github.com/X/Gimlet", "pacchetti": [{"canale": "winget"}]},
        ]
        with tempfile.TemporaryDirectory() as folder:
            source = Path(folder) / "candidati.jsonl"
            source.write_text("".join(json.dumps(row) + "\n" for row in rows), encoding="utf-8")
            cards, errors = tool.read_candidates([source])
        self.assertEqual(errors, [])
        self.assertEqual(len(cards), 1)
        self.assertEqual(cards[0]["id"], "github:gimlet")
        self.assertEqual(cards[0]["license"], "MIT")
        self.assertEqual({package["canale"] for package in cards[0]["packages"]}, {"homebrew", "winget"})

    def test_righe_invalide_segnalate_nel_referto_senza_fermare_il_lotto(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder)
            source, out = path / "candidati.jsonl", path / "esiti.json"
            source.write_bytes(b'{"fonte":"github","id_fonte":"uno","nome":"Uno"}\n'
                               b'{rotta\n'
                               b'{"fonte":"github","id_fonte":"due","nome":"Due","homepage":42}\n'
                               b'\xff\n'
                               b'{"fonte":"github","id_fonte":"tre","nome":"Tre"}\n')
            with mock.patch.object(sys, "stdout", io.StringIO()):
                code = tool.main(["candidati", str(source), "--cache", str(path / "cache"), "--out", str(out)])
            report = json.loads(out.read_text(encoding="utf-8"))
        self.assertEqual(code, 1)
        self.assertEqual(set(report["results"]), {"github:uno", "github:tre"})
        self.assertEqual(report["errors"], 3)
        self.assertEqual([(row["file"], row["line"]) for row in report["invalid_lines"]],
                         [("candidati.jsonl", 2), ("candidati.jsonl", 3), ("candidati.jsonl", 4)])

    def test_audit_esclude_contenuti_per_adulti_prima_dei_pacchetti(self):
        # Identificativi pubblici da #576 e segnali sintetici basati sui casi segnalati.
        cases = [
            ("twobirdsfly/Hentai-Park", {"description": "Browser for adult content"}, "descrizione"),
            ("example/topic-nsfw", {"repositoryTopics": {"nodes": [
                {"topic": {"name": "nsfw"}},
            ]}}, "topic"),
            ("example/porn-tool", {"description": "A porn downloader"}, "descrizione"),
            ("example/flagged", {"isNsfw": True}, "flag"),
        ]
        # Le AI senza censura non sono contenuti per adulti (decisione del 13 dic 2026).
        allowed = [
            ("p-e-w/heretic", {"description": "Fully automatic censorship removal for language models",
                               "repositoryTopics": {"nodes": [{"topic": {"name": "abliteration"}}]}}),
            ("example/uncensored-model", {"description": "uncensored AI model",
                                          "repositoryTopics": {"nodes": [{"topic": {"name": "uncensored-ai"}}]}}),
        ]
        rows = [{"fonte": "gittrend", "id_fonte": repo, "nome": repo.split("/")[1],
                 "repo": f"https://github.com/{repo}"} for repo, _, _ in cases]
        rows.append({"fonte": "gittrend", "id_fonte": "example/benign", "nome": "Benign",
                     "repo": "https://github.com/example/benign"})
        rows += [{"fonte": "gittrend", "id_fonte": repo, "nome": repo.split("/")[1],
                  "repo": f"https://github.com/{repo}"} for repo, _ in allowed]
        rows.append({"fonte": "gittrend", "id_fonte": "example/imported", "nome": "Imported",
                     "repo": "https://github.com/example/imported", "is_nsfw": True})

        def query(text):
            self.assertIn("description", text)
            self.assertIn("repositoryTopics", text)
            self.assertNotIn('"imported"', text)
            metadata = {"isPrivate": False, "stargazerCount": 2000, "licenseInfo": {"spdxId": "MIT"}}
            return {"data": {f"r{i}": {**metadata, **fields} for i, fields in enumerate(
                [fields for _, fields, _ in cases] + [{"description": "Adult education and XxxTools"}]
                + [fields for _, fields in allowed]
            )}}

        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder)
            source = path / "candidati.jsonl"
            source.write_text("".join(json.dumps(row) + "\n" for row in rows), encoding="utf-8")
            cache = standard.BatchReleaseCache(path / "cache", DAY)
            first = tool.audit_candidates([source], cache, Releases(query=query), DAY)
            cached = tool.audit_candidates([source], cache, Releases(query=self.fail), DAY)
        self.assertEqual(len(first["excluded"]), len(cases) + 1)
        self.assertIn("flag", first["excluded"]["gittrend:example/imported"])
        for repo, _, signal in cases:
            app_id = f"gittrend:{repo}"
            self.assertIn(signal, first["excluded"][app_id])
            self.assertFalse(first["results"][app_id]["systems"])
            self.assertNotIn(app_id, first["repo_ids"])
        self.assertIn("gittrend:example/benign", first["repo_ids"])
        for repo, _ in allowed:
            self.assertNotIn(f"gittrend:{repo}", first["excluded"])
            self.assertIn(f"gittrend:{repo}", first["repo_ids"])
        self.assertEqual(cached["excluded"], first["excluded"])

    def test_checkpoint_riprende_anche_il_giorno_dopo_e_poi_scade(self):
        package = asset("x/gimlet", "v1.2.3", "gimlet-1.2.3-linux-x86_64.AppImage")
        github = candidate_github(release("x/gimlet", "v1.2.3", package))
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder)
            source = write_candidate(path)
            with mock.patch.object(tool, "downloadable", return_value=True) as head:
                first = tool.audit_candidates([source], standard.BatchReleaseCache(path / "cache", DAY), github, DAY)
                self.assertEqual((first["passes"], first["requests"]), (1, 1))
            head.assert_called_once()
            tomorrow = DAY + timedelta(days=1)
            with mock.patch.object(tool, "downloadable", side_effect=AssertionError("esito già scritto")):
                second = tool.audit_candidates([source], standard.BatchReleaseCache(path / "cache", tomorrow), github, tomorrow)
            self.assertEqual(github.calls, 1)
            self.assertEqual(second["results"], first["results"])
            later = DAY + timedelta(days=2)
            with mock.patch.object(tool, "downloadable", return_value=True) as head:
                tool.audit_candidates([source], standard.BatchReleaseCache(path / "cache", later), github, later)
            head.assert_called_once()

    def test_audit_riprova_un_errore_temporaneo_del_canale_terzo(self):
        package = asset("x/gimlet", "v1.2.3", "gimlet-1.2.3-arm64.dmg")
        github = candidate_github(release("x/gimlet", "v1.2.3", package))
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder)
            source = write_candidate(path, package)
            cache = standard.BatchReleaseCache(path / "cache", DAY)
            url = package["browser_download_url"]
            with mock.patch.object(standard, "evaluate", return_value={"passes": False, "why": "solo cask"}), \
                    mock.patch.object(tool.third, "resolve_chain", side_effect=[
                        (url, None, "redirect senza destinazione"), (url, 10, None)
                    ]) as resolver:
                first = tool.audit_candidates([source], cache, github, DAY)
                second = tool.audit_candidates([source], cache, github, DAY)
                third = tool.audit_candidates([source], cache, github, DAY)
            self.assertEqual(resolver.call_count, 2)
        self.assertEqual(first["results"]["homebrew:gimlet"]["systems"]["macos/arm64"]["why"], "redirect senza destinazione")
        self.assertEqual((first["passes"], second["passes"], third["passes"]), (0, 1, 1))
        self.assertEqual(second["results"]["homebrew:gimlet"]["systems"]["macos/arm64"]["source"], "homebrew")

    def test_audit_rifiuta_hash_importato_senza_digest_autore(self):
        package = asset("x/gimlet", "v1.2.3", "gimlet-1.2.3-arm64.dmg")
        for published_hash in (None, OTHER):
            with self.subTest(published_hash=published_hash), tempfile.TemporaryDirectory() as folder:
                path = Path(folder)
                source = write_candidate(path, package)
                released = asset("x/gimlet", "v1.2.3", package["name"], digest=published_hash)
                github = candidate_github(release("x/gimlet", "v1.2.3", released))
                with mock.patch.object(tool.third, "resolve_chain", return_value=(package["browser_download_url"], 10, None)) as resolver, \
                        mock.patch.object(tool, "downloadable", return_value=True):
                    report = tool.audit_candidates([source], standard.BatchReleaseCache(path / "cache", DAY), github, DAY)
                resolver.assert_not_called()
                row = report["results"]["homebrew:gimlet"]["systems"]["macos/arm64"]
                if published_hash is None:
                    self.assertFalse(row["passes"])
                else:
                    self.assertEqual(row["sha256"], OTHER)
                    self.assertNotEqual(row.get("source"), "homebrew")

    def test_github_riprende_dopo_il_reset_e_legge_le_pagine_di_asset(self):
        def page(name, more):
            return {"tagName": "v1", "isDraft": False, "isPrerelease": False,
                    "publishedAt": "2026-11-01T10:00:00Z", "url": "https://github.com/x/a/releases/tag/v1",
                    "releaseAssets": {"nodes": [{"name": name, "size": 1, "digest": f"sha256:{SHA}",
                                                 "downloadUrl": f"https://github.com/x/a/releases/download/v1/{name}"}],
                                      "pageInfo": {"hasNextPage": more, "endCursor": "next" if more else None}}}

        def reply(field, name, more):
            return {"data": {"rateLimit": {"cost": 1, "remaining": 500, "resetAt": "2000-01-01T00:00:00Z"},
                             "r0": {"isPrivate": False, "stargazerCount": 2000, "licenseInfo": {"spdxId": "MIT"},
                                    field: page(name, more)}}}

        query = mock.Mock(side_effect=[
            {"errors": [{"type": "RATE_LIMITED"}]},
            reply("latestRelease", "first.zip", True), reply("release", "second.zip", False),
        ])
        wait = mock.Mock()
        github = Releases(query=query, wait=wait)
        github.budget = {"remaining": 500, "resetAt": "2000-01-01T00:00:00Z"}
        saved = {}
        self.assertFalse(github.read(["x/a"], saved.__setitem__))
        wait.assert_called_once()
        self.assertEqual([a["name"] for a in saved["x/a"]["assets"]], ["first.zip", "second.zip"])
        self.assertIn('after: "next"', query.call_args.args[0])

    def test_conteggio_unico_e_repo_distinte_dai_pacchetti(self):
        cards = [card("a"), card("b"), card("repo")]
        verified = {"macos": {"arm64": ["a"]}, "linux": {"x64": ["a", "b"]}}
        snapshot = tool.count_document(cards, verified, {}, {"repo", "a", "fuori"}, DAY,
                                       repo_catalog={"entries": [card("repo"), card("a"), card("repo")]})
        self.assertEqual(snapshot["installa"], 2)
        self.assertEqual(snapshot["repo"], 1)
        released = {s: {"a": {"passes": False, "why": "nessuna release"}} for s in standard.SYSTEMS}
        released["macos/arm64"]["a"] = {"passes": True, "offered": False}
        self.assertFalse(tool.repo_list(cards, {}, released))

    def test_per_sapere_se_si_scarica_non_si_scarica(self):
        with mock.patch.object(tool, "urlopen", side_effect=OSError("giù")) as opened:
            self.assertFalse(tool.downloadable("https://example.test/pkg"))
        self.assertEqual(opened.call_args.args[0].get_method(), "HEAD")

    def test_una_release_scaduta_si_rilegge(self):
        def read(repos, save):
            calls.extend(repos)
            for repo in repos:
                save(repo, release(repo, "v1"))
            return {}

        calls = []
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder)
            standard.BatchReleaseCache(path, DAY).batch(["x/gimlet"], read)
            standard.BatchReleaseCache(path, DAY + timedelta(days=1)).batch(["x/gimlet"], read)
            self.assertEqual(calls, ["x/gimlet"])
            standard.BatchReleaseCache(path, DAY + timedelta(days=2)).batch(["x/gimlet"], read)
        self.assertEqual(calls, ["x/gimlet", "x/gimlet"])


def msi_bytes(properties=(), customs=(), sequences=(), wide=False, omit=()):
    """Un MSI sintetico: contenitore OLE minimo con pool, dati e le tabelle richieste, tutto nel ministream."""
    texts = []

    def index(text):
        if text not in texts:
            texts.append(text)
        return texts.index(text) + 1

    width = 3 if wide else 2
    pool = struct.pack("<I", 0x800004E4 if wide else 0x04E4)
    sdata = b""
    for text in ([key for key, _ in properties] + [value for _, value in properties]
                 + [action for action, _, _, _ in customs] + [source for _, _, source, _ in customs]
                 + [target for _, _, _, target in customs] + list(sequences)):
        raw = text.encode()
        pool += struct.pack("<HH", len(raw), 1)
        sdata += raw

    def ref(text):
        return index(text).to_bytes(width, "little")

    table = {"_StringPool": pool, "_StringData": sdata}
    if "Property" not in omit:
        table["Property"] = b"".join(ref(key) for key, _ in properties) + b"".join(ref(value) for _, value in properties)
    if "CustomAction" not in omit:
        table["CustomAction"] = (b"".join(ref(action) for action, _, _, _ in customs)
                                 + b"".join(kind.to_bytes(2, "little") for _, kind, _, _ in customs)
                                 + b"".join(ref(source) for _, _, source, _ in customs)
                                 + b"".join(ref(target) for _, _, _, target in customs))
    if "InstallExecuteSequence" not in omit:
        table["InstallExecuteSequence"] = (b"".join(ref(action) for action in sequences)
                                           + b"\0" * width * len(sequences)
                                           + b"".join((100 + order).to_bytes(2, "little") for order in range(len(sequences))))
    return ole_bytes(table)


def msi_name(name):
    """Il nome di uno stream come lo scrive il database: U+4840 e 6 bit per carattere."""
    alphabet = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz._"
    out = ["\u4840"]
    chars = list(name)
    for first, second in zip(chars[::2], chars[1::2] + [None]):
        value = alphabet.index(first)
        if second is None:
            out.append(chr(0x4800 + value))
        else:
            out.append(chr(0x3800 + value + (alphabet.index(second) << 6)))
    return "".join(out)


def ole_bytes(streams):
    """Il contenitore OLE minimo: intestazione da 512, poi settori da 512, directory e ministream."""
    order = ["_StringPool", "_StringData"] + [name for name in ("Property", "CustomAction", "InstallExecuteSequence") if name in streams]
    mini, minifat, starts, blobs = b"", [], {}, {}
    for name in order:
        blobs[name] = streams[name]
        starts[name] = 0xFFFFFFFE if not streams[name] else len(mini) // 64
        for piece in range(0, len(streams[name]), 64):
            minifat.append(len(mini) // 64 + 1 if piece + 64 < len(streams[name]) else 0xFFFFFFFE)
            mini += streams[name][piece:piece + 64].ljust(64, b"\0")
    while len(minifat) % 128:
        minifat.append(0xFFFFFFFF)
    container = mini.ljust((len(mini) + 511) // 512 * 512, b"\0")

    def directory(name, kind, start, size):
        raw = name.encode("utf-16-le") + b"\0\0"
        entry = raw.ljust(64, b"\0") + struct.pack("<H", len(raw)) + bytes((kind, 1))
        return entry + struct.pack("<III", 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF) + b"\0" * 16 + struct.pack("<I", 0) + b"\0" * 16 + struct.pack(
            "<III", start, size, 0)

    entries = [directory("Root Entry", 5, 4, len(mini))]
    entries += [directory(msi_name(name) if name in order else name, 2, starts[name], len(blobs[name])) for name in order]
    entries += [directory("", 0, 0xFFFFFFFE, 0)] * (4 - len(entries) % 4 or 4)
    directory_sectors = b"".join(entries).ljust(1024, b"\0")
    first_data = 4 + len(container) // 512
    fat = [0xFFFFFFFD, 2, 0xFFFFFFFE, 0xFFFFFFFE] + list(range(5, first_data)) + [0xFFFFFFFE]
    fat += [0xFFFFFFFF] * (128 - len(fat))
    header = (b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1" + b"\0" * 16 + struct.pack("<HHHHH", 62, 3, 0xFFFE, 9, 6) + b"\0" * 6
              + struct.pack("<IIIIIIIII", 2, 1, 1, 0, 4096, 3, 1, 0xFFFFFFFE, 0)
              + struct.pack("<109I", 0, *([0xFFFFFFFF] * 108)))
    return header + struct.pack("<128I", *fat) + directory_sectors + struct.pack("<128I", *minifat) + container


class Msi(unittest.TestCase):
    """La lettura statica delle proprietà di un MSI: il tasto solo per utente."""

    def test_per_utente_senza_allusers_ne_azioni_da_amministratore(self):
        per_user, why = tool.msi_scope(msi_bytes(properties=[("ProductCode", "X")]))
        self.assertEqual((per_user, why), (True, ""))

    def test_allusers_uguale_1_e_per_macchina(self):
        per_user, why = tool.msi_scope(msi_bytes(properties=[("ProductCode", "X"), ("ALLUSERS", "1")]))
        self.assertFalse(per_user)
        self.assertIn("ALLUSERS", why)

    def test_allusers_diverso_da_1_resta_per_utente(self):
        self.assertTrue(tool.msi_scope(msi_bytes(properties=[("ALLUSERS", "2")]))[0])

    def test_azione_senza_impersonation_schedulata_e_per_macchina(self):
        data = msi_bytes(customs=[("ElevatedCA", 3073, "Binary", "")], sequences=["ElevatedCA"])
        per_user, why = tool.msi_scope(data)
        self.assertFalse(per_user)
        self.assertIn("amministratore", why)

    def test_azione_non_schedulata_non_conta(self):
        data = msi_bytes(customs=[("ElevatedCA", 3073, "Binary", "")], sequences=["OtherCA"])
        self.assertTrue(tool.msi_scope(data)[0])

    def test_tipo_51_legge_la_proprieta_in_source(self):
        data = msi_bytes(customs=[("SetAllUsers", 51, "ALLUSERS", "1")], sequences=["SetAllUsers"])
        per_user, why = tool.msi_scope(data)
        self.assertFalse(per_user)
        self.assertIn("ALLUSERS", why)

    def test_azione_chiamata_allusers_con_source_diversa_resta_per_utente(self):
        data = msi_bytes(customs=[("ALLUSERS", 51, "OTHER", "1")], sequences=["ALLUSERS"])
        self.assertTrue(tool.msi_scope(data)[0])

    def test_solo_il_tipo_51_imposta_proprieta(self):
        data = msi_bytes(customs=[("SetAllUsers", 1, "ALLUSERS", "1")], sequences=["SetAllUsers"])
        self.assertTrue(tool.msi_scope(data)[0])

    def test_pool_largo_legge_uguale(self):
        clean = msi_bytes(properties=[("ProductCode", "X")], wide=True)
        self.assertTrue(tool.msi_scope(clean)[0])
        pinned = msi_bytes(properties=[("ALLUSERS", "1")], customs=[("ElevatedCA", 3073, "Binary", "")],
                           sequences=["ElevatedCA"], wide=True)
        per_user, _ = tool.msi_scope(pinned)
        self.assertFalse(per_user)

    def test_senza_tabelle_extra_niente_e_schedulato(self):
        data = msi_bytes(properties=[("ProductCode", "X")], customs=[("ElevatedCA", 3073, "Binary", "")],
                         sequences=["ElevatedCA"], omit=("CustomAction", "InstallExecuteSequence"))
        self.assertTrue(tool.msi_scope(data)[0])

    def test_file_non_msi_o_troncato_non_e_mai_per_utente(self):
        for data in (b"non un contenitore", msi_bytes(properties=[("ProductCode", "X")])[:100]):
            per_user, why = tool.msi_scope(data)
            self.assertFalse(per_user)
            self.assertIn("illeggibili", why)

    def test_fat_grande_a_settori_piccoli_resta_leggibile(self):
        base = msi_bytes(properties=[("ProductCode", "X")])
        head, body = bytearray(base[:512]), base[512:]
        total = len(body) // 512
        extra, free, end = 1024, 0xFFFFFFFF, 0xFFFFFFFE
        fats = list(range(total, total + extra))
        chain = [fats[108 + order:108 + order + 127] for order in range(0, len(fats) - 108, 127)]
        first_chain = total + extra
        struct.pack_into("<I", head, 44, 1 + extra)
        struct.pack_into("<I", head, 68, first_chain)
        struct.pack_into(f"<109I", head, 76, 0, *fats[:108])
        out = bytes(head) + body + b"\xff" * 512 * extra
        for position, numbers in enumerate(chain):
            link = first_chain + position + 1 if position + 1 < len(chain) else end
            out += struct.pack(f"<128I", *(numbers + [free] * (127 - len(numbers)) + [link]))
        self.assertEqual(len(out) // 512 - 1 - total, extra + len(chain))
        per_user, why = tool.msi_scope(out)
        self.assertEqual((per_user, why), (True, ""), "navidrome ha 2036 settori FAT da 512 byte")


class Lettura(unittest.TestCase):
    """La regola che la lettura statica dà a ciò che ha trovato nel pacchetto."""

    def app(self, **changes):
        return {"archs": ["arm64"], "signature": "developer_id_notarizzata", "depth": 1, "bundle_id": "a.b", "team": "ABCDE12345", **changes}

    def rule(self, **found):
        return lettura.classify(found)[0]

    def test_ogni_caso_ha_la_sua_regola(self):
        self.assertEqual(self.rule(bundles=[self.app()]), "nessuna")
        self.assertEqual(self.rule(bundles=[self.app(signature="non_developer_id")]), "apri_senza_firma_con_consenso")
        self.assertEqual(self.rule(bundles=[self.app(signature="non_firmata")]), "fuori")
        self.assertEqual(self.rule(bundles=[self.app(signature="firma_non_valida")]), "fuori")
        self.assertEqual(self.rule(bundles=[self.app(archs=["x86_64"])]), "fuori")
        self.assertEqual(self.rule(license=True, bundles=[self.app(signature="non_developer_id")]), "licenza_dmg_con_consenso")
        self.assertEqual(self.rule(license=True, bundles=[self.app(signature="non_firmata")]), "fuori")
        self.assertEqual(self.rule(bundles=[], binaries=2), "eseguibile_senza_app")
        self.assertEqual(self.rule(bundles=[], nested=True), "archivio_nell_archivio")
        self.assertEqual(self.rule(pkg=True), "installatore_pkg")
        self.assertEqual(self.rule(bundles=[self.app(), self.app()]), "fuori")
        self.assertEqual(self.rule(bundles=[self.app(depth=2)]), "fuori")

    def test_un_info_plist_che_comincia_con_doctype_si_legge_e_uno_rotto_e_un_errore_detto(self):
        """#451: GUI.for.SingBox ha un Info.plist XML senza la riga `<?xml`: prima il controllo si fermava con un'eccezione."""
        corpo = (b'<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">\n'
                 b'<plist version="1.0"><dict><key>CFBundleExecutable</key><string>GUI</string>'
                 b'<key>CFBundleIdentifier</key><string>com.x.gui</string></dict></plist>')
        self.assertEqual(lettura.load_plist(corpo)["CFBundleIdentifier"], "com.x.gui")
        self.assertEqual(lettura.load_plist(b"\xef\xbb\xbf  \n" + corpo)["CFBundleExecutable"], "GUI")
        self.assertEqual(lettura.load_plist(b'<?xml version="1.0"?>' + corpo[corpo.index(b"<!DOCTYPE"):])["CFBundleExecutable"], "GUI")
        with self.assertRaises(ValueError):
            lettura.load_plist(b"questo non e un plist")
        with tempfile.TemporaryDirectory() as scratch:
            for contenuto, errore in ((corpo, None), (b"rotto", "Info.plist illeggibile")):
                bundle = Path(scratch) / f"{len(contenuto)}" / "App.app"
                (bundle / "Contents/MacOS").mkdir(parents=True)
                (bundle / "Contents/Info.plist").write_bytes(contenuto)
                (bundle / "Contents/MacOS/GUI").write_bytes(b"\xcf\xfa\xed\xfe")
                found = lettura.read_bundle(bundle, run=lambda args, timeout=300: (0, "arm64", ""))
                self.assertEqual(found.get("error"), errore, found)
                if not errore:
                    self.assertEqual(found["bundle_id"], "com.x.gui")

    def test_una_firma_senza_risorse_chiede_il_consenso_una_rotta_no(self):
        def run_with(why):
            def run(args, timeout=300):
                if "--verify" in args:
                    return 1, "", why
                return 0, "", "TeamIdentifier=not set"
            return run

        self.assertEqual(lettura.signature_of(Path("A.app"), run_with(lettura.UNSEALED))[0], "non_developer_id")
        self.assertEqual(lettura.signature_of(Path("A.app"), run_with("a sealed resource is missing or invalid"))[0], "firma_non_valida")

    def _finto_run_col_sigillo(self, sigillo, asked=None, dopo_ditto=None):
        """L'unico finto `run` dei test sul sigillo (#510, #528): `--verify` confronta il contenuto di
        `CodeResources` con `sigillo` e rifiuta i link. Sta qui e in nessun altro punto: se torna a usare
        `is_file()`, i tre test sul sigillo manomesso diventano rossi."""
        def run(args, timeout=300):
            if asked is not None:
                asked.append(args)
            if args[0] == "/usr/bin/ditto":
                shutil.copytree(args[-2], args[-1], symlinks=True)
                if dopo_ditto is not None:
                    dopo_ditto(Path(args[-1]))
                return 0, "", ""
            if args[0] == "/usr/bin/lipo":
                return 0, "arm64", ""
            if args[:2] == ["/usr/bin/codesign", "-dv"]:
                return 0, "", "TeamIdentifier=ABCDE12345"
            if args[0] == "/usr/bin/codesign" and "--verify" in args:
                sigillo_copia = Path(args[-1]) / "Contents/_CodeSignature/CodeResources"
                try:
                    if sigillo_copia.is_symlink() or sigillo_copia.read_bytes() != sigillo:
                        return 1, "", "a sealed resource is missing or invalid"
                except OSError:
                    return 1, "", "a sealed resource is missing or invalid"
                return 0, "", ""
            if args[0] == "/usr/sbin/spctl":
                return 0, "source=Notarized Developer ID", ""
            return 0, "", ""

        return run

    def test_la_firma_si_legge_su_una_copia_ripulita_degli_attributi_del_finder(self):
        """#503: il DMG di PhotoCraft 0.24.4 ha `com.apple.FinderInfo` sugli eseguibili; `codesign --strict` lo rifiuta. Il launcher
        li toglie dalla sua copia prima di verificare: la lettura fa lo stesso e verifica la copia, mai il pacchetto aperto.
        Il finto `codesign --verify` confronta il contenuto di `_CodeSignature/CodeResources` con quello di partenza:
        fallisce se è svuotato, cambiato o sostituito da un link (la pulizia non deve toccare ciò che la firma sigilla);
        un link (`__MACOSX`, `._*`) non porta la pulizia fuori dalla copia."""
        with tempfile.TemporaryDirectory() as scratch:
            scratch = Path(scratch)
            bundle = scratch / "aperto" / "App.app"
            (bundle / "Contents/MacOS").mkdir(parents=True)
            (bundle / "Contents/_CodeSignature").mkdir()
            (bundle / "Contents/Info.plist").write_bytes(
                b'<?xml version="1.0"?><plist version="1.0"><dict><key>CFBundleExecutable</key><string>App</string></dict></plist>')
            sigillo = b"sigillo"
            (bundle / "Contents/MacOS/App").write_bytes(b"\xcf\xfa\xed\xfe")
            (bundle / "Contents/_CodeSignature/CodeResources").write_bytes(sigillo)
            fuori = scratch / "fuori"
            (fuori / "cartella").mkdir(parents=True)
            (fuori / "cartella/resta").write_text("resta", encoding="utf-8")
            (fuori / "cartella/__MACOSX").mkdir()
            (fuori / "cartella/__MACOSX/prova").write_text("prova", encoding="utf-8")
            (fuori / "cartella/._segreto").write_bytes(lettura.APPLE_DOUBLE_MAGIC + b"\x00\x02\x00\x00")
            (fuori / "._vero").write_bytes(lettura.APPLE_DOUBLE_MAGIC + b"\x00\x02\x00\x00")
            asked = []

            def dopo_ditto(copia):
                (copia / "Contents/Resources/__MACOSX").mkdir(parents=True)
                (copia / "Contents/Resources/._icon").write_bytes(lettura.APPLE_DOUBLE_MAGIC + b"\x00\x02\x00\x00")
                (copia / "Contents/Resources/._plain").write_bytes(b"not AppleDouble")
                # Due link che escono dalla copia, verso file e cartelle veri: la pulizia non deve seguirli né toccarli.
                (copia / "Contents/Plug").mkdir()
                (copia / "Contents/Plug/__MACOSX").symlink_to(fuori / "cartella")
                (copia / "Contents/Resources/._link").symlink_to(fuori / "._vero")

            run = self._finto_run_col_sigillo(sigillo, asked, dopo_ditto)

            found = lettura.read_bundle(bundle, run=run, stage=scratch / "copie")
            self.assertEqual(found["signature"], "developer_id_notarizzata", found)
            copia = str(scratch / "copie" / "App.app")
            self.assertEqual(asked[[a[0] for a in asked].index("/usr/bin/ditto")][:4], ["/usr/bin/ditto", "--rsrc", "--extattr", "--noacl"])
            tolti = [a[-2] for a in asked if a[:3] == ["/usr/bin/xattr", "-d", "-r"]]
            self.assertEqual(tolti, list(lettura.FINDER_ATTRIBUTES), "solo i due attributi del Finder, mai altri")
            self.assertTrue(all("-s" in a for a in asked if a[0] == "/usr/bin/xattr"), "mai un link seguito")
            verifiche = [a for a in asked if a[0] == "/usr/bin/codesign" and "--verify" in a]
            self.assertTrue(verifiche and all(a[-1] == copia for a in verifiche), verifiche)
            resources = scratch / "copie/App.app/Contents/Resources"
            self.assertTrue((scratch / "copie/App.app/Contents/_CodeSignature/CodeResources").is_file(), "la pulizia non tocca ciò che la firma sigilla")
            self.assertFalse((resources / "__MACOSX").exists())
            self.assertFalse((resources / "._icon").exists())
            self.assertTrue((resources / "._plain").exists(), "un file che sembra solo AppleDouble resta")
            self.assertTrue((fuori / "cartella/resta").exists() and (fuori / "._vero").exists()
                            and (fuori / "cartella/._segreto").exists()
                            and (fuori / "cartella/__MACOSX/prova").exists(),
                            "un link ha portato la pulizia fuori dalla copia")
            self.assertTrue((scratch / "copie/App.app/Contents/Plug/__MACOSX").is_symlink() and (resources / "._link").is_symlink(), "il link stesso non si cancella")

    def _legge_con_sigillo_manomesso(self, modo):
        """#510: legge un bundle il cui `CodeResources` sulla copia è stato `modo` (`svuotato`, `cambiato`, `link`).
        Il finto `--verify` è quello nuovo: confronta il contenuto con quello di partenza e rifiuta i link."""
        with tempfile.TemporaryDirectory() as scratch:
            scratch = Path(scratch)
            bundle = scratch / "aperto" / "App.app"
            (bundle / "Contents/MacOS").mkdir(parents=True)
            (bundle / "Contents/_CodeSignature").mkdir()
            (bundle / "Contents/Info.plist").write_bytes(
                b'<?xml version="1.0"?><plist version="1.0"><dict><key>CFBundleExecutable</key><string>App</string></dict></plist>')
            sigillo = b"sigillo"
            (bundle / "Contents/MacOS/App").write_bytes(b"\xcf\xfa\xed\xfe")
            (bundle / "Contents/_CodeSignature/CodeResources").write_bytes(sigillo)
            bersaglio = scratch / "altro"
            bersaglio.write_bytes(sigillo)

            def manometti(copia):
                sigillo_copia = copia / "Contents/_CodeSignature/CodeResources"
                if modo == "svuotato":
                    sigillo_copia.write_bytes(b"")
                elif modo == "cambiato":
                    sigillo_copia.write_bytes(b"manomesso")
                elif modo == "link":
                    sigillo_copia.unlink()
                    sigillo_copia.symlink_to(bersaglio)

            run = self._finto_run_col_sigillo(sigillo, None, manometti)

            return lettura.read_bundle(bundle, run=run, stage=scratch / "copie")

    def test_un_sigillo_svuotato_non_verifica(self):
        """#510: il finto vecchio (`is_file`) restava verde, quello nuovo confronta il contenuto e diventa rosso."""
        found = self._legge_con_sigillo_manomesso("svuotato")
        self.assertEqual(found["signature"], "firma_non_valida", found)

    def test_un_sigillo_cambiato_non_verifica(self):
        """#510: il finto vecchio (`is_file`) restava verde, quello nuovo confronta il contenuto e diventa rosso."""
        found = self._legge_con_sigillo_manomesso("cambiato")
        self.assertEqual(found["signature"], "firma_non_valida", found)

    def test_un_sigillo_sostituito_da_un_link_non_verifica(self):
        """#510: il finto vecchio (`is_file` segue il link) restava verde, quello nuovo rifiuta il link e diventa rosso."""
        found = self._legge_con_sigillo_manomesso("link")
        self.assertEqual(found["signature"], "firma_non_valida", found)

    def test_una_pulizia_che_non_riesce_ferma_la_lettura_invece_di_dare_un_esito(self):
        with tempfile.TemporaryDirectory() as scratch:
            with self.assertRaises(RuntimeError):
                lettura.strip_finder_metadata(Path(scratch), run=lambda args, timeout=300: (1, "", "xattr: boom"))

    def test_senza_firma_non_si_chiede_altro_agli_strumenti(self):
        asked = []

        def run(args, timeout=300):
            asked.append(args[0])
            return 1, "", "code object is not signed at all"

        self.assertEqual(lettura.signature_of(Path("A.app"), run), ("non_firmata", None))
        self.assertEqual(asked, ["/usr/bin/codesign"])


class MacLinux(unittest.TestCase):
    def test_copy_recipe_binds_the_exact_linux_receipt(self):
        row = {"asset": "Own.dmg", "url": "https://github.com/x/own/releases/download/v1.2.3/Own.dmg",
               "bytes": 200, "sha256": SHA, "suffix": ".dmg", "tag": "v1.2.3", "source": "homebrew"}
        reading = {**row, "reader": tool.MAC_CMS_READER, "rule": "fuori", "why": "trust pending",
                   "hash_verified": True, "structural_pass": True, "checks": {"scope": "user"}, "apps": 1,
                   "app": {"depth": 1, "archs": ["arm64"], "bundle_id": "org.example.own",
                           "bundle_name": "Own", "team": "OWNTEAM123", "version": "1.2.3", "signature": None}}
        entry, reason = tool.entry_of("own", "macos/arm64", row, {"own": reading}, DAY)
        self.assertIsNotNone(entry, reason)
        self.assertEqual(entry["mac"]["team"], reading["app"]["team"])
        self.assertEqual(entry["rule"], tool.MAC_CMS_RULE)
        self.assertTrue(tool.offers(entry))
        for changes in ({"reader": "linux-cms-v1", "rule": "nessuna"}, {"sha256": OTHER}, {"bytes": 201}, {"url": row["url"] + "?other"},
                        {"hash_verified": False}, {"checks": {"scope": "machine"}},
                        {"app": {**reading["app"], "team": None}}):
            with self.subTest(changes=changes):
                entry, _ = tool.entry_of("own", "macos/arm64", row, {"own": {**reading, **changes}}, DAY)
                self.assertIsNone(entry)


class Campione(unittest.TestCase):
    def test_il_campione_non_cambia_quando_l_elenco_cresce(self):
        ids = [f"app-{n}" for n in range(40)]
        prima = {i for i in ids if tool.in_sample(i)}
        self.assertEqual(prima, {i for i in ids + ["nuova", "altra"] if tool.in_sample(i)} - {"nuova", "altra"} | ({"nuova", "altra"} & {i for i in ids + ["nuova", "altra"] if tool.in_sample(i)}))

    def test_circa_uno_su_dieci(self):
        picked = sum(1 for n in range(1000) if tool.in_sample(f"app-{n}"))
        self.assertTrue(70 <= picked <= 130, picked)

    def test_il_campione_per_formato_si_legge_dal_dato(self):
        auto = {"linux": {"x64": {"a": {"kind": "AppImage", "sample": True}, "b": {"kind": "AppImage", "sample": False}, "c": {"kind": "AppImage", "sample": True}}}}
        self.assertEqual(tool.sample_list(auto), {"AppImage": ["a", "c"]})


class Valida(unittest.TestCase):
    def entry(self, **changes):
        entry = {"date": "2026-11-30", "tag": "v1.2.3", "asset": DIGEST["name"], "kind": "AppImage", "sha256": SHA, "size": 10, "source": "digest", "sample": tool.in_sample("alpha")}
        entry.update(changes)
        return entry

    def accepted(self, entry, system="linux", arch="x64", app="alpha", verified=None):
        tool.validate({system: {arch: {app: entry}}}, {"alpha"}, verified or {})

    def refused(self, entry, why, system="linux", arch="x64", app="alpha", verified=None):
        with self.assertRaisesRegex(tool.Refused, why):
            self.accepted(entry, system, arch, app, verified)

    def test_un_esito_in_forma_passa(self):
        self.accepted(self.entry())
        identity = {"bundle_id": "org.a", "bundle_name": "A", "team": "ABCDE12345"}
        mac = self.entry(kind="Dmg", asset="alpha-1.2.3-macos-arm64.dmg", mac=identity)
        self.accepted(mac, system="macos", arch="arm64")
        self.refused(self.entry(kind="Dmg"), "identità", system="macos", arch="arm64")
        for bad in ({"team": "corto"}, {"bundle_name": "../A"}, {"bundle_id": "a b"}):
            self.refused({**mac, "mac": {**identity, **bad}}, "identità", system="macos", arch="arm64")
        self.refused(self.entry(mac=identity), "identità")
        self.refused(self.entry(kind="Dmg", rule="regola-inventata"), "regola", system="macos", arch="arm64")

    def test_refiuta_cio_che_il_launcher_non_puo_prendere(self):
        self.refused(self.entry(), "spento", system="macos", arch="x64")
        self.refused(self.entry(), "spento", system="windows", arch="arm64")
        self.refused(self.entry(kind="Dmg"), "non provato", system="windows", arch="x64")
        self.refused(self.entry(kind="Msi"), "spento", system="windows", arch="arm64")
        self.accepted(self.entry(kind="Msi"), system="windows", arch="x64")
        self.refused(self.entry(kind="Deb"), "non provato")
        self.refused(self.entry(sha256="A" * 64), "hash")
        self.refused(self.entry(sha256="corto"), "hash")
        self.refused(self.entry(date="domani"), "data")
        self.refused(self.entry(tag="../x"), "tag")
        self.refused(self.entry(tag=".nascosto"), "tag")
        self.refused(self.entry(asset="CON"), "asset")
        self.accepted(self.entry(asset="con nome spazi"))
        self.refused(self.entry(source="download"), "fonte")
        self.refused(self.entry(sample=not tool.in_sample("alpha")), "campione")
        self.refused(self.entry(version="1.2.3"), "chiavi")
        self.refused(self.entry(), "senza scheda", app="sconosciuta")
        self.refused(self.entry(), "già provata", verified={"linux": {"x64": ["alpha"]}})


class ArchiviLinux(unittest.TestCase):
    """Gli archivi Linux dal dato: la forma letta entra solo per le app con finestra, e il dato la rifà identica."""

    def row(self, asset):
        return {"tag": "v1.2.3", "asset": asset, "sha256": SHA, "bytes": 10, "suffix": "." + asset.rsplit(".", 1)[-1].lower()}

    def reading(self, **archive):
        return {"gui-for-singbox": {"tag": "v1.2.3", "asset": "x.zip", "sha256": SHA, "archive": archive or {"program": "prog", "flat": True}}}

    def test_un_archivio_letto_di_un_app_con_finestra_entra_con_la_sua_forma(self):
        entry, why = tool.entry_of("gui-for-singbox", "linux/x64", self.row("x.zip"), {}, DAY, self.reading())
        self.assertEqual((why, entry["kind"], entry["archive"]), ("", "TarGzFolder", {"program": "prog", "flat": True}))
        tool.validate({"linux": {"x64": {"gui-for-singbox": entry}}}, {"gui-for-singbox"}, {})

    def test_senza_lettura_o_con_un_hash_diverso_o_di_un_altra_app_non_entra(self):
        for app, linux in (("gui-for-singbox", {}), ("gui-for-singbox", {"gui-for-singbox": {**self.reading()["gui-for-singbox"], "sha256": "b" * 64}}),
                           ("adguard-home", self.reading())):
            entry, why = tool.entry_of(app, "linux/x64", self.row("x.zip"), {}, DAY, linux)
            self.assertIsNone(entry, app)
            self.assertTrue(why)

    def test_un_deb_porta_la_cartella_da_aprire_e_solo_lui(self):
        entry, _ = tool.entry_of("everywhere", "linux/x64", self.row("e.deb"), {}, DAY,
                                 {"everywhere": {"sha256": SHA, "archive": {"program": "E", "flat": True, "deb_root": "opt/E"}}})
        tool.validate({"linux": {"x64": {"everywhere": entry}}}, {"everywhere"}, {})
        for archive in ({"program": "E", "flat": True}, {"program": "E", "flat": False, "deb_root": "opt/E"},
                        {"program": "E", "flat": True, "deb_root": "/opt/E"}, {"program": "E", "flat": True, "deb_root": "opt/../E"}):
            with self.assertRaises(tool.Refused, msg=str(archive)):
                tool.validate({"linux": {"x64": {"everywhere": {**entry, "archive": archive}}}}, {"everywhere"}, {})
        zipped = {**entry, "asset": "e.zip"}
        with self.assertRaises(tool.Refused):
            tool.validate({"linux": {"x64": {"everywhere": zipped}}}, {"everywhere"}, {})

    def test_un_programma_che_esce_dalla_cartella_o_una_chiave_in_piu_e_rifiutato(self):
        base, _ = tool.entry_of("gui-for-singbox", "linux/x64", self.row("x.zip"), {}, DAY, self.reading())
        for archive in ({"program": "../x", "flat": True}, {"program": "/x", "flat": True}, {"program": "a//b", "flat": True},
                        {"program": ".hidden", "flat": True}, {"program": "x", "flat": True, "run": "sh"}, {"flat": True}, {"program": "x", "flat": 1}):
            with self.assertRaises(tool.Refused, msg=str(archive)):
                tool.validate({"linux": {"x64": {"gui-for-singbox": {**base, "archive": archive}}}}, {"gui-for-singbox"}, {})
        without = {k: v for k, v in base.items() if k != "archive"}
        with self.assertRaises(tool.Refused):
            tool.validate({"linux": {"x64": {"gui-for-singbox": without}}}, {"gui-for-singbox"}, {})

    def test_la_forma_dell_archivio_sta_solo_in_un_esito_di_archivio(self):
        appimage = {"date": "2026-11-30", "tag": "v1", "asset": "a.AppImage", "kind": "AppImage", "sha256": SHA, "size": 10, "source": "digest",
                    "sample": tool.in_sample("alpha"), "archive": {"program": "x", "flat": True}}
        with self.assertRaises(tool.Refused):
            tool.validate({"linux": {"x64": {"alpha": appimage}}}, {"alpha"}, {})


class LetturaArchivio(unittest.TestCase):
    """`lettura_archivio_linux.py` legge l'elenco di un archivio senza estrarlo."""

    ELF = b"\x7fELF" + b"\0" * 20

    def zip(self, names):
        import zipfile
        path = Path(tempfile.mkdtemp()) / "a.zip"
        with zipfile.ZipFile(path, "w") as archive:
            for name, body in names.items():
                archive.writestr(name, body)
        return path

    def test_il_programma_e_quello_col_nome_dell_app_anche_senza_bit_di_esecuzione(self):
        path = self.zip({"Tool_1.0/Tool": self.ELF, "Tool_1.0/libx.so": self.ELF, "Tool_1.0/data.bin": b"x" * 50})
        self.assertEqual(archivio.read_archive("tool", path, "a.zip"), ({"program": "Tool", "flat": False}, ""))

    def test_senza_cartella_intorno_l_archivio_e_piatto(self):
        path = self.zip({"tool": self.ELF, "readme.txt": b"hi"})
        self.assertEqual(archivio.read_archive("tool", path, "a.zip")[0], {"program": "tool", "flat": True})

    def test_due_programmi_e_nessuno_col_nome_dell_app_non_si_sceglie(self):
        path = self.zip({"one": self.ELF, "two": self.ELF})
        reading, why = archivio.read_archive("tool", path, "a.zip")
        self.assertIsNone(reading)
        self.assertIn("2 programmi", why)

    def test_un_nome_con_due_punti_o_un_percorso_fuori_non_e_semplice(self):
        for name in ("../x", "/x", "a/../b", "a/./b", "a//b", "a:b"):
            self.assertFalse(archivio.plain(name), name)
        self.assertTrue(archivio.plain("OpenBrush_Data/localization(en)_x.bundle"))


class Conteggi(unittest.TestCase):
    def test_prima_e_dopo_per_sistema_contando_solo_gli_esiti_freschi(self):
        verified = {"macos": {"arm64": ["a"]}, "linux": {"x64": ["a", "b"]}, "windows": {"x64": ["w"]}}
        auto = {"linux": {"x64": {"a": {"date": "2026-11-30"}, "c": {"date": "2026-11-29"}, "d": {"date": "2026-10-01"}}},
                "macos": {"arm64": {"m": {"date": "2026-11-30"}, "n": {"date": "2026-11-30", "rule": "installatore_pkg"}}}}
        rows = tool.counts(verified, auto, DAY)
        self.assertEqual(rows["linux/x64"], {"prima": 2, "dopo": 3}, "a è già provata e d è scaduto")
        self.assertEqual(rows["macos/arm64"], {"prima": 1, "dopo": 2}, "chi chiede una regola non conta")
        self.assertEqual(rows["windows/x64"], {"prima": 1, "dopo": 1}, "senza voci Windows fresche non si aggiunge nulla")
        withwin = tool.counts(verified, {**auto, "windows": {"x64": {"w": {"date": "2026-11-30"}, "x": {"date": "2026-11-30"}}}}, DAY)
        self.assertEqual(withwin["windows/x64"], {"prima": 1, "dopo": 2}, "w è già provata: conta x")
        for system in ("macos/x64", "linux/arm64", "freebsd/x64"):
            self.assertEqual(rows[system], {"prima": 0, "dopo": 0})
        self.assertEqual(tool.counts(verified)["linux/x64"], {"prima": 2, "dopo": 2})

    def test_le_ricette_di_consenso_del_launcher_contano_una_sola_volta(self):
        """#474: czkawka ha il tasto Installa su Mac grazie a una ricetta del launcher, senza stare nei due elenchi."""
        verified = {"macos": {"arm64": ["a"]}}
        auto = {"macos": {"arm64": {"m": {"date": "2026-11-30"}}}}
        rows = tool.counts(verified, auto, DAY, consent={"a", "m", "k"})
        self.assertEqual(rows["macos/arm64"], {"prima": 1, "dopo": 3}, "a e m ci sono già: conta solo k")
        self.assertEqual(tool.counts(verified, auto, DAY, consent={"k"})["linux/x64"], {"prima": 0, "dopo": 0}, "il consenso è solo di Apple Silicon")
        self.assertIn("czkawka", tool.consent_ids(), "le ricette si leggono da mac_consent.rs, anche quelle scritte su più righe")
        self.assertIn("rawtherapee", tool.consent_ids())

    @unittest.skipUnless(shutil.which("cargo"), "serve cargo per far contare l'app")
    def test_i_conti_di_python_sono_quelli_dell_app(self):
        """#474: le note della release (`counts`) e la barra e il tasto dell'app danno lo stesso numero per ogni sistema, sul dato vero."""
        with tempfile.TemporaryDirectory() as scratch:
            out = Path(scratch) / "conti.json"
            run = subprocess.run(["cargo", "test", "-p", "shiftanything-tauri-proof", "--bins", "counts_for_the_python_check"],
                                 cwd=tool.ROOT, env={**os.environ, "SHIFT_WRITE_COUNTS": str(out)}, capture_output=True, text=True)
            self.assertEqual(run.returncode, 0, run.stdout[-2000:] + run.stderr[-2000:])
            app = json.loads(out.read_text())
        snap = tool.read_json(tool.ROOT / "tools/snap_verificati.json")
        notes = tool.counts(tool.read_json(tool.VERIFIED), tool.read_json(tool.AUTO), consent=tool.consent_ids(), snap=snap)
        self.assertEqual({system: row["dopo"] for system, row in notes.items()}, app)

    def test_un_esito_scade_dopo_trenta_giorni(self):
        self.assertTrue(tool.is_fresh({"date": "2026-11-30"}, DAY))
        self.assertTrue(tool.is_fresh({"date": "2026-10-31"}, DAY))
        self.assertFalse(tool.is_fresh({"date": "2026-10-30"}, DAY))
        self.assertFalse(tool.is_fresh({"date": "2026-12-01"}, DAY))
        self.assertFalse(tool.is_fresh({"date": "ieri"}, DAY))


class Rete(unittest.TestCase):
    def answer(self, chunks, error=None):
        class Answer(io.BytesIO):
            def read(self, size=-1):
                if error:
                    raise error
                return chunks.pop(0) if chunks else b""
        return Answer()

    def test_il_manifesto_si_legge_con_un_tetto(self):
        with mock.patch.object(tool, "urlopen", return_value=self.answer([b"a" * 10])):
            self.assertEqual(tool.fetch_text("https://example.test/SHA256SUMS.txt"), "a" * 10)
        with mock.patch.object(tool, "MAX_MANIFEST_BYTES", 5), self.assertRaises(ValueError):
            with mock.patch.object(tool, "urlopen", return_value=self.answer([b"a" * 10])):
                tool.fetch_text("https://example.test/SHA256SUMS.txt")

    def test_le_righe_del_manifesto_si_leggono_come_le_legge_il_launcher(self):
        text = f"{SHA}  a.AppImage\n{OTHER} *b.AppImage\nnon è una riga\n"
        self.assertEqual(tool.listed_hash(text, "a.AppImage"), SHA)
        self.assertEqual(tool.listed_hash(text, "b.AppImage"), OTHER)
        self.assertIsNone(tool.listed_hash(text, "c.AppImage"))

    def test_un_esempio_rust_che_fallisce_non_si_degna_di_silenzio(self):
        done = subprocess.CompletedProcess(["cargo"], 101, "", "error: could not compile")
        with mock.patch.object(tool.subprocess, "run", return_value=done), self.assertRaises(RuntimeError):
            tool.rust("candidates")

    def test_l_esempio_si_lancia_dalla_radice_del_repo(self):
        done = subprocess.CompletedProcess(["cargo"], 0, "[]\n", "")
        with mock.patch.object(tool.subprocess, "run", return_value=done) as run:
            self.assertEqual(tool.rust("select", "{}"), [])
        command = run.call_args.args[0]
        self.assertEqual(command[command.index("--example") + 1], "auto_check")
        self.assertEqual((run.call_args.kwargs["cwd"], run.call_args.kwargs["input"]), (tool.ROOT, "{}"))


@richiede_jsonschema
class SchemaDato(unittest.TestCase):
    def test_il_dato_interno_ha_la_forma_lettadal_file_firmato(self):
        import jsonschema

        entry = {"type": "object", "additionalProperties": False,
                 "required": ["date", "tag", "asset", "kind", "sha256", "size", "source", "sample"],
                 "properties": {"date": {"pattern": r"^\d{4}-\d{2}-\d{2}$"}, "tag": {"type": "string", "minLength": 1, "maxLength": 64},
                                "asset": {"type": "string", "minLength": 1, "maxLength": 200}, "kind": {"enum": ["Dmg", "AppImage"]},
                                "sha256": {"pattern": "^[0-9a-f]{64}$"}, "size": {"type": "integer"}, "source": {"enum": ["digest"]}, "sample": {"type": "boolean"}}}
        schema = {"type": "object", "additionalProperties": False, "properties": {"macos": {"additionalProperties": False, "properties": {"arm64": {"type": "object", "additionalProperties": entry}}},
                                                                                   "linux": {"additionalProperties": False, "properties": {"x64": {"type": "object", "additionalProperties": entry}}}}}
        dato = {"linux": {"x64": {"alpha": {"date": "2026-11-30", "tag": "v1.2.3", "asset": "a.AppImage", "kind": "AppImage", "sha256": SHA, "size": 10, "source": "digest", "sample": False}}}}
        jsonschema.validate(dato, schema)
        dato["linux"]["x64"]["alpha"]["sha256"] = "corto"
        with self.assertRaises(jsonschema.ValidationError):
            jsonschema.validate(dato, schema)


if __name__ == "__main__":
    unittest.main()
