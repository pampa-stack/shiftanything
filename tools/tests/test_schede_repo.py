"""Lo script che segna come «repo» le schede senza nessuna app da installare."""

import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import schede_repo as tool


def card(card_id, delivery="self-hosted", release="none", **extra):
    base = {"id": card_id, "name": card_id, "delivery": delivery, "repo": f"https://github.com/x/{card_id}"}
    if release == "empty":
        base["release"] = {"version": "1", "date": "2026-01-01", "source": "https://github.com/x/y/releases/tag/1", "packages": []}
    elif release == "package":
        base["release"] = {"version": "1", "date": "2026-01-01", "source": "https://github.com/x/y/releases/tag/1", "packages": [{"platform": "linux"}]}
    base.update(extra)
    return base


class Classify(unittest.TestCase):
    def test_a_server_with_a_read_release_and_zero_packages_is_a_clear_repo(self):
        self.assertEqual(tool.classify(card("a", release="empty"), set()), ("server_senza_pacchetto", True))

    def test_a_desktop_app_without_package_is_only_a_proposal(self):
        found = tool.classify(card("a", "desktop", release="empty"), set())
        self.assertEqual(found, ("app_senza_pacchetto", False))

    def test_no_release_data_is_only_a_proposal(self):
        self.assertEqual(tool.classify(card("a"), set()), ("rilascio_non_letto", False))

    def test_a_documented_system_stops_the_automatic_move(self):
        found = tool.classify(card("a", release="empty", platform_support={"linux": "https://x.org"}), set())
        self.assertFalse(found[1])

    def test_a_package_a_channel_or_a_proof_means_it_is_not_a_repo(self):
        self.assertIsNone(tool.classify(card("a", release="package"), set()))
        self.assertIsNone(tool.classify(card("a", release="empty", distribution=[{"platform": "linux"}]), set()))
        self.assertIsNone(tool.classify(card("a", release="empty"), {"a"}))
        self.assertIsNone(tool.classify(card("a", "repo", release="empty"), set()))


class Apply(unittest.TestCase):
    def test_apply_moves_only_the_clear_ones_and_a_second_run_changes_nothing(self):
        cards = [card("srv", release="empty"), card("gui", "desktop", release="empty"), card("unknown"), card("pkg", release="package")]
        self.assertEqual(tool.apply(cards, set()), ["srv"])
        self.assertEqual([c["delivery"] for c in cards], ["repo", "desktop", "self-hosted", "self-hosted"])
        self.assertEqual(tool.apply(cards, set()), [])

    def test_the_hand_list_puts_repo_on_after_delivery_and_never_touches_the_other_systems(self):
        cards = [card("certimate", release="package")]
        self.assertEqual(tool.apply(cards, {"certimate"}), ["certimate"])
        self.assertEqual(cards[0]["repo_on"], ["macos", "windows"])
        keys = list(cards[0])
        self.assertEqual(keys[keys.index("delivery") + 1], "repo_on")
        self.assertEqual(cards[0]["delivery"], "self-hosted")

    def test_check_fails_on_a_clear_card_not_moved_and_on_a_repo_card_with_a_proof(self):
        self.assertTrue(tool.problems([card("srv", release="empty")], set()))
        self.assertTrue(any("verifica" in line for line in tool.problems([card("srv", "repo")], {"srv"})))


class RealCatalog(unittest.TestCase):
    def test_the_catalog_has_no_clear_card_left_and_no_repo_card_with_a_proof(self):
        cards = json.loads(tool.CARDS.read_text(encoding="utf-8"))
        self.assertEqual(tool.problems(cards, tool.verified_ids()), [])

    def test_the_proofs_of_the_linux_services_are_still_in_the_signed_list(self):
        verified = json.loads(tool.VERIFIED.read_text(encoding="utf-8"))
        for card_id in ("certimate", "silverbullet", "linux-command-library", "textgen"):
            self.assertIn(card_id, verified["linux"]["x64"])

    def test_the_script_writes_the_file_the_way_the_catalog_is_written(self):
        text = tool.CARDS.read_text(encoding="utf-8")
        self.assertEqual(json.dumps(json.loads(text), indent=2, ensure_ascii=False) + "\n", text)


if __name__ == "__main__":
    unittest.main()
