"""The page generator must not stop on a card with `"release": null`."""

import json
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from catalogo_vista import stable_provider_options, without_null_release

CATALOG = Path(__file__).resolve().parents[2] / "crates/core/curated.json"


class NullReleaseTests(unittest.TestCase):
    def test_provider_case_variants_keep_the_same_order_and_attributes(self):
        opening = '<select data-filter="provider">'
        any_option = '<option value="">Any author</option>'
        lower = '<option value="nextcloud" selected data-sections="app">nextcloud</option>'
        upper = '<option value="Nextcloud" data-sections="app">Nextcloud</option>'
        first = opening + any_option + lower + upper + '</select>'
        second = opening + any_option + upper + lower + '</select>'
        stable = stable_provider_options(first)
        self.assertEqual(stable, stable_provider_options(second))
        self.assertIn(lower, stable)
        self.assertLess(stable.index(any_option), stable.index(upper))
        self.assertLess(stable.index(upper), stable.index(lower))

    def test_null_release_is_read_as_no_release(self):
        app = {"id": "videox-fun", "release": None}
        without_null_release([app])
        self.assertIsNone(app.get("release", {}).get("date"))

    def test_real_release_is_kept(self):
        app = {"id": "x", "release": {"date": "2026-11-27"}}
        without_null_release([app])
        self.assertEqual(app["release"]["date"], "2026-11-27")

    def test_catalog_has_no_null_release_left_for_the_design(self):
        apps = without_null_release(json.loads(CATALOG.read_text(encoding="utf-8")))
        self.assertTrue(all(app.get("release", {}).get("date", "") is not None for app in apps))


if __name__ == "__main__":
    unittest.main()
