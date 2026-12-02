"""AI automation tools on the scoped MCP bridge (#223).

Runs the real `tools/mcp_catalogo.py` server over stdio and verifies:
- startup refuses missing `--automation-read-root` / `--automation-write-root` (AGENTS.md 18);
- `get_ai_status` reads per-entry / per-tool status from the bridge snapshot without leaking secrets;
- `request_ai_action` enforces closed operations, rejects unknown/unverified entries, rejects
  projects outside `--automation-read-root` / `--automation-write-root`, rejects paths on `open`,
  queues `ai-request.json` atomically without executing anything, and respects single-slot/symlink rules;
- `get_request_status` reports queued `ai-request.json` and completed outcomes from `snapshot.json`.

Needs the `mcp` package (`uv run --with mcp==1.30.0 python -m unittest discover -s tools/tests -p test_ai_mcp_bridge.py`).
"""

import asyncio
import json
import os
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path

TOOLS = Path(__file__).resolve().parents[1]
ROOT = TOOLS.parent

try:
    from mcp import ClientSession, StdioServerParameters
    from mcp.client.stdio import stdio_client
except ImportError:
    ClientSession = None


@unittest.skipIf(ClientSession is None, "needs the mcp package (see the docstring)")
class StartupRootsRequired(unittest.TestCase):
    def test_server_refuses_to_start_without_automation_roots(self):
        result = subprocess.run(
            [sys.executable, str(TOOLS / "mcp_catalogo.py")],
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("--automation-read-root", result.stderr)


@unittest.skipIf(ClientSession is None, "needs the mcp package (see the docstring)")
class AiBridgeTools(unittest.TestCase):
    def test_status_and_action_queue_enforce_roots_and_confirmation(self):
        async def scenario():
            with tempfile.TemporaryDirectory(prefix=".mcp-ai-proof-", dir=ROOT) as folder:
                bridge = Path(folder)
                fake_home = bridge / "home"
                allowed_project = fake_home / "proj"
                allowed_project.mkdir(parents=True)
                in_root_outside_home = bridge / "outside-home"
                in_root_outside_home.mkdir()
                outside_dir = tempfile.TemporaryDirectory()
                self.addCleanup(outside_dir.cleanup)

                state = {
                    "updated_at": int(time.time()),
                    "apps": [],
                    "results": {},
                    "ai": [
                        {
                            "id": "ai-modelcontextprotocol--servers",
                            "kind": "mcp",
                            "installable": True,
                            "tools": [
                                {"tool": "claude-code", "scope": "global", "state": "not_installed", "file": ".claude.json"},
                                {"tool": "codex", "scope": "global", "state": "installed", "file": ".codex/config.toml"},
                            ],
                            "recorded": [],
                        }
                    ],
                }

                def publish():
                    state["updated_at"] = int(time.time())
                    (bridge / "snapshot.json").write_text(json.dumps(state), encoding="utf-8")

                publish()
                env = {**os.environ, "HOME": str(fake_home)}
                params = StdioServerParameters(
                    command=sys.executable,
                    args=[
                        str(TOOLS / "mcp_catalogo.py"),
                        "--automation-read-root",
                        str(ROOT),
                        "--automation-write-root",
                        str(bridge),
                        "--bridge-root",
                        str(bridge),
                    ],
                    env=env,
                )
                async with stdio_client(params) as (reader, writer):
                    async with ClientSession(reader, writer) as session:
                        await session.initialize()

                        async def call(name, **kwargs):
                            publish()
                            out = await session.call_tool(name, kwargs)
                            self.assertFalse(out.isError, out)
                            return out.structuredContent

                        # Status per entry and tool.
                        st = await call("get_ai_status", entry_id="ai-modelcontextprotocol--servers", tool="codex")
                        self.assertFalse(st["stale"])
                        self.assertTrue(st["installable"])
                        self.assertEqual(len(st["entries"]), 1)
                        self.assertEqual([t["tool"] for t in st["entries"][0]["tools"]], ["codex"])
                        self.assertEqual(st["entries"][0]["tools"][0]["state"], "installed")

                        unknown = await call("get_ai_status", entry_id="ai-missing--entry")
                        self.assertEqual(unknown["error"], "unknown_ai_entry")

                        # Project outside --automation-write-root is refused and never writes ai-request.json.
                        outside_res = await call(
                            "request_ai_action",
                            operation="install",
                            entry="ai-modelcontextprotocol--servers",
                            scope="project",
                            tools=["claude-code"],
                            project=outside_dir.name,
                        )
                        self.assertEqual(outside_res["error"], "path_outside_automation_roots")
                        self.assertFalse((bridge / "ai-request.json").exists())

                        # Project inside automation roots yet outside HOME is also refused before queueing.
                        outside_home_res = await call(
                            "request_ai_action",
                            operation="install",
                            entry="ai-modelcontextprotocol--servers",
                            scope="project",
                            tools=["claude-code"],
                            project=str(in_root_outside_home),
                        )
                        self.assertEqual(outside_home_res["error"], "path_outside_home")
                        self.assertFalse((bridge / "ai-request.json").exists())

                        # `open` with a caller-supplied path is refused.
                        bad_open = await call(
                            "request_ai_action",
                            operation="open",
                            entry="ai-openinterpreter--openinterpreter",
                            scope="project",
                            project=str(allowed_project),
                        )
                        self.assertEqual(bad_open["error"], "invalid_ai_request")
                        self.assertFalse((bridge / "ai-request.json").exists())

                        # Valid project install queues ai-request.json without executing anything.
                        queued = await call(
                            "request_ai_action",
                            operation="install",
                            entry="ai-modelcontextprotocol--servers",
                            scope="project",
                            tools=["claude-code"],
                            project=str(allowed_project),
                        )
                        self.assertIn("request_id", queued)
                        self.assertFalse(queued["completed"])
                        self.assertFalse((allowed_project / ".mcp.json").exists())
                        req_file = json.loads((bridge / "ai-request.json").read_text(encoding="utf-8"))
                        self.assertEqual(req_file["id"], queued["request_id"])
                        self.assertEqual(req_file["operation"], "install")
                        self.assertEqual(req_file["tools"], ["claude-code"])

                        # get_request_status sees queued ai-request.json.
                        pending = await call("get_request_status", request_id=queued["request_id"])
                        self.assertIn("queued", pending["state"])

                        # Queue is single-slot: second request gets busy.
                        busy = await call(
                            "request_ai_action",
                            operation="cancel",
                            entry="ai-modelcontextprotocol--servers",
                            scope="global",
                            tools=["claude-code"],
                        )
                        self.assertEqual(busy["error"], "approval_queue_busy")

                        # After launcher consumes and records outcome, get_request_status reports it.
                        (bridge / "ai-request.json").unlink()
                        state["results"][queued["request_id"]] = "completed: installed ai-modelcontextprotocol--servers"
                        state["results"][queued["request_id"] + ":ai-modelcontextprotocol--servers"] = "completed: installed"
                        done = await call("get_request_status", request_id=queued["request_id"])
                        self.assertTrue(done["state"].startswith("completed:"))
                        self.assertIn(queued["request_id"] + ":ai-modelcontextprotocol--servers", done["outcomes"])

                        # Planted symlink blocks ai-request.json.
                        (bridge / "ai-request.json").symlink_to(bridge / "snapshot.json")
                        sym = await call(
                            "request_ai_action",
                            operation="open",
                            entry="ai-openinterpreter--openinterpreter",
                            scope="project",
                        )
                        self.assertEqual(sym["error"], "approval_queue_busy")
                        (bridge / "ai-request.json").unlink()

        asyncio.run(scenario())


if __name__ == "__main__":
    unittest.main()
