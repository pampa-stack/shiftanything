"""#497: one update file per key, latest-<ID>.json. Test keys only, made here: never a real key."""

import base64
import hashlib
import importlib.util
import json
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PACKAGING = ROOT / "packaging"


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


tool = load("file_per_chiave", PACKAGING / "file-per-chiave.py")
keys = load("chiave_di_prova", ROOT / "tools" / "chiave_di_prova.py")
UPDATER = (PACKAGING / "package-tauri-updater.sh").read_text(encoding="utf-8")
OLD_ID, NEW_ID, THIRD_ID = "2507AFA05790C9FB", "9BEADA6A1F5971CC", "0123456789ABCDEF"
TARGETS = {"darwin-aarch64": "macos-arm64.app.tar.gz", "linux-x86_64-deb": "linux-amd64.deb", "windows-x86_64": "windows-x64-setup.exe"}


class Setup:
    def __init__(self):
        self.scratch = tempfile.TemporaryDirectory()
        self.root = Path(self.scratch.name)
        self.keys = {}
        for name, key_id in (("old", OLD_ID), ("new", NEW_ID), ("third", THIRD_ID)):
            self.keys[name] = keys.make_key(self.root / name, key_id)

    def manifest(self, folder, signer, version, file_name="latest.json"):
        """A manifest of `version` whose three signatures are made by the test key `signer`."""
        platforms = {}
        for target, suffix in TARGETS.items():
            name = f"ShiftAnything-{version}-{suffix}"
            platforms[target] = {
                "signature": keys.sign(self.root / signer, name.encode(), version, name),
                "url": f"https://github.com/o/r/releases/download/v{version}/{name}",
            }
        folder = Path(folder)
        folder.mkdir(parents=True, exist_ok=True)
        path = folder / file_name
        path.write_text(json.dumps({"version": version, "platforms": platforms}), encoding="utf-8")
        return path


class FilePerChiave(unittest.TestCase):
    def setUp(self):
        self.s = Setup()
        self.addCleanup(self.s.scratch.cleanup)
        self.assets = self.s.root / "assets"

    def test_the_id_of_a_key_and_of_its_signature_are_the_same_and_come_from_the_key(self):
        self.assertEqual(tool.key_id(self.s.keys["new"]), NEW_ID)
        manifest = json.loads(self.s.manifest(self.assets, "new", "0.28.0").read_text())
        self.assertEqual(tool.signers(manifest), {NEW_ID})
        # The real recorded key reads as the ID the release notes name.
        self.assertEqual(tool.key_id((PACKAGING / "updater-public-key.txt").read_text()), NEW_ID)
        self.assertEqual(tool.key_id((PACKAGING / "updater-retired-public-key.txt").read_text()), OLD_ID)
        with self.assertRaises(tool.Refused):
            tool.key_id("not a key")

    def test_a_release_signed_and_compiled_with_one_key_publishes_the_file_of_that_key(self):
        self.s.manifest(self.assets, "new", "0.28.0")
        self.assertEqual(tool.make("0.28.0", self.assets, self.s.keys["new"], self.s.keys["new"]), [f"latest-{NEW_ID}.json"])
        self.assertEqual((self.assets / f"latest-{NEW_ID}.json").read_bytes(), (self.assets / "latest.json").read_bytes())
        self.assertEqual(tool.check("0.28.0", self.assets, self.s.keys["new"]), [f"latest-{NEW_ID}.json"])

    def test_a_bridge_release_gives_the_new_launchers_a_file_too_so_they_never_find_theirs_missing(self):
        # Signed by the old key, compiling the new one (the 0.26.0 case).
        self.s.manifest(self.assets, "old", "0.26.0")
        names = tool.make("0.26.0", self.assets, self.s.keys["old"], self.s.keys["new"])
        self.assertEqual(sorted(names), sorted([f"latest-{OLD_ID}.json", f"latest-{NEW_ID}.json"]))
        self.assertEqual(tool.check("0.26.0", self.assets, self.s.keys["new"]), sorted(names))
        # The file of the new key in a bridge release only describes this very release: it is not an update for anyone.
        self.assertEqual(json.loads((self.assets / f"latest-{NEW_ID}.json").read_text())["version"], "0.26.0")

    def test_a_file_signed_by_another_key_than_the_one_it_is_named_after_is_refused(self):
        """The failure of 9 Dec 2026, in files: a copy with key A reads latest-A.json, which must be signed by A."""
        self.s.manifest(self.assets, "new", "0.28.0")
        tool.make("0.28.0", self.assets, self.s.keys["new"], self.s.keys["new"])
        # The file of the old key, but signed by the new one: an old copy would fail on it.
        self.s.manifest(self.assets, "new", "0.27.1", f"latest-{OLD_ID}.json")
        with self.assertRaisesRegex(tool.Refused, "another key"):
            tool.check("0.28.0", self.assets, self.s.keys["new"])

    def test_the_file_of_the_launchers_key_must_be_there(self):
        self.s.manifest(self.assets, "old", "0.28.0")
        tool.make("0.28.0", self.assets, self.s.keys["old"], self.s.keys["old"])
        with self.assertRaisesRegex(tool.Refused, f"latest-{NEW_ID}.json.*missing"):
            tool.check("0.28.0", self.assets, self.s.keys["new"])

    def test_make_refuses_a_latest_json_that_is_not_this_version_signed_by_the_signing_key(self):
        self.s.manifest(self.assets, "old", "0.28.0")
        with self.assertRaises(tool.Refused):
            tool.make("0.28.0", self.assets, self.s.keys["new"], self.s.keys["new"])
        with self.assertRaises(tool.Refused):
            tool.make("0.29.0", self.assets, self.s.keys["old"], self.s.keys["old"])

    def test_the_file_of_an_old_key_still_in_use_is_carried_into_the_next_release_and_only_if_it_is_sound(self):
        bridge = self.s.manifest(self.s.root / "published", "old", "0.26.0", f"latest-{OLD_ID}.json")
        self.s.manifest(self.assets, "new", "0.28.0")
        tool.make("0.28.0", self.assets, self.s.keys["new"], self.s.keys["new"])
        self.assertEqual(tool.carry("0.28.0", self.assets, [bridge]), [f"latest-{OLD_ID}.json"])
        self.assertEqual((self.assets / f"latest-{OLD_ID}.json").read_bytes(), bridge.read_bytes())
        self.assertEqual(sorted(tool.check("0.28.0", self.assets, self.s.keys["new"])), sorted([f"latest-{OLD_ID}.json", f"latest-{NEW_ID}.json"]))
        # Not twice, not a file of the same or a newer version, not signed by another key, not another name.
        with self.assertRaisesRegex(tool.Refused, "already"):
            tool.carry("0.28.0", self.assets, [bridge])
        fresh = self.s.root / "fresh"
        fresh.mkdir()
        for bad, version, pattern in [
            (self.s.manifest(self.s.root / "bad1", "old", "0.28.0", f"latest-{OLD_ID}.json"), "0.28.0", "older"),
            (self.s.manifest(self.s.root / "bad2", "new", "0.26.0", f"latest-{OLD_ID}.json"), "0.28.0", "another key"),
            (self.s.manifest(self.s.root / "bad3", "old", "0.26.0", "latest.json"), "0.28.0", "not named"),
        ]:
            with self.assertRaisesRegex(tool.Refused, pattern):
                tool.carry(version, fresh, [bad])
        self.assertEqual(list(fresh.iterdir()), [])

    def test_a_carried_file_must_point_to_a_release_download_of_its_own_version(self):
        path = self.s.manifest(self.s.root / "published", "old", "0.26.0", f"latest-{OLD_ID}.json")
        manifest = json.loads(path.read_text())
        manifest["platforms"]["linux-x86_64-deb"]["url"] = "http://example.invalid/x.deb"
        path.write_text(json.dumps(manifest))
        with self.assertRaisesRegex(tool.Refused, "release download"):
            tool.check_carried("0.28.0", path)

    def bridge(self, signer="old", version="0.26.0", folder="published", repo="pampa-stack/shiftanything"):
        path = self.s.manifest(self.s.root / folder, signer, version)
        text = path.read_text().replace("https://github.com/o/r/", f"https://github.com/{repo}/")
        path.write_text(text)
        return path, hashlib.sha256(path.read_bytes()).hexdigest()

    def legacy(self, path, sha, fetched=None):
        """Runs `legacy` with the packages served from memory: the data the test signatures were made over, or `fetched`."""
        real = tool.fetch
        tool.fetch = lambda url, dest: Path(dest).write_bytes(fetched if fetched is not None else Path(url).name.encode())
        self.addCleanup(setattr, tool, "fetch", real)
        return tool.legacy("0.28.0", self.assets, path, sha, self.s.keys["old"])

    def test_with_the_legacy_option_latest_json_stays_the_bridge_byte_for_byte_and_the_key_file_is_the_release(self):
        """#497: launchers up to 0.27.1 read latest.json; until 23 Dec 2026 it must not become the new release."""
        path, sha = self.bridge()
        self.s.manifest(self.assets, "new", "0.28.0")
        tool.make("0.28.0", self.assets, self.s.keys["new"], self.s.keys["new"])
        release = (self.assets / "latest.json").read_bytes()
        self.assertEqual(self.legacy(path, sha), ["latest.json"])
        self.assertEqual((self.assets / "latest.json").read_bytes(), path.read_bytes())
        self.assertEqual(json.loads((self.assets / "latest.json").read_text())["version"], "0.26.0")
        self.assertEqual((self.assets / f"latest-{NEW_ID}.json").read_bytes(), release, "the new key's file is the release")
        self.assertEqual(tool.check("0.28.0", self.assets, self.s.keys["new"]), [f"latest-{NEW_ID}.json"])

    def test_without_the_legacy_option_latest_json_is_the_release_manifest(self):
        self.s.manifest(self.assets, "new", "0.28.0")
        tool.make("0.28.0", self.assets, self.s.keys["new"], self.s.keys["new"])
        self.assertEqual(json.loads((self.assets / "latest.json").read_text())["version"], "0.28.0")
        self.assertEqual((self.assets / "latest.json").read_bytes(), (self.assets / f"latest-{NEW_ID}.json").read_bytes())

    def test_a_blob_with_the_right_key_id_and_a_broken_signature_is_refused(self):
        self.s.manifest(self.assets, "new", "0.28.0")
        before = (self.assets / "latest.json").read_bytes()
        path, sha = self.bridge()
        # The key ID and the version are right, the signature does not verify on the package it points to.
        with self.assertRaisesRegex(tool.Refused, "does not verify"):
            self.legacy(path, sha, fetched=b"another package")
        # Same, with the signature itself damaged.
        manifest = json.loads(path.read_text())
        platform = manifest["platforms"]["linux-x86_64-deb"]
        lines = base64.b64decode(platform["signature"]).decode().splitlines()
        record = bytearray(base64.b64decode(lines[1]))
        record[-1] ^= 1
        lines[1] = base64.b64encode(bytes(record)).decode()
        platform["signature"] = base64.b64encode(("\n".join(lines) + "\n").encode()).decode()
        damaged = self.s.root / "damaged.json"
        damaged.write_text(json.dumps(manifest))
        with self.assertRaisesRegex(tool.Refused, "does not verify"):
            self.legacy(damaged, hashlib.sha256(damaged.read_bytes()).hexdigest())
        self.assertEqual((self.assets / "latest.json").read_bytes(), before, "a refused file changes nothing")

    def test_a_manifest_of_a_later_release_is_not_the_bridge(self):
        self.s.manifest(self.assets, "new", "0.28.0")
        # 0.27.1, signed with the new key, with its right hash: not the bridge, refused as legacy before 23 Dec.
        path, sha = self.bridge("new", "0.27.1", "later")
        with self.assertRaisesRegex(tool.Refused, "old registered key"):
            self.legacy(path, sha)
        # The release itself, or a newer one.
        path, sha = self.bridge("old", "0.28.0", "same")
        with self.assertRaisesRegex(tool.Refused, "older version"):
            self.legacy(path, sha)

    def test_the_legacy_file_must_be_exactly_the_given_hash_and_point_only_to_this_repository(self):
        self.s.manifest(self.assets, "new", "0.28.0")
        path, sha = self.bridge()
        with self.assertRaisesRegex(tool.Refused, "SHA-256"):
            self.legacy(path, "0" * 64)
        with self.assertRaisesRegex(tool.Refused, "SHA-256"):
            self.legacy(path, "")
        other, other_sha = self.bridge(folder="other", repo="someone/else")
        with self.assertRaisesRegex(tool.Refused, "not a download of"):
            self.legacy(other, other_sha)
        broken = self.s.root / "broken.json"
        broken.write_text("{not json")
        with self.assertRaisesRegex(tool.Refused, "cannot be read"):
            self.legacy(broken, hashlib.sha256(broken.read_bytes()).hexdigest())
        self.assertEqual(json.loads((self.assets / "latest.json").read_text())["version"], "0.28.0")

    def test_the_test_signatures_verify_with_the_release_checker_so_the_proofs_rest_on_a_real_format(self):
        asset = self.s.root / "asset.bin"
        asset.write_bytes(b"payload")
        subprocess.run([sys.executable, str(ROOT / "tools" / "chiave_di_prova.py"), "sign", str(self.s.root / "new"), str(asset), "0.28.0"], check=True)
        checker = str(PACKAGING / "verify-updater-signature.py")
        run = lambda key, version: subprocess.run([sys.executable, checker, key, str(asset), version], capture_output=True).returncode
        self.assertEqual(run(self.s.keys["new"], "0.28.0"), 0)
        self.assertNotEqual(run(self.s.keys["old"], "0.28.0"), 0, "another key")
        self.assertNotEqual(run(self.s.keys["new"], "0.29.0"), 0, "another version")


class Wiring(unittest.TestCase):
    """package-tauri-updater.sh runs only on a Mac with the real keys, so its wiring is read here."""

    def test_the_release_script_makes_checks_and_ships_the_key_files(self):
        self.assertIn('file-per-chiave.py" make "$version" "$assets" "$SHIFT_UPDATER_SIGNING_PUBKEY" "$SHIFT_LAUNCHER_UPDATE_PUBKEY"', UPDATER)
        self.assertIn('file-per-chiave.py" check "$version" "$assets" "$SHIFT_LAUNCHER_UPDATE_PUBKEY"', UPDATER)
        self.assertEqual(UPDATER.count('"${key_files[@]}"'), 2, "once in SHA256SUMS.txt, once in the files moved to the output")
        self.assertLess(UPDATER.index("file-per-chiave.py\" make"), UPDATER.index('shasum -a 256 "$mac_name"'), "the files exist before the checksums")
        self.assertIn("latest.json", UPDATER.split("file-per-chiave.py\" make")[0], "latest.json is still written, for the launchers up to 0.27.1")
        self.assertIsNone(re.search(r"^\s*mapfile ", UPDATER, re.M), "bash 3.2, the macOS default, has no mapfile")
        legacy = UPDATER.index('file-per-chiave.py" legacy')
        self.assertIn("SHIFT_LEGACY_LATEST_JSON", UPDATER[:legacy])
        self.assertIn("SHIFT_LEGACY_LATEST_SHA256", UPDATER[:legacy])
        self.assertIn("updater-retired-public-key.txt", UPDATER[legacy:legacy + 300], "the bridge is verified with the old key")
        self.assertGreater(legacy, UPDATER.index('file-per-chiave.py" make'), "the key files are made from the release manifest before latest.json is replaced")
        self.assertLess(legacy, UPDATER.index('shasum -a 256 "$mac_name"'), "the checksum row of latest.json is the bridge's")

    def test_the_release_notes_explain_the_key_change_in_plain_words(self):
        text = (PACKAGING / "RELEASE.md").read_text(encoding="utf-8")
        self.assertIn("latest-9BEADA6A1F5971CC.json", text)
        self.assertIn("SHIFT_KEY_BRIDGE_FILES", text)
        self.assertIn("SHIFT_LEGACY_LATEST_JSON", text)
        self.assertIn("è chiuso dal 13 dicembre 2026", text, "the bridge of #497 is closed and RELEASE.md says when")
        self.assertIn("SHIFT_LEGACY_LATEST_SHA256=c5be994997b54ed95e4ea9762c7cc22547192beab6a486bed20888538ae09ae4", text)


if __name__ == "__main__":
    unittest.main()
