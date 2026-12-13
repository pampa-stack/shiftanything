"""Own synthetic archives and receipts. No package is executed."""

import plistlib
import struct
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import lettura_statica_mac_confronta as comparison
import lettura_statica_mac_linux as linux


class Reading(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)

    def test_udif_license_is_read_from_the_bounded_resource_plist(self):
        package = self.root / "Own.dmg"
        resources = plistlib.dumps({"resource-fork": {"blkx": [b"map"], "LPic": [b"own test"]}})
        trailer = bytearray(512)
        trailer[:4] = b"koly"
        struct.pack_into(">QQ", trailer, 216, 1, len(resources))
        package.write_bytes(b"x" + resources + trailer)
        self.assertTrue(linux.dmg_license(package))
        struct.pack_into(">QQ", trailer, 216, 1, len(resources) + 1)
        package.write_bytes(b"x" + resources + trailer)
        with self.assertRaises(linux.Unreadable):
            linux.dmg_license(package)

    def test_structural_pass_never_confers_apple_trust(self):
        checked_app = {"archs": ["x86_64", "arm64"], "depth": 1, "bundle_id": "org.own.example", "version": "1"}
        found = {"bundles": [checked_app]}
        checks = {}
        self.assertEqual(linux.OUT, linux.classify(found, checks)[0])
        self.assertEqual("user", checks["scope"])
        for extra in ({"license": True}, {"nested_level": 1}, {"bundles": [checked_app, checked_app]}):
            with self.subTest(extra=extra):
                checks = {}
                linux.classify({**found, **extra}, checks)
                self.assertNotIn("scope", checks)

    def test_dmg_shortcut_name_varies_but_other_extraction_errors_still_fail(self):
        shortcut = "ERROR: Dangerous link path was ignored : Own/Drag here : /Applications"
        output = self.root / "output"
        output.mkdir()
        with patch.object(linux, "sandbox", return_value=(2, shortcut + "\nSub items Errors: 1")):
            linux.extract(["7z"], self.root / "own.dmg", output)
        errors = shortcut + "\nERROR: Unsupported Method : Own\nSub items Errors: 2"
        with patch.object(linux, "sandbox", return_value=(2, errors)), self.assertRaises(linux.Unreadable):
            linux.extract(["7z"], self.root / "own.dmg", output)


    def test_metadata_with_non_string_identity_cannot_break_the_receipt(self):
        bundle = self.root / "Own.app"
        executable = bundle / "Contents/MacOS/Own"
        executable.parent.mkdir(parents=True)
        executable.touch()
        (bundle / "Contents/Info.plist").write_bytes(plistlib.dumps({
            "CFBundleExecutable": "Own",
            "CFBundleIdentifier": b"not a bundle identifier",
        }))
        with patch.object(linux, "archs", return_value=["arm64"]):
            reading = linux.bundle_reading(bundle)
        self.assertIsNone(reading["bundle_id"])
        self.assertEqual(["arm64"], reading["archs"])


    def test_unverified_bytes_never_reach_the_archive_reader(self):
        item = {"id": "own", "url": "https://own.invalid/a.zip", "asset": "a.zip", "bytes": 200, "sha256": "a" * 64}
        with patch.object(linux, "download", return_value=False), patch.object(linux, "read_archive") as read:
            receipt = linux.inspect(item, self.root)
        self.assertFalse(receipt["hash_verified"])
        read.assert_not_called()


class Comparison(unittest.TestCase):
    def test_differences_in_identity_and_unobserved_trust_are_reported(self):
        item = {"key": "0", "id": "own", "asset": "Own.zip", "url": "https://own.invalid", "bytes": 42, "sha256": "a" * 64}
        details = {"bundle": "Own.app", "identity": {"CFBundleIdentifier": "org.own.example"}, "codesign": "PASS"}
        air = {**item, "checks": {"bundles": ["Own.app"], "bundle_checks": [details]}}
        actual = {"bundle": "Own.app", "identity": {"CFBundleIdentifier": "org.own.other"}}
        result = comparison.compare([("own-source", air, item)], {
            "0": {**item, "hash_verified": True, "checks": {"bundles": ["Own.app"], "bundle_checks": [actual]}}
        })
        row = result["packages"][0]
        self.assertIn("checks.bundle_checks[Own.app].codesign", row["differences"])
        self.assertIn("checks.bundle_checks[Own.app].identity.CFBundleIdentifier", row["structural_differences"])
        self.assertEqual(0, result["summary"]["exact"])


if __name__ == "__main__":
    unittest.main()
