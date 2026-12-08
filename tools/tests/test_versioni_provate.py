"""La versione provata di ogni app verificata (#385)."""

import json
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import versioni_provate as vp  # noqa: E402


class ClassifyTests(unittest.TestCase):
    def test_the_same_version_is_current_with_or_without_the_v(self):
        self.assertEqual(vp.classify("v0.10.3", "0.10.3"), "current")
        self.assertEqual(vp.classify("0.10.3", "V0.10.3"), "current")

    def test_another_version_is_earlier_and_a_longer_number_is_not_the_same(self):
        self.assertEqual(vp.classify("v0.10.2", "v0.10.3"), "earlier")
        self.assertEqual(vp.classify("1.2", "1.20"), "earlier")

    def test_an_unknown_version_or_a_card_without_one_is_never_current(self):
        for proven in ("sconosciuta", "", None):
            self.assertEqual(vp.classify(proven, "v1.0"), "unknown")
        self.assertEqual(vp.classify("v1.0", None), "unknown")


class CheckTests(unittest.TestCase):
    verified = {"linux": {"x64": ["a", "b"]}}

    def test_the_lists_must_name_the_same_apps(self):
        vp.check(self.verified, {"linux": {"x64": {"a": "1", "b": "sconosciuta"}}})
        with self.assertRaisesRegex(vp.Refused, "senza riga.*'b'.*versioni_provate.py set linux x64 ID VERSIONE"):
            vp.check(self.verified, {"linux": {"x64": {"a": "1"}}})
        with self.assertRaisesRegex(vp.Refused, "senza app verificata.*'c'"):
            vp.check(self.verified, {"linux": {"x64": {"a": "1", "b": "1", "c": "1"}}})
        with self.assertRaisesRegex(vp.Refused, "versione vuota"):
            vp.check(self.verified, {"linux": {"x64": {"a": "1", "b": " "}}})

    def test_the_files_in_the_repository_agree_and_every_app_is_in_a_column(self):
        verified, versions, cards = vp.read(vp.VERIFIED), vp.read(vp.VERSIONS), vp.read(vp.CARDS)
        vp.check(verified, versions)
        for (system, architecture), sets in vp.summarize(verified, versions, cards).items():
            self.assertEqual(set().union(*sets.values()), set(verified[system][architecture]))
            self.assertEqual(sum(map(len, sets.values())), len(verified[system][architecture]), "an app in two columns")


class SetTests(unittest.TestCase):
    def test_set_writes_the_version_sorted_and_refuses_an_app_that_is_not_verified(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / vp.TAURI).mkdir(parents=True)
            (root / vp.VERIFIED).write_text(json.dumps({"windows": {"x64": ["a", "b"]}}), encoding="utf-8")
            (root / vp.VERSIONS).write_text(json.dumps({"windows": {"x64": {"b": "1"}}}), encoding="utf-8")
            with patch.object(vp, "ROOT", root):
                vp.set_version("windows", "x64", "a", " v2.0 ")
                self.assertEqual(json.loads((root / vp.VERSIONS).read_text()), {"windows": {"x64": {"a": "v2.0", "b": "1"}}})
                with self.assertRaisesRegex(vp.Refused, "non è verificata"):
                    vp.set_version("windows", "x64", "zzz", "1")
                with self.assertRaises(vp.Refused):
                    vp.set_version("windows", "x64", "a", " ")


if __name__ == "__main__":
    unittest.main()
