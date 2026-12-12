"""L'espansione dei .pkg nella lettura statica Mac: script e destinazioni fuori da /Applications
rifiutati, una sola app letta come negli archivi. Solo fixture sintetiche, nessun pacchetto vero."""

import os
import shutil
import stat
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import lettura_statica_mac as lettura


def package_info(location="/Applications"):
    return (b'<?xml version="1.0" encoding="UTF-8"?>\n'
            b'<pkg-info format-version="2" identifier="org.own.pkg" version="1.0" install-location="'
            + location.encode() + b'" auth="root">'
            b'<payload installKBytes="1" numberOfFiles="1"/>'
            b'</pkg-info>')


def app_bundle(root, name="Foo.app", bundle_id="org.own.foo"):
    app = root / name
    macos = app / "Contents" / "MacOS"
    macos.mkdir(parents=True)
    (app / "Contents" / "Info.plist").write_bytes(
        b'<?xml version="1.0" encoding="UTF-8"?><plist version="1.0"><dict>'
        b'<key>CFBundleIdentifier</key><string>' + bundle_id.encode() + b'</string>'
        b'<key>CFBundleExecutable</key><string>Foo</string>'
        b'<key>CFBundleShortVersionString</key><string>1.0</string></dict></plist>')
    binary = macos / "Foo"
    binary.write_bytes(b"\xcf\xfa\xed\xfe" + b"\x00" * 100)
    binary.chmod(binary.stat().st_mode | stat.S_IXUSR)
    return app


def component(expanded, name="org.own.pkg", location="/Applications", scripts=(), payload=()):
    comp = expanded / f"{name}.pkg"
    comp.mkdir(parents=True, exist_ok=True)
    if scripts:
        (comp / "Scripts").mkdir(parents=True, exist_ok=True)
    for script in scripts:
        (comp / "Scripts" / script).write_text("#!/bin/sh\n")
    (comp / "PackageInfo").write_bytes(package_info(location))
    load = comp / "Payload"
    load.mkdir(parents=True, exist_ok=True)
    for entry in payload:
        target = load / entry
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(b"data")
    return comp


def fake_pkgutil(fixture):
    """Un pkgutil finto: crea la cartella di espansione e copia la fixture già pronta."""
    def fake(args, timeout=300):
        dest = Path(args[-1])
        assert not dest.exists(), "pkgutil crea la destinazione da se: non va pre-creata"
        dest.mkdir(parents=True)
        for entry in fixture.iterdir():
            target = dest / entry.name
            if entry.is_dir() and not entry.is_symlink():
                shutil.copytree(entry, target, symlinks=True)
            elif entry.is_symlink():
                target.symlink_to(os.readlink(entry))
            else:
                target.write_bytes(entry.read_bytes())
        return 0, "", ""
    return fake


def failing_pkgutil(args, timeout=300):
    return 1, "", "pkgutil: unknown error"


class PkgExpansion(unittest.TestCase):
    def expand(self, fixture, run=None):
        folder = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, folder, True)
        found = {}
        reason = lettura.expand_and_read_pkg(Path("fake.pkg"), folder, found, run=run or fake_pkgutil(fixture))
        return reason, found

    def test_pacchetto_con_script_di_postinstall_rifiutato(self):
        with tempfile.TemporaryDirectory() as raw:
            expanded = Path(raw)
            component(expanded, scripts=("postinstall",))
            reason, _ = self.expand(expanded)
        self.assertIn("postinstall", reason)

    def test_pacchetto_con_script_di_preinstall_rifiutato(self):
        with tempfile.TemporaryDirectory() as raw:
            expanded = Path(raw)
            component(expanded, scripts=("preinstall",))
            reason, _ = self.expand(expanded)
        self.assertIn("preinstall", reason)

    def test_destinazione_fuori_da_applications_rifiutata(self):
        with tempfile.TemporaryDirectory() as raw:
            expanded = Path(raw)
            load = component(expanded, location="/usr/local", payload=("bin/tool",))
            app_bundle(load, "Tool.app")
            reason, _ = self.expand(expanded)
        self.assertIn("/Applications", reason)

    def test_collegamento_dentro_app_che_esce_rifiutato(self):
        with tempfile.TemporaryDirectory() as raw:
            expanded = Path(raw)
            load = component(expanded, payload=("Foo.app/x",)) / "Payload"
            app_bundle(load, "Foo.app")
            (load / "Foo.app" / "Contents").mkdir(parents=True, exist_ok=True)
            (load / "Foo.app" / "Contents" / "up").symlink_to("../../../../escape")
            reason, _ = self.expand(expanded)
        self.assertIn("collegamento", reason)

    def test_piu_di_un_app_resta_senza_tasto(self):
        with tempfile.TemporaryDirectory() as raw:
            expanded = Path(raw)
            load = component(expanded, payload=("Foo.app/x", "Bar.app/y"))
            app_bundle(load, "Foo.app")
            app_bundle(load, "Bar.app", bundle_id="org.own.bar")
            reason, found = self.expand(expanded)
        self.assertIsNone(reason)
        self.assertEqual(found["bundles"], [])

    def test_espansione_fallita_resta_senza_tasto(self):
        reason, _ = self.expand(Path("/inesistente"), run=failing_pkgutil)
        self.assertIn("non espandibile", reason)

    def test_app_singola_in_applications_si_legge(self):
        with tempfile.TemporaryDirectory() as raw:
            expanded = Path(raw)
            load = component(expanded, payload=("Foo.app/x",)) / "Payload"
            app = app_bundle(load, "Foo.app")
            (load / "Foo.app" / "x").write_bytes(b"data")
            read = {}
            with mock.patch.object(lettura, "read_bundle", return_value={"bundle_id": "org.own.foo"}) as patched:
                reason, found = self.expand(expanded)
            patched.assert_called_once()
            self.assertEqual(patched.call_args[0][0].name, app.name)
        self.assertIsNone(reason)
        self.assertEqual(len(found["bundles"]), 1)
        self.assertEqual(found["bundles"][0]["bundle_id"], "org.own.foo")

    def test_payload_alla_radice_con_app_dentro_applications_si_legge(self):
        with tempfile.TemporaryDirectory() as raw:
            load = component(Path(raw), location="/") / "Payload"
            app_bundle(load / "Applications", "Foo.app")
            with mock.patch.object(lettura, "read_bundle", return_value={"bundle_id": "org.own.foo"}) as read:
                reason, found = self.expand(Path(raw))
            read.assert_called_once()
        self.assertIsNone(reason)
        self.assertEqual(len(found["bundles"]), 1)

    def test_collegamento_con_destinazione_fuori_da_applications_rifiutato(self):
        with tempfile.TemporaryDirectory() as raw:
            load = component(Path(raw), location="/") / "Payload"
            app_bundle(load / "Applications", "Foo.app")
            (load / "alias").symlink_to("Applications", target_is_directory=True)
            reason, _ = self.expand(Path(raw))
        self.assertIn("fuori da /Applications", reason or "")

    def test_script_con_nome_non_standard_rifiutato(self):
        with tempfile.TemporaryDirectory() as raw:
            load = component(Path(raw), scripts=("setup",)) / "Payload"
            app_bundle(load, "Foo.app")
            with mock.patch.object(lettura, "read_bundle", return_value={"bundle_id": "org.own.foo"}):
                reason, _ = self.expand(Path(raw))
        self.assertIn("setup", reason or "")

    def test_pacchetto_senza_sottocontenitore_si_legge(self):
        with tempfile.TemporaryDirectory() as raw:
            expanded = Path(raw)
            (expanded / "PackageInfo").write_bytes(package_info("/Applications"))
            load = expanded / "Payload"
            load.mkdir()
            app_bundle(load, "Foo.app")
            with mock.patch.object(lettura, "read_bundle", return_value={"bundle_id": "org.own.foo"}):
                reason, found = self.expand(expanded)
        self.assertIsNone(reason)
        self.assertEqual(len(found["bundles"]), 1)

    def test_payload_con_collegamento_rifiutato(self):
        with tempfile.TemporaryDirectory() as raw:
            expanded = Path(raw)
            load = component(expanded, payload=("Foo.app/x",)) / "Payload"
            app_bundle(load, "Foo.app")
            moved = load.parent / "Altro"
            load.rename(moved)
            load.symlink_to(moved, target_is_directory=True)
            reason, _ = self.expand(expanded)
        self.assertIn("collegamento", reason)

    def test_collegamento_interno_resta(self):
        with tempfile.TemporaryDirectory() as raw:
            expanded = Path(raw)
            load = component(expanded, payload=("Foo.app/x", "Frameworks/Versions/A/lib")) / "Payload"
            app_bundle(load, "Foo.app")
            (load / "Frameworks" / "Versions" / "Current").symlink_to("A")
            (load / "docs").symlink_to("Foo.app/Contents")
            read = {}
            with mock.patch.object(lettura, "read_bundle", return_value={"bundle_id": "org.own.foo"}) as patched:
                reason, found = self.expand(expanded)
            patched.assert_called_once()
        self.assertIsNone(reason)
        self.assertEqual(len(found["bundles"]), 1)

    def test_destinazione_con_puntini_rifiutata(self):
        with tempfile.TemporaryDirectory() as raw:
            expanded = Path(raw)
            component(expanded, location="/Applications/../Library", payload=("Foo.app/x",))
            reason, _ = self.expand(expanded)
        self.assertIn("destinazione", reason)

    def test_packageinfo_enorme_rifiutato_senza_leggerlo(self):
        with tempfile.TemporaryDirectory() as raw:
            expanded = Path(raw)
            load = component(expanded, payload=("Foo.app/x",))
            with (load / "PackageInfo").open("wb") as stream:
                stream.write(b"<?xml version=\"1.0\"?><pkg-info install-location=\"/Applications\">")
                stream.write(b"x" * 1_000_001)
            reason, _ = self.expand(expanded)
        self.assertIn("troppo grande", reason)

    def test_packageinfo_enorme_mai_letto(self):
        with tempfile.TemporaryDirectory() as raw:
            expanded = Path(raw)
            load = component(expanded, payload=("Foo.app/x",))
            with (load / "PackageInfo").open("wb") as stream:
                stream.write(b"<?xml version=\"1.0\"?><pkg-info install-location=\"/Applications\">")
                stream.write(b"x" * 1_000_001)
            real_read_bytes = Path.read_bytes

            def spy(self):
                data = real_read_bytes(self)
                if (self.name == "PackageInfo" and len(data) > lettura.PACKAGE_INFO_MAX_BYTES
                        and expanded not in self.parents):
                    raise AssertionError("PackageInfo oltre 1 MB letto dal codice")
                return data

            with mock.patch.object(Path, "read_bytes", autospec=True, side_effect=spy):
                reason, _ = self.expand(expanded)
        self.assertIn("troppo grande", reason)

    def test_packageinfo_non_pkginfo_rifiutato(self):
        with tempfile.TemporaryDirectory() as raw:
            expanded = Path(raw)
            load = component(expanded, payload=("Foo.app/x",))
            (load / "PackageInfo").write_bytes(
                b'<?xml version="1.0"?><plist><dict><key>install-location</key>'
                b'<string>/Applications</string></dict></plist>')
            reason, _ = self.expand(expanded)
        self.assertIn("illeggibile", reason)

    def test_packageinfo_senza_destinazione_installa_alla_radice(self):
        with tempfile.TemporaryDirectory() as raw:
            expanded = Path(raw)
            load = component(expanded, payload=("Foo.app/x",))
            app_bundle(load / "Payload", "Foo.app")
            (load / "PackageInfo").write_bytes(
                b'<?xml version="1.0"?><pkg-info format-version="2" identifier="org.own.pkg" version="1.0">'
                b'<payload installKBytes="1" numberOfFiles="1"/></pkg-info>')
            reason, _ = self.expand(expanded)
        self.assertIn("/Applications", reason)

    def test_destnazioni(self):
        self.assertEqual(lettura.installed_under_applications("/Applications", Path("Foo.app")), "/Applications/Foo.app")
        self.assertEqual(lettura.installed_under_applications("/", Path("Applications/Foo.app")), "/Applications/Foo.app")
        self.assertIsNone(lettura.installed_under_applications("/", Path("Library/Foo")))
        self.assertIsNone(lettura.installed_under_applications("/usr/local", Path("bin/tool")))
        self.assertIsNone(lettura.installed_under_applications("relativa", Path("Foo.app")))
        self.assertIsNone(lettura.installed_under_applications("/Applications/../Library", Path("Foo.app")))
        self.assertIsNone(lettura.installed_under_applications("/Applications", Path("../Foo.app")))


if __name__ == "__main__":
    unittest.main()
