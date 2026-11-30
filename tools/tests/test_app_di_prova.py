"""The tests' example app (#172, `catalog::EXAMPLE_APP`, id `examplecraft`) is in no source the MCP
server, `search_apps` or the generated pages read. The Rust side keeps it out of every list; this
reads the real server code.

`mcp` and `pydantic` are not installed in the `test-python` step of the PR checks, so the server
module is imported with stand-ins for just those two packages: `FastMCP.tool` hands the function
back as it is, so `search_apps` and `get_app` below are the real ones.
"""

import importlib
import json
import sys
import types
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

EXAMPLE_ID = "examplecraft"
EXAMPLE_NAME = "ExampleCraft"


def import_server():
    class FastMCP:
        def __init__(self, *args, **kwargs):
            pass

        def tool(self, *args, **kwargs):
            return lambda function: function

        def run(self, *args, **kwargs):
            raise AssertionError("the tests never start the server")

    fakes = {
        "mcp": types.ModuleType("mcp"),
        "mcp.server": types.ModuleType("mcp.server"),
        "mcp.server.fastmcp": types.ModuleType("mcp.server.fastmcp"),
        "mcp.types": types.ModuleType("mcp.types"),
        "pydantic": types.ModuleType("pydantic"),
    }
    fakes["mcp.server.fastmcp"].FastMCP = FastMCP
    fakes["mcp.types"].ToolAnnotations = lambda **kwargs: kwargs
    fakes["pydantic"].Field = lambda *args, **kwargs: None
    saved = {name: sys.modules.get(name) for name in [*fakes, "mcp_catalogo"]}
    try:
        sys.modules.update(fakes)
        sys.modules.pop("mcp_catalogo", None)
        return importlib.import_module("mcp_catalogo")
    finally:
        for name, module in saved.items():
            if module is None:
                sys.modules.pop(name, None)
            else:
                sys.modules[name] = module


class ExampleAppIsHiddenTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.server = import_server()

    def test_the_server_reads_the_signed_cards_file(self):
        self.assertEqual(self.server.CATALOG_PATH.resolve(), (ROOT / "crates/core/curated.json").resolve())

    def test_search_apps_never_finds_it_on_any_page(self):
        for query in (EXAMPLE_NAME, EXAMPLE_ID):
            found = self.server.search_apps(query=query, limit=30)
            self.assertEqual(found["total"], 0, query)
            self.assertEqual(found["apps"], [], query)
        # Every page of the whole catalog: none of the cards is the example app.
        offset, seen = 0, 0
        while offset is not None:
            page = self.server.search_apps(limit=30, offset=offset)
            ids = [app["id"] for app in page["apps"]]
            self.assertNotIn(EXAMPLE_ID, ids)
            seen += len(ids)
            offset = page["next_offset"]
        self.assertEqual(seen, page["total"])
        self.assertGreater(seen, 0, "the catalog was read")

    def test_get_app_refuses_it(self):
        self.assertEqual(self.server.get_app(EXAMPLE_ID), {"error": "unknown_app", "app_id": EXAMPLE_ID})

    def test_the_catalog_filters_do_not_count_it(self):
        cards = json.loads(self.server.CATALOG_PATH.read_text(encoding="utf-8"))
        self.assertEqual(self.server.catalog_filters()["total"], len(cards))
        self.assertTrue(all(card["id"] != EXAMPLE_ID for card in cards))


if __name__ == "__main__":
    unittest.main()
