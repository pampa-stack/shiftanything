"""#485: the release also carries four copies without the version in their name; same bytes, same hash, not in latest.json."""

import hashlib
import importlib.util
import json
import re
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "packaging" / "link-fissi.py"
UPDATER = (ROOT / "packaging" / "package-tauri-updater.sh").read_text(encoding="utf-8")
VERSION = "0.28.0"
EXPECTED_FIXED = ["ShiftAnything-macos-arm64.dmg", "ShiftAnything-linux-amd64.deb", "ShiftAnything-linux-amd64.tar.gz", "ShiftAnything-windows-x64-setup.exe"]


def load():
    spec = importlib.util.spec_from_file_location("link_fissi", SCRIPT)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


tool = load()


def sha(data):
    return hashlib.sha256(data).hexdigest()


class Release:
    """A directory like the one package-tauri-updater.sh builds, before the fixed copies."""

    def __init__(self):
        self.scratch = tempfile.TemporaryDirectory()
        self.assets = Path(self.scratch.name) / "assets"
        self.assets.mkdir()
        self.dmg = Path(self.scratch.name) / "source.dmg"
        self.dmg.write_bytes(b"dmg bytes")
        self.data = {
            f"ShiftAnything-{VERSION}-linux-amd64.deb": b"deb bytes",
            f"ShiftAnything-{VERSION}-linux-amd64.tar.gz": b"tar bytes",
            f"ShiftAnything-{VERSION}-windows-x64-setup.exe": b"setup bytes",
            f"ShiftAnything-{VERSION}-macos-arm64.app.tar.gz": b"updater bytes",
        }
        for name, data in self.data.items():
            (self.assets / name).write_bytes(data)
        platforms = {
            "darwin-aarch64": f"ShiftAnything-{VERSION}-macos-arm64.app.tar.gz",
            "linux-x86_64-deb": f"ShiftAnything-{VERSION}-linux-amd64.deb",
            "windows-x86_64": f"ShiftAnything-{VERSION}-windows-x64-setup.exe",
        }
        manifest = {"version": VERSION, "platforms": {t: {"signature": "s", "url": f"https://github.com/o/r/releases/download/v{VERSION}/{n}"} for t, n in platforms.items()}}
        self.manifest = self.assets / "latest.json"
        self.manifest.write_text(json.dumps(manifest), encoding="utf-8")

    def make(self):
        return tool.make(VERSION, self.assets, self.dmg)

    def write_sums(self):
        rows = [f"{tool.sha256(path)}  {path.name}" for path in sorted(self.assets.iterdir()) if path.name != "SHA256SUMS.txt"]
        (self.assets / "SHA256SUMS.txt").write_text("\n".join(rows) + "\n", encoding="utf-8")

    def check(self):
        tool.check(VERSION, self.assets, sha(b"dmg bytes"))


class Copies(unittest.TestCase):
    def test_the_four_copies_have_the_fixed_names_and_the_hash_of_the_versioned_files(self):
        release = Release()
        self.assertEqual(release.make(), EXPECTED_FIXED)
        self.assertEqual((release.assets / "ShiftAnything-macos-arm64.dmg").read_bytes(), b"dmg bytes")
        for kind in ("deb", "tar", "setup"):
            versioned, fixed = tool.FILES[kind]
            self.assertEqual(tool.sha256(release.assets / fixed), tool.sha256(release.assets / versioned.format(v=VERSION)))
        release.write_sums()
        release.check()
        rows = tool.parse_sums((release.assets / "SHA256SUMS.txt").read_text())
        for fixed in EXPECTED_FIXED:
            self.assertIn(fixed, rows, "each copy has its row in SHA256SUMS.txt")
        self.assertEqual(rows["ShiftAnything-linux-amd64.deb"], rows[f"ShiftAnything-{VERSION}-linux-amd64.deb"], "the same hash as the versioned file")

    def test_a_copy_that_differs_from_the_versioned_file_is_refused(self):
        release = Release()
        release.make()
        release.write_sums()
        (release.assets / "ShiftAnything-linux-amd64.deb").write_bytes(b"another file")
        release.write_sums()
        with self.assertRaisesRegex(tool.Refused, "not the same file|different rows"):
            release.check()
        release = Release()
        release.make()
        release.write_sums()
        with self.assertRaisesRegex(tool.Refused, "not the same file"):
            tool.check(VERSION, release.assets, sha(b"a different dmg"))

    def test_a_missing_row_or_a_missing_copy_is_refused(self):
        release = Release()
        release.make()
        release.write_sums()
        text = (release.assets / "SHA256SUMS.txt").read_text().splitlines()
        (release.assets / "SHA256SUMS.txt").write_text("\n".join(line for line in text if "setup.exe" not in line or "-0.28.0-" in line) + "\n")
        with self.assertRaisesRegex(tool.Refused, "row of ShiftAnything-windows-x64-setup.exe"):
            release.check()
        release = Release()
        release.make()
        (release.assets / "ShiftAnything-linux-amd64.tar.gz").unlink()
        release.write_sums()
        with self.assertRaisesRegex(tool.Refused, "ShiftAnything-linux-amd64.tar.gz is missing"):
            release.check()

    def test_latest_json_never_names_a_fixed_copy_and_the_copies_have_no_signature(self):
        release = Release()
        release.make()
        release.write_sums()
        release.check()
        document = json.loads(release.manifest.read_text())
        document["platforms"]["linux-x86_64-deb"]["url"] = "https://github.com/o/r/releases/latest/download/ShiftAnything-linux-amd64.deb"
        release.manifest.write_text(json.dumps(document))
        with self.assertRaisesRegex(tool.Refused, "latest.json names"):
            release.check()
        fresh = Release()
        for fixed in EXPECTED_FIXED:
            self.assertNotIn(fixed, fresh.manifest.read_text(), "the manifest the script writes does not name them")
        release = Release()
        release.make()
        (release.assets / "ShiftAnything-linux-amd64.deb.sig").write_text("x")
        release.write_sums()
        with self.assertRaisesRegex(tool.Refused, "no signature"):
            release.check()

    def test_it_never_overwrites_and_refuses_a_missing_source_or_a_bad_version(self):
        release = Release()
        release.make()
        with self.assertRaisesRegex(tool.Refused, "already there"):
            release.make()
        release = Release()
        (release.assets / f"ShiftAnything-{VERSION}-linux-amd64.deb").unlink()
        with self.assertRaisesRegex(tool.Refused, "is missing"):
            release.make()
        with self.assertRaisesRegex(tool.Refused, "three-part"):
            tool.make("0.28", release.assets, release.dmg)


class Script(unittest.TestCase):
    """The script that builds the release output uses the tool, in the right places."""

    def test_the_script_makes_the_copies_lists_them_in_the_checksums_and_ships_them(self):
        self.assertIn('link-fissi.py" make "$version" "$assets" "$dmg"', UPDATER)
        self.assertIn('link-fissi.py" check "$version" "$assets" "$expected_dmg_hash"', UPDATER)
        self.assertEqual(UPDATER.count('"${fixed[@]}"'), 2, "once in SHA256SUMS.txt, once in the files moved to the output")
        self.assertIsNone(re.search(r"^\s*mapfile ", UPDATER, re.M), "bash 3.2, the macOS default, has no mapfile")

    def test_latest_json_is_written_from_the_versioned_names_only(self):
        block = re.search(r"python3 - \"\$assets\" \"\$repo\".*?\nPY\n", UPDATER, re.S).group(0)
        self.assertNotIn("fixed", block)
        self.assertIn('("linux-x86_64-deb", linux_name)', block)
        self.assertLess(block.index("latest.json"), len(block))
        self.assertLess(UPDATER.index("link-fissi.py\" make"), UPDATER.index("shasum -a 256 \"$mac_name\""), "copies exist before the checksums")

    def test_the_release_notes_of_the_process_name_the_four_links(self):
        text = (ROOT / "packaging" / "RELEASE.md").read_text(encoding="utf-8")
        for fixed in EXPECTED_FIXED:
            self.assertIn(fixed, text)


if __name__ == "__main__":
    unittest.main()
