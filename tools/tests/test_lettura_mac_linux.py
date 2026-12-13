"""Own synthetic archives and receipts. No package is executed."""

import plistlib
import shutil
import struct
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import lettura_statica_mac_confronta as comparison
import lettura_statica_mac_linux as linux
import macho_team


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


    def test_cms_team_requires_the_signed_code_directory_and_the_signer_ou(self):
        # Original synthetic Mach-O and CodeDirectory. Model the two OpenSSL
        # calls to exercise the parser on hosts without the Linux sandbox.
        directory = bytearray(63)
        struct.pack_into(">III", directory, 0, 0xFADE0C02, len(directory), 0x20200)
        struct.pack_into(">I", directory, 48, 52)
        directory[52:] = b"OWNTEAM123\0"
        cms = b"own detached signature"
        wrapper = struct.pack(">II", 0xFADE0B01, len(cms) + 8) + cms
        table = struct.pack(">IIII", 0, 28, 0x10000, 28 + len(directory))

        def executable(code_directory):
            signature = struct.pack(">III", 0xFADE0CC0, 28 + len(code_directory) + len(wrapper), 2)
            signature += table + code_directory + wrapper
            header = struct.pack("<IIIIIIII", 0xFEEDFACF, 0x100000C, 0, 2, 1, 16, 0, 0)
            main = self.root / "main"
            main.write_bytes(header + struct.pack("<IIII", 0x1D, 16, 48, len(signature)) + signature)
            return main

        def sandbox(command, source, output=None):
            if command[1] == "cms":
                self.assertIn("-verify", command)
                self.assertNotIn("-no_content_verify", command)
                self.assertNotIn("-noverify", command)
                self.assertIn("/input/root.pem", command)
                self.assertEqual(cms, (source / "signature").read_bytes())
                if (source / "directory").read_bytes() != directory:
                    return 1, "content verification failure"
                (output / "signer.pem").write_text("-----BEGIN CERTIFICATE-----\nOWN\n-----END CERTIFICATE-----\n")
                return 0, ""
            if command[1] == "verify":
                return 0, "depth=2: Apple Root CA\n"
            return 0, (f"subject=\n    OU={ou}\nCertificate:\n  1.2.840.113635.100.6.1.13:\n"
                       "    X509v3 Extended Key Usage: critical\n        Code Signing\n")

        ou = "OWNTEAM123"
        self.assertEqual(ou, macho_team.read_team(executable(directory), sandbox))
        self.assertIsNone(macho_team.read_team(executable(directory.replace(b"OWNTEAM123", b"OTHERTEAM1")), sandbox))
        ou = "OTHERTEAM1"
        self.assertIsNone(macho_team.read_team(executable(directory), sandbox))

    @unittest.skipUnless(shutil.which("openssl"), "requires the Linux reader's OpenSSL tool")
    def test_a_self_signed_signer_cannot_claim_the_team_in_a_code_directory(self):
        # Original ephemeral certificate and CMS for a fictional test team.
        directory = bytearray(63)
        struct.pack_into(">III", directory, 0, 0xFADE0C02, len(directory), 0x20200)
        struct.pack_into(">I", directory, 48, 52)
        directory[52:] = b"OWNTEAM123\0"
        self.root.joinpath("input").write_bytes(directory)
        subprocess.run(["openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "1",
                        "-subj", "/CN=Own Fixture/OU=OWNTEAM123", "-addext", "extendedKeyUsage=codeSigning",
                        "-addext", "1.2.840.113635.100.6.1.13=DER:05:00", "-keyout", "key.pem", "-out", "cert.pem"],
                       cwd=self.root, capture_output=True, check=True)
        subprocess.run(["openssl", "cms", "-sign", "-binary", "-outform", "DER", "-in", "input",
                        "-signer", "cert.pem", "-inkey", "key.pem", "-out", "cms"],
                       cwd=self.root, capture_output=True, check=True)

        def run_openssl(command, source, output=None):
            def local_path(argument):
                if argument == "/input":
                    return str(source)
                if argument.startswith("/input/"):
                    return str(source / argument.removeprefix("/input/"))
                if argument.startswith("/output/"):
                    return str(output / argument.removeprefix("/output/"))
                return argument

            result = subprocess.run([local_path(argument) for argument in command],
                                    stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, check=False)
            return result.returncode, result.stdout

        self.assertIsNone(macho_team.signer_team(directory, self.root.joinpath("cms").read_bytes(),
                                                self.root, run_openssl))

    def test_an_environmental_extraction_failure_can_be_retried(self):
        item = {"id": "own", "url": "https://own.invalid/a.zip", "asset": "a.zip", "bytes": 200, "sha256": "a" * 64}
        with patch.object(linux, "download", return_value=True), patch.object(
            linux, "sandbox", return_value=(1, "No space left on device")
        ):
            receipt = linux.inspect(item, self.root)
        self.assertTrue(receipt["retry"])
        self.assertFalse(receipt["structural_pass"])

    def test_unverified_bytes_never_reach_the_archive_reader(self):
        item = {"id": "own", "url": "https://own.invalid/a.zip", "asset": "a.zip", "bytes": 200, "sha256": "a" * 64}
        with patch.object(linux, "download", return_value=False), patch.object(linux, "read_archive") as read:
            receipt = linux.inspect(item, self.root)
        self.assertFalse(receipt["hash_verified"])
        read.assert_not_called()


class Comparison(unittest.TestCase):
    def test_recipe_comparison_requires_the_same_team_and_executable(self):
        item = {"key": "0", "id": "own", "asset": "Own.zip", "url": "https://own.invalid",
                "bytes": 42, "sha256": "a" * 64}
        bundle = {"bundle": "Own.app", "archs": "x86_64 arm64",
                  "identity": {"CFBundleIdentifier": "org.example.own", "CFBundleExecutable": "Own"}}
        air = {"checks": {"bundles": ["Own.app"], "bundle_checks": [
            {**bundle, "signature_identity": ["TeamIdentifier=OWNTEAM123"]}
        ]}}
        linux_bundle = {**bundle, "team": "OWNTEAM123", "archs": "arm64 x86_64"}
        checks = {"bundles": ["Own.app"], "scope": "user", "bundle_checks": [linux_bundle]}
        receipt = {**item, "hash_verified": True, "checks": checks}
        sample = [("own-source", air, item)]
        self.assertEqual(comparison.compare_recipes(sample, {"0": receipt})["summary"]["complete"], 1)
        linux_bundle["team"] = None
        self.assertEqual(comparison.compare_recipes(sample, {"0": receipt})["summary"]["complete"], 0)
        linux_bundle["team"] = "OWNTEAM123"
        linux_bundle["identity"] = {**bundle["identity"], "CFBundleExecutable": "Wrong"}
        self.assertEqual(comparison.compare_recipes(sample, {"0": receipt})["summary"]["complete"], 0)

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
