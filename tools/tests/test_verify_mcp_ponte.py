"""The action-bridge check must survive a stalled server call (#94).

On a busy disk the server's fsync of request.json took 18 s; the next call then met a snapshot older than the server's 10 s
limit and answered `launcher_unavailable_or_stale`. The tests run the real server over stdio with the first call of some
disk operations (fsync of request.json, replace of client.json) held for 11 s. They need the `mcp` package (pinned in tools/verify_mcp.py), which only the venv of the `verifica-mcp` step has:
elsewhere they are skipped, and they run with `uv run --with mcp==1.30.0 python -m unittest discover -s tools/tests -p test_verify_mcp_ponte.py`.
"""

import asyncio
import json
import sys
import tempfile
import time
import unittest
from pathlib import Path

TOOLS = Path(__file__).resolve().parents[1]
ROOT = TOOLS.parent
sys.path.insert(0, str(TOOLS))

try:
    from mcp import ClientSession, StdioServerParameters
    from mcp.client.stdio import stdio_client
except ImportError:  # the image of the checks has no mcp outside the venv of verifica-mcp
    ClientSession = None

# Runs mcp_catalogo.py as the server does, with the first call of the named os functions held back: a disk that answers late.
STALLED_SERVER = """
import os, runpy, sys, time
stall, held_names, server = float(sys.argv[1]), sys.argv[2].split(","), sys.argv[3]
sys.argv = [server, *sys.argv[4:]]
sys.path.insert(0, os.path.dirname(server))
def hold(name):
    real, done = getattr(os, name), []
    def late(*args, **kwargs):
        if not done:
            done.append(1)
            time.sleep(stall)
        return real(*args, **kwargs)
    setattr(os, name, late)
for name in held_names:
    hold(name)
runpy.run_path(server, run_name="__main__")
"""
STALL_SECONDS = 11  # one second over the server's 10 s limit for a snapshot


def stalled_params(script: Path, held: str):
    server = TOOLS / "mcp_catalogo.py"
    return StdioServerParameters(command=sys.executable, args=[
        str(script), str(STALL_SECONDS), held, str(server), "--automation-read-root", str(ROOT), "--automation-write-root", str(ROOT)])


@unittest.skipIf(ClientSession is None, "needs the mcp package (see the docstring)")
class StalledServerCall(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.script = Path(folder.name) / "serve.py"
        self.script.write_text(STALLED_SERVER)

    def test_bridge_checks_pass_when_a_call_stalls(self):
        """fsync stalls inside a call (the failure seen on VPS2); replace stalls between the stamp and the server's read."""
        import verify_mcp
        asyncio.run(verify_mcp.bridge_checks(ROOT, stalled_params(self.script, "fsync,replace")))

    def test_a_stall_leaves_an_unrefreshed_snapshot_stale(self):
        """The premise of the test above: if the server's limit changed, that test would pass for no reason."""
        async def scenario():
            with tempfile.TemporaryDirectory(prefix=".mcp-proof-", dir=ROOT) as folder:
                def publish():
                    state = dict(updated_at=int(time.time()), apps=[dict(
                        id="handy", detected=True, installed=True, compatible=True, installable=True, update_available=True, job=None)], results={})
                    (Path(folder) / "snapshot.json").write_text(json.dumps(state))
                params = stalled_params(self.script, "fsync")
                params.args += ["--bridge-root", folder]
                async with stdio_client(params) as (reader, writer):
                    async with ClientSession(reader, writer) as session:
                        await session.initialize()
                        publish()  # after the start: a slow start must not age the snapshot
                        queued = (await session.call_tool("request_action", dict(operation="update", app_ids=["handy"]))).structuredContent
                        self.assertIn("request_id", queued)  # this call is the one held in fsync
                        (Path(folder) / "request.json").unlink()
                        late = (await session.call_tool("request_action", dict(operation="update", app_ids=["handy"]))).structuredContent
                        self.assertEqual(late["error"], "launcher_unavailable_or_stale")
                        publish()
                        fresh = (await session.call_tool("request_action", dict(operation="update", app_ids=["handy"]))).structuredContent
                        self.assertIn("request_id", fresh)
        asyncio.run(scenario())


@unittest.skipIf(ClientSession is None, "needs the mcp package (see the docstring)")
class LauncherUpdateReachesAgents(unittest.TestCase):
    """A failed check of the launcher's own update is in `get_inventory`, apart from one that found nothing (#91)."""

    def inventory(self, **extra):
        async def scenario():
            with tempfile.TemporaryDirectory(prefix=".mcp-proof-", dir=ROOT) as folder:
                state = dict(updated_at=int(time.time()), apps=[], results={}, **extra)
                (Path(folder) / "snapshot.json").write_text(json.dumps(state))
                params = StdioServerParameters(command=sys.executable, args=[
                    str(TOOLS / "mcp_catalogo.py"), "--automation-read-root", str(ROOT), "--automation-write-root", str(ROOT), "--bridge-root", folder])
                async with stdio_client(params) as (reader, writer):
                    async with ClientSession(reader, writer) as session:
                        await session.initialize()
                        return (await session.call_tool("get_inventory", {})).structuredContent
        return asyncio.run(scenario())

    def test_a_failed_check_and_one_that_found_nothing_are_both_readable_and_differ(self):
        failed = self.inventory(launcher_update=dict(current="0.22.0", status="error", error="check_failed",
                                                     last_check=dict(outcome="failed", reason="network", at=int(time.time()))))
        worked = self.inventory(launcher_update=dict(current="0.22.0", status="idle", last_check=dict(outcome="up_to_date", at=int(time.time()))))
        self.assertEqual(failed["launcher_update"]["last_check"]["outcome"], "failed")
        self.assertEqual(failed["launcher_update"]["last_check"]["reason"], "network")
        self.assertEqual(worked["launcher_update"]["last_check"]["outcome"], "up_to_date")
        self.assertNotIn("reason", worked["launcher_update"]["last_check"])

    def test_a_snapshot_from_a_launcher_that_does_not_report_it_still_reads(self):
        old = self.inventory()
        self.assertNotIn("launcher_update", old)
        self.assertNotIn("error", old)
        self.assertEqual(old["apps"], [])


if __name__ == "__main__":
    unittest.main()
