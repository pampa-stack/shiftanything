"""The batch merge: what it accepts, what it refuses, and that a refusal writes nothing."""

import contextlib
import io
import json
import sys
import tempfile
import unittest
from datetime import date
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.path.insert(0, str(Path(__file__).resolve().parent))
from dipendenze_prove import richiede_jsonschema  # noqa: E402
import agente_schema as schema
import unisci_controlli_agente as merge

TODAY = "2026-11-28"
SRC = "https://example.org/docs"


def entry(kind="api", **extra):
    return {"kind": kind, "official": True, "source": SRC + "/" + kind, "verified_at": "2026-11-28", "auth": "key", **extra}


NONE = {"kind": "none", "source": SRC, "verified_at": "2026-11-28"}
MIGRATED = [{**entry("cli"), "auth": "unknown", "migrated": True}]


def catalog(count=6):
    apps = [{"id": f"app-{i}", "name": f"App {i}", "website": "https://app.example", "repo": "https://github.com/o/r", "category": "x", "agent": []} for i in range(count)]
    apps[5]["agent"] = MIGRATED
    return apps


@richiede_jsonschema
class MergeTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self.tmp.name)
        self.catalog = self.dir / "curated.json"
        self.catalog.write_text(schema.dump(catalog()), encoding="utf-8")
        self.addCleanup(self.tmp.cleanup)

    def lot(self, number, apps, name=None):
        (self.dir / (name or f"lotto-{number:02d}.json")).write_text(json.dumps({"lot": number, "apps": apps}), encoding="utf-8")

    def run_merge(self, *extra):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = merge.main(["--catalog", str(self.catalog), "--lots", str(self.dir), "--today", TODAY, *extra])
        return code, out.getvalue()

    def agents(self):
        return {a["id"]: a["agent"] for a in json.loads(self.catalog.read_text(encoding="utf-8"))}

    def refused(self, apps, expect, number=1):
        before = self.catalog.read_bytes()
        self.lot(number, apps)
        code, out = self.run_merge()
        self.assertEqual(code, 1, out)
        self.assertIn(expect, out)
        self.assertEqual(self.catalog.read_bytes(), before, "a refused run must not write")

    def test_a_good_lot_fills_unchecked_apps_and_changes_nothing_else(self):
        before = json.loads(self.catalog.read_text(encoding="utf-8"))
        self.lot(1, {"app-0": [entry("api"), entry("mcp")], "app-1": [NONE]})
        code, out = self.run_merge()
        self.assertEqual(code, 0, out)
        after = json.loads(self.catalog.read_text(encoding="utf-8"))
        self.assertEqual([schema.state(a["agent"]) for a in after], ["found", "none", "unchecked", "unchecked", "unchecked", "found"])
        self.assertEqual([{k: v for k, v in a.items() if k != "agent"} for a in before], [{k: v for k, v in a.items() if k != "agent"} for a in after])
        self.assertEqual(self.agents()["app-5"], MIGRATED)

    def test_check_writes_nothing_and_a_second_run_is_a_no_op(self):
        self.lot(1, {"app-0": [entry()]})
        before = self.catalog.read_bytes()
        self.assertEqual(self.run_merge("--check")[0], 0)
        self.assertEqual(self.catalog.read_bytes(), before)
        self.assertEqual(self.run_merge()[0], 0)
        merged = self.catalog.read_bytes()
        code, out = self.run_merge()
        self.assertEqual(code, 0, out)
        self.assertIn('"already_merged": 1', out)
        self.assertEqual(self.catalog.read_bytes(), merged)

    def test_an_entry_without_source_or_date_is_refused(self):
        for field in ("source", "verified_at"):
            with self.subTest(field=field):
                self.refused({"app-0": [{k: v for k, v in entry().items() if k != field}]}, f"'{field}' is a required property")
                (self.dir / "lotto-01.json").unlink()
        self.refused({"app-0": [{k: v for k, v in NONE.items() if k != "source"}]}, "REJECTED")
        self.refused({"app-0": [{**entry(), "source": None}]}, "REJECTED")
        self.refused({"app-0": [{**entry(), "verified_at": ""}]}, "REJECTED")

    def test_future_dates_and_non_https_sources_are_refused(self):
        self.refused({"app-0": [{**entry(), "verified_at": "2026-11-29"}]}, "after today")
        self.refused({"app-0": [{**entry(), "source": "http://example.org/a"}]}, "REJECTED")

    def test_a_lot_cannot_write_the_migration_markers_or_an_empty_list(self):
        self.refused({"app-0": [{**entry(), "auth": "unknown", "migrated": True}]}, "migration only")
        self.refused({"app-0": []}, "never []")

    def test_unknown_ids_and_already_migrated_apps_are_refused(self):
        self.refused({"nope": [entry()]}, "no such app")
        self.refused({"app-5": [entry()]}, "already found")

    def test_a_merged_app_cannot_be_changed_by_editing_its_lot(self):
        self.lot(1, {"app-0": [entry("api")]})
        self.assertEqual(self.run_merge()[0], 0)
        self.lot(1, {"app-0": [entry("cli")]})
        code, out = self.run_merge()
        self.assertEqual(code, 1)
        self.assertIn("already found", out)

    def test_an_app_in_two_lots_is_refused(self):
        self.lot(1, {"app-0": [entry()]})
        self.refused({"app-0": [entry("cli")]}, "also in lotto-01.json", number=2)

    def test_lot_size_and_file_name_are_checked(self):
        many = {f"app-{i}": [entry()] for i in range(51)}
        self.refused(many, "at most 50")
        (self.dir / "lotto-01.json").unlink()
        (self.dir / "lotto-03.json").write_text(json.dumps({"lot": 1, "apps": {"app-0": [entry()]}}), encoding="utf-8")
        code, out = self.run_merge()
        self.assertEqual(code, 1)
        self.assertIn("but the file is", out)

    def test_a_restrictive_licence_on_a_community_mcp_is_listed(self):
        community = entry("mcp", official=False, repo="https://github.com/someone/mcp", stars=10, license="AGPL-3.0")
        self.lot(1, {"app-0": [community]})
        code, out = self.run_merge()
        self.assertEqual(code, 0, out)
        self.assertIn("WARNING", out)

    def test_a_lot_without_apps_is_refused_by_next_lot_too(self):
        (self.dir / "lotto-01.json").write_text(json.dumps({"lot": 1}), encoding="utf-8")
        code, out = self.run_merge("--next-lot")
        self.assertEqual(code, 1)
        self.assertIn("REJECTED lotto-01.json", out)

    def test_a_catalog_not_in_its_canonical_format_is_not_rewritten(self):
        self.catalog.write_text(json.dumps(catalog()), encoding="utf-8")
        before = self.catalog.read_bytes()
        self.lot(1, {"app-0": [entry()]})
        code, out = self.run_merge()
        self.assertEqual(code, 1)
        self.assertIn("canonical", out)
        self.assertEqual(self.catalog.read_bytes(), before)

    def test_the_catalog_keeps_its_permissions(self):
        self.catalog.chmod(0o640)
        self.lot(1, {"app-0": [entry()]})
        self.assertEqual(self.run_merge()[0], 0)
        self.assertEqual(self.catalog.stat().st_mode & 0o777, 0o640)

    def test_next_lot_lists_unchecked_apps_not_already_in_a_lot(self):
        self.lot(1, {"app-0": [entry()]})
        code, out = self.run_merge("--next-lot")
        data = json.loads(out)
        self.assertEqual(data["lot"], 2)
        self.assertEqual(data["file"], "docs/agent-control/lotto-02.json")
        self.assertEqual([a["id"] for a in data["apps"]], ["app-1", "app-2", "app-3", "app-4"])
        self.assertEqual(set(data["apps"][0]), {"id", "name", "website", "repo"})


if __name__ == "__main__":
    unittest.main()
