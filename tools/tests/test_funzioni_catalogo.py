"""I tre file di SHIFTER, Kit e Trova app nascono dal catalogo: regole, ordine, fase del Kit, ricostruzione dai vecchi file."""

import copy
import json
import sys
import tempfile
import unittest
import unittest.mock
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import isola_git  # noqa: E402,F401  (git isolato dalla configurazione dell'utente, #144)
import funzioni_catalogo as fc

T = lambda text: {"it": text, "en": text}
SOURCE = "https://example.org/doc"


def card(app_id, alternatives=(), agent=None):
    return {"id": app_id, "name": app_id.title(), "alternatives": list(alternatives), "agent": agent or [{"kind": "none"}], "release": {"version": "1"}}


def evidence(state):
    return {"state": state, "source": SOURCE, "note": T(state)}


# Un prodotto a una funzione («draw»), uno a due funzioni («doc»: edit, export) e una fase del Kit per ciascuno.
OLD = {
    "shifter": {"schema_version": 1, "checked_on": "2026-11-28", "suggested_software": ["Slack"], "profiles": [
        {"id": "paint", "name": "Paint Pro", "aliases": ["PP"], "features": [{"id": "draw", "name": T("Draw"), "source": SOURCE}],
         "candidates": [{"app_id": "alfa", "evidence": {"draw": evidence("supported")}}, {"app_id": "beta", "evidence": {"draw": evidence("partial")}}]},
        {"id": "doc", "name": "Doc Suite", "aliases": [], "features": [{"id": "edit", "name": T("Edit"), "source": SOURCE}, {"id": "export", "name": T("Export"), "source": SOURCE}],
         "candidates": [{"app_id": "beta", "evidence": {"export": evidence("supported")}}, {"app_id": "gamma", "evidence": {"edit": evidence("supported")}}]},
    ]},
    "kits": {"checked_on": "2026-11-28", "kits": [{"id": "k", "name": T("Kit"), "description": T("d"), "steps": [
        {"id": "s1", "name": T("Draw"), "paid": ["Paint Pro"], "options": [
            {"app": "beta", "use": T("b"), "source": SOURCE}, {"app": "alfa", "use": T("a"), "source": SOURCE}]},
        {"id": "s2", "name": T("Edit"), "paid": ["Doc Suite"], "options": [
            {"app": "beta", "use": T("b2"), "source": SOURCE}, {"app": "gamma", "use": T("g"), "source": SOURCE}]},
    ]}], "rankings": []},
    "find": {"schema_version": 1, "intents": [
        {"id": "q1", "example": T("x"), "match": [["x"]], "apps": [{"id": "gamma", "reason": T("r"), "source": SOURCE}, {"id": "alfa", "reason": T("r2"), "source": SOURCE}]}]},
}
CARDS = [card("alfa", ["Paint Pro"]), card("beta"), card("gamma", ["Doc Suite", "Unknown Tool"]), card("delta", ["pp"])]


class Workspace:
    def __enter__(self):
        self.dir = tempfile.TemporaryDirectory()
        root = Path(self.dir.name)
        self.catalog, self.defs, self.old = root / "curated.json", root / "funzioni.json", root / "old"
        self.old.mkdir()
        self.catalog.write_text(fc.dump(copy.deepcopy(CARDS)))
        for key, name in fc.OUTPUTS.items():
            (self.old / name).write_text(fc.dump(OLD[key]))
        return self

    def __exit__(self, *exc):
        self.dir.cleanup()

    def run(self, *command):
        argv = ["--catalog", str(self.catalog), "--defs", str(self.defs), "--out-dir", str(self.dir.name), *command]
        return fc.main(argv)


class FunzioniTests(unittest.TestCase):
    def setUp(self):
        patch = unittest.mock.patch.dict(fc.PHASES, {("k", "s2", "doc"): ["edit"]})
        patch.start()
        self.addCleanup(patch.stop)

    def migrated(self):
        workspace = Workspace().__enter__()
        self.addCleanup(workspace.__exit__)
        self.assertEqual(workspace.run("migra", "--from-dir", str(workspace.old)), 0)
        return workspace

    def test_generating_from_the_catalog_gives_back_the_old_files_except_the_declared_rule(self):
        workspace = self.migrated()
        generated = fc.genera(fc.read(workspace.catalog), fc.read(workspace.defs))
        self.assertEqual(generated["find"], OLD["find"])
        old_options = OLD["kits"]["kits"][0]["steps"][0]["options"]
        # beta was listed first but is only «partial» on the stage: out of the Kit, the others keep their text and order
        self.assertEqual(generated["kits"]["kits"][0]["steps"][0]["options"], [o for o in old_options if o["app"] != "beta"])
        pairs = {(p["id"], c["app_id"]) for p in generated["shifter"]["profiles"] for c in p["candidates"]}
        old = {(p["id"], c["app_id"]) for p in OLD["shifter"]["profiles"] for c in p["candidates"]}
        self.assertEqual(pairs - old, {("paint", "delta")})  # delta names «PP», an alias of Paint Pro, and has no evidence yet
        self.assertEqual(old - pairs, set())
        delta = next(c for p in generated["shifter"]["profiles"] for c in p["candidates"] if c["app_id"] == "delta")
        self.assertEqual(delta["evidence"], {})

    def test_migration_never_touches_other_fields_and_is_repeatable(self):
        workspace = self.migrated()
        first = workspace.catalog.read_text()
        cards = json.loads(first)
        for before, after in zip(CARDS, cards):
            self.assertEqual({k: v for k, v in after.items() if k != "functions"}, before)
            self.assertEqual(list(after).index("functions"), list(after).index("agent") + 1)
        workspace.catalog.write_text(fc.dump(copy.deepcopy(CARDS)))
        workspace.run("migra", "--from-dir", str(workspace.old), "--force")
        self.assertEqual(workspace.catalog.read_text(), first)

    def test_verifica_fails_when_a_generated_file_drifts_from_the_catalog(self):
        workspace = self.migrated()
        self.assertEqual(workspace.run("genera"), 0)
        self.assertEqual(workspace.run("verifica"), 0)
        path = Path(workspace.dir.name) / "trova-app.json"
        data = json.loads(path.read_text())
        data["intents"][0]["apps"].pop()
        path.write_text(fc.dump(data))
        self.assertEqual(workspace.run("verifica"), 1)

    def test_an_app_is_in_a_kit_stage_only_when_a_stage_feature_is_supported(self):
        workspace = self.migrated()
        generated = fc.genera(fc.read(workspace.catalog), fc.read(workspace.defs))
        stages = {step["id"]: [option["app"] for option in step["options"]] for step in generated["kits"]["kits"][0]["steps"]}
        # beta is only «partial» on Draw: out of s1 (its label stays on the card); on Doc Suite it is supported for Export, not Edit.
        self.assertEqual(stages["s1"], ["alfa"])
        defs = fc.read(workspace.defs)
        defs["kits"]["kits"][0]["steps"][1]["phase"] = {"doc": ["export"]}
        self.assertEqual(
            [o["app"] for o in fc.genera(fc.read(workspace.catalog), defs)["kits"]["kits"][0]["steps"][1]["options"]], ["beta"])
        beta = next(c for c in fc.read(workspace.catalog) if c["id"] == "beta")
        self.assertEqual({entry["step"] for entry in beta["functions"]["kit"]}, {"s1", "s2"})

    def test_a_stage_for_a_product_with_several_features_must_say_which_ones(self):
        workspace = self.migrated()
        defs = fc.read(workspace.defs)
        del defs["kits"]["kits"][0]["steps"][1]["phase"]
        with self.assertRaises(ValueError):
            fc.genera(fc.read(workspace.catalog), defs)

    def test_products_without_a_profile_are_listed_with_the_apps_that_name_them(self):
        import contextlib
        import io
        workspace = self.migrated()
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            self.assertEqual(workspace.run("senza-profilo"), 0)
        report = json.loads(out.getvalue())
        self.assertEqual(report["prodotti"], [{"product": "Unknown Tool", "apps": ["gamma"]}])
        self.assertEqual((report["apps_con_alternative"], report["apps_solo_prodotti_senza_profilo"]), (3, 0))

    def test_migra_refuses_to_overwrite_what_the_catalog_already_has(self):
        workspace = self.migrated()
        catalog = fc.read(workspace.catalog)
        catalog[0]["functions"]["find"].append({"intent": "q1", "rank": 9, "reason": T("x"), "source": SOURCE})  # a later edit
        workspace.catalog.write_text(fc.dump(catalog))
        before = workspace.catalog.read_text()
        self.assertEqual(workspace.run("migra", "--from-dir", str(workspace.old)), 2)
        self.assertEqual(workspace.catalog.read_text(), before)
        # cards without functions but definitions already there: refused too
        workspace.catalog.write_text(fc.dump(copy.deepcopy(CARDS)))
        self.assertTrue(workspace.defs.exists())
        self.assertEqual(workspace.run("migra", "--from-dir", str(workspace.old)), 2)
        self.assertEqual(json.loads(workspace.catalog.read_text()), CARDS)

    def test_assorbi_copies_new_evidence_into_the_cards_and_genera_shows_it(self):
        workspace = self.migrated()
        snapshot = copy.deepcopy(OLD["shifter"])
        snapshot["profiles"][0]["candidates"].append({"app_id": "delta", "evidence": {"draw": evidence("supported")}})
        snapshot["profiles"][0]["candidates"][1]["evidence"] = {"draw": evidence("supported")}  # beta: partial -> supported
        path = Path(workspace.dir.name) / "snapshot-shifter.json"
        path.write_text(fc.dump(snapshot))
        self.assertEqual(workspace.run("assorbi", str(path)), 0)
        generated = fc.genera(fc.read(workspace.catalog), fc.read(workspace.defs))
        paint = generated["shifter"]["profiles"][0]["candidates"]
        self.assertEqual({c["app_id"]: c["evidence"].get("draw", {}).get("state") for c in paint}, {"alfa": "supported", "beta": "supported", "delta": "supported"})
        self.assertEqual([o["app"] for o in generated["kits"]["kits"][0]["steps"][0]["options"]], ["beta", "alfa"])  # beta is confirmed on the stage now
        # a shorter snapshot never removes what the card already has
        short = copy.deepcopy(OLD["shifter"])
        for profile in short["profiles"]:
            for candidate in profile["candidates"]:
                candidate["evidence"] = {}
        path.write_text(fc.dump(short))
        before = workspace.catalog.read_text()
        self.assertEqual(workspace.run("assorbi", str(path)), 0)
        self.assertEqual(workspace.catalog.read_text(), before)
        # a malformed evidence is refused
        broken = copy.deepcopy(OLD["shifter"])
        broken["profiles"][0]["candidates"][0]["evidence"]["draw"]["source"] = "http://example.org"
        path.write_text(fc.dump(broken))
        with self.assertRaises(ValueError):
            workspace.run("assorbi", str(path))
        snapshot["profiles"][0]["candidates"].append({"app_id": "nobody", "evidence": {}})
        path.write_text(fc.dump(snapshot))
        path.write_text(fc.dump(snapshot))
        with self.assertRaises(ValueError):
            workspace.run("assorbi", str(path))

    def test_the_real_catalog_matches_its_generated_files_and_every_card_has_functions(self):
        self.assertEqual(fc.main(["verifica"]), 0)
        for item in fc.read(fc.CATALOG):
            self.assertEqual(set(item["functions"]), {"compare", "kit", "find"}, item["id"])

    def test_every_multi_feature_product_in_the_real_kits_has_its_stage_features(self):
        defs = fc.read(fc.DEFS)
        rules = fc.Rules(fc.read(fc.CATALOG), defs)
        for kit in defs["kits"]["kits"]:
            for step in kit["steps"]:
                for paid in step["paid"]:
                    self.assertTrue(rules.phase_features(step, rules.profile_of(paid)), f"{kit['id']}/{step['id']}")


if __name__ == "__main__":
    unittest.main()
