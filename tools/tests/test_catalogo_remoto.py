"""Lo script del catalogo remoto (#10): costruisce, riconta, firma solo se tutto torna."""

import base64
import json
import sys
import tempfile
import unittest
from datetime import datetime, timezone
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import catalogo_remoto as tool

try:
    from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
    from cryptography.hazmat.primitives.serialization import Encoding, NoEncryption, PrivateFormat, PublicFormat
except ImportError:  # pragma: no cover
    Ed25519PrivateKey = None

CARDS = [{"id": "alpha", "name": "Alpha"}, {"id": "beta", "name": "Beta"}, {"id": "gamma", "name": "Gamma"}]
VERIFIED = {"linux": {"x64": ["alpha", "beta"]}, "macos": {"arm64": ["alpha"]}}
DAY = datetime(2026, 12, 4, tzinfo=timezone.utc)


class Workspace(unittest.TestCase):
    """Dati finti in una cartella temporanea: lo script legge i percorsi dai suoi nomi di modulo."""

    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        root = Path(self.dir.name)
        self.cards, self.verified, self.edition = root / "cards.json", root / "verified.json", root / "edition.json"
        self.cards.write_text(json.dumps(CARDS))
        self.verified.write_text(json.dumps(VERIFIED))
        for name, path in (("CARDS", self.cards), ("VERIFIED", self.verified), ("EDITION", self.edition)):
            patch = mock.patch.object(tool, name, path)
            patch.start()
            self.addCleanup(patch.stop)
        self.addCleanup(self.dir.cleanup)
        self.out = root / "out"

    def build(self, today=DAY):
        edition = tool.build(self.out, today)
        return edition, (self.out / "shift-catalog-v1.json").read_bytes()


class BuildTests(Workspace):
    def test_counts_are_recomputed_from_the_listed_ids(self):
        _, data = self.build()
        document = json.loads(data)
        self.assertEqual(document["counts"], {"linux": {"x64": 2}, "macos": {"arm64": 1}})
        self.assertEqual(document["format"], 1)
        self.assertNotIn("apps", document)  # le schede non viaggiano nel file

    def test_unchanged_data_gives_the_same_file_and_sequence(self):
        first, data = self.build()
        second, again = self.build(datetime(2027, 1, 1, tzinfo=timezone.utc))
        self.assertEqual((first["sequence"], first["date"]), (second["sequence"], second["date"]))
        self.assertEqual(data, again)

    def test_changed_data_raises_the_sequence_and_the_date(self):
        first, _ = self.build()
        self.verified.write_text(json.dumps({**VERIFIED, "windows": {"x64": ["gamma"]}}))
        second, data = self.build(datetime(2026, 12, 9, tzinfo=timezone.utc))
        self.assertEqual(second["sequence"], first["sequence"] + 1)
        self.assertEqual(second["date"], "2026-12-09")
        self.assertEqual(json.loads(data)["sequence"], second["sequence"])

    def test_a_verified_id_without_a_card_or_a_duplicate_is_refused(self):
        self.verified.write_text(json.dumps({"linux": {"x64": ["alpha", "nobody"]}}))
        with self.assertRaises(tool.Refused):
            self.build()
        self.verified.write_text(json.dumps({"linux": {"x64": ["alpha", "alpha"]}}))
        with self.assertRaises(tool.Refused):
            self.build()
        self.cards.write_text(json.dumps(CARDS + [CARDS[0]]))
        with self.assertRaises(tool.Refused):
            self.build()

    def test_over_the_id_or_platform_limits_is_refused(self):
        with mock.patch.object(tool, "MAX_IDS", 1), self.assertRaises(tool.Refused):
            self.build()
        with mock.patch.object(tool, "MAX_SYSTEMS", 1), self.assertRaises(tool.Refused):
            self.build()
        with mock.patch.object(tool, "MAX_ARCHITECTURES", 0), self.assertRaises(tool.Refused):
            self.build()
        for bad in ({"Linux": {"x64": ["alpha"]}}, {"linux": {"x64": ["Alpha"]}}, {"linux": {"x64": ["al pha"]}}, {"linux": {"x" * 17: ["alpha"]}}):
            self.verified.write_text(json.dumps(bad))
            with self.assertRaises(tool.Refused, msg=str(bad)):
                self.build()
        with mock.patch.object(tool, "MAX_ID_LEN", 3), self.assertRaises(tool.Refused):
            self.build()

    def test_check_fails_when_the_recorded_file_hash_is_wrong(self):
        self.build()
        edition = json.loads(self.edition.read_text())
        edition["file_sha256"] = "0" * 64
        self.edition.write_text(json.dumps(edition))
        with self.assertRaises(tool.Refused):
            tool.check_edition()

    def test_check_fails_when_data_changed_without_a_new_edition(self):
        self.build()
        tool.check_edition()
        self.verified.write_text(json.dumps({**VERIFIED, "windows": {"x64": ["gamma"]}}))
        with self.assertRaises(tool.Refused):
            tool.check_edition()


@unittest.skipIf(Ed25519PrivateKey is None, "serve il pacchetto cryptography")
class SigningTests(Workspace):
    def setUp(self):
        super().setUp()
        self.key = Ed25519PrivateKey.generate()  # chiave di prova: nasce e muore nel test
        self.pem = self.key.private_bytes(Encoding.PEM, PrivateFormat.PKCS8, NoEncryption())
        self.public = self.key.public_key().public_bytes(Encoding.PEM, PublicFormat.SubjectPublicKeyInfo)
        self.signed = lambda data: tool.sign(data, self.key, self.public)

    def test_signed_file_is_a_signature_line_then_the_exact_bytes(self):
        _, data = self.build()
        signed = self.signed(data)
        line, _, body = signed.partition(b"\n")
        self.assertEqual(len(base64.b64decode(line)), 64)
        self.assertEqual(body, data)
        tool.verify(signed, self.public)

    def test_signing_is_refused_when_counts_do_not_match(self):
        _, data = self.build()
        document = json.loads(data)
        document["counts"]["linux"]["x64"] = 3
        with self.assertRaises(tool.Refused):
            self.signed(json.dumps(document).encode())
        with self.assertRaises(tool.Refused):
            self.signed(data + b" ")  # byte diversi da quelli dell'edizione

    def test_signing_is_refused_when_the_file_is_not_the_current_edition(self):
        _, data = self.build()
        document = json.loads(data)
        document["sequence"] += 5
        with self.assertRaises(tool.Refused):
            self.signed(json.dumps(document).encode())

    def test_a_changed_byte_or_another_key_fails_verification(self):
        from cryptography.exceptions import InvalidSignature

        _, data = self.build()
        signed = self.signed(data)
        with self.assertRaises(InvalidSignature):
            tool.verify(signed + b" ", self.public)
        other = Ed25519PrivateKey.generate().public_key().public_bytes(Encoding.PEM, PublicFormat.SubjectPublicKeyInfo)
        with self.assertRaises(InvalidSignature):
            tool.verify(signed, other)
        with self.assertRaises(tool.Refused):
            tool.verify(data, self.public)  # senza riga di firma

    def test_signing_is_refused_with_the_wrong_key_or_while_no_public_key_is_configured(self):
        _, data = self.build()
        other = Ed25519PrivateKey.generate()
        with self.assertRaises(tool.Refused):
            tool.sign(data, other, self.public)
        with self.assertRaises(tool.Refused):
            tool.sign(data, self.key, b"nota: nessuna chiave ancora")

    def test_a_signature_line_that_is_not_strict_base64_is_refused(self):
        _, data = self.build()
        line, _, body = self.signed(data).partition(b"\n")
        from cryptography.exceptions import InvalidSignature

        with self.assertRaises((tool.Refused, InvalidSignature, ValueError)):
            tool.verify(line + b"!!\n" + body, self.public)

    def test_the_key_comes_from_the_environment_only(self):
        with mock.patch.dict("os.environ", {"SHIFT_TEST_KEY": self.pem.decode()}):
            self.assertIsNotNone(tool.private_key("SHIFT_TEST_KEY"))
        with mock.patch.dict("os.environ", {}, clear=True), self.assertRaises(tool.Refused):
            tool.private_key("SHIFT_TEST_KEY")


class RealDataTests(unittest.TestCase):
    def test_the_committed_edition_matches_the_verified_platforms(self):
        # Fails when verified-platforms.json changes without `python3 tools/catalogo_remoto.py build --out DIR`.
        tool.check_edition()

    def test_the_repository_data_passes_the_input_checks(self):
        tool.check_inputs(tool.read_json(tool.CARDS), tool.read_json(tool.VERIFIED))


if __name__ == "__main__":
    unittest.main()
