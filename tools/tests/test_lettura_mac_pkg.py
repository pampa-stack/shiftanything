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
    return (b'<?xml version="1.0" encoding="UTF-8"?><plist version="1.0"><dict>'
            b'<key>install-location</key><string>' + location.encode() + b'</string></dict></plist>')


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
    (comp / "Scripts").mkdir(parents=True, exist_ok=True)
    for script in scripts:
        (comp / "Scripts" / script).write_text("#!/bin/sh\n")
    (comp / "PackageInfo").write_bytes(package_info(location))
    (comp / "Bom").write_bytes(b"bom")
    load = comp / "Payload"
    load.mkdir(parents=True, exist_ok=True)
    for entry in payload:
        target = load / entry
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(b"data")
    return comp


def fake_pkgutil(fixture):
    """Un pkgutil finto: copia la fixture già pronta nella cartella di espansione."""
    def fake(args, timeout=300):
        dest = Path(args[-1])
        for entry in fixture.iterdir():
            target = dest / entry.name
            if entry.is_dir():
                shutil.copytree(entry, target)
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
            load = component(expanded, payload=("Foo.app/x",))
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

    def test_destnazioni(self):
        self.assertEqual(lettura.installed_under_applications("/Applications", Path("Foo.app")), "/Applications/Foo.app")
        self.assertEqual(lettura.installed_under_applications("/", Path("Applications/Foo.app")), "/Applications/Foo.app")
        self.assertIsNone(lettura.installed_under_applications("/", Path("Library/Foo")))
        self.assertIsNone(lettura.installed_under_applications("/usr/local", Path("bin/tool")))
        self.assertIsNone(lettura.installed_under_applications("relativa", Path("Foo.app")))


if __name__ == "__main__":
    unittest.main()
