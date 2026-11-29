"""Server di prova per le catture di SHIFTER (#21): serve il frontend Tauri di un albero git esportato e risponde ai comandi
`invoke` con i file di dati dello stesso albero e con tools/shifter.py (già provato uguale al Rust da tools/verify_shifter.py).
Uso: python3 server.py RADICE PORTA"""
import importlib.util
import json
import sys
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

ROOT = Path(sys.argv[1]).resolve()
FRONT = ROOT / "apps/shiftanything-tauri-proof/frontend"
spec = importlib.util.spec_from_file_location("shifter", ROOT / "tools/shifter.py")
shifter = importlib.util.module_from_spec(spec)
spec.loader.exec_module(shifter)
DATA = json.loads((ROOT / "crates/core/shifter.json").read_text())
APPS = json.loads((ROOT / "crates/core/curated.json").read_text())
SNAPSHOT = {"lifecycle_enabled": False, "platform": {"os": "Linux"}, "inventory": {"apps": [], "results": {}, "updated_at": 0},
            "release_assets": {}, "pending": None, "offer_open_after_install": False, "progress": {}, "favorites": [],
            "verified_installs": [], "install_checks_pending": [], "open_for_update": False, "quitting_for_update": False}


def invoke(cmd, args):
    if cmd == "catalog_snapshot":
        return APPS
    if cmd == "shifter_workspace":
        return {"dataset": DATA, "apps": [{"id": a["id"], "name": a["name"]} for a in APPS]}
    if cmd == "compare_shifter":
        comparison = args["comparison"]
        if comparison["mode"] == "profile":
            profile = next(p for p in DATA["profiles"] if p["id"] == comparison["profile_id"])
            return [row for row in shifter.compare(profile, APPS, args["selected"], args["required"]) if (row["coverage"] or 0) > 0]
        rows = shifter.manual_compare(DATA, APPS, comparison["app_ids"], args["selected"], args["required"])[0]
        return rows if comparison["app_ids"] else [row for row in rows if (row["coverage"] or 0) > 0]
    if cmd == "native_snapshot":
        return SNAPSHOT
    if cmd == "discovery_data":
        return {"intents": [], "work": {"kits": [], "rankings": [], "confirmed": {"checked_on": DATA["checked_on"], "rows": []}}}
    return None


class Handler(SimpleHTTPRequestHandler):
    def __init__(self, *a, **k):
        super().__init__(*a, directory=str(FRONT), **k)

    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        try:
            out = {"ok": invoke(body["cmd"], body.get("args") or {})}
        except Exception as error:  # noqa: BLE001
            out = {"error": str(error)}
        raw = json.dumps(out).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(raw)))
        self.end_headers()
        self.wfile.write(raw)

    def log_message(self, *a):
        pass


ThreadingHTTPServer(("127.0.0.1", int(sys.argv[2])), Handler).serve_forever()
