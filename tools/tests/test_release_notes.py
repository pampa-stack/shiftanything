"""The release notes count every published platform, Windows included."""

import contextlib
import importlib.util
import io
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import isola_git  # noqa: E402,F401  (git isolato dalla configurazione dell'utente, #144)

SCRIPT = Path(__file__).resolve().parents[2] / "packaging" / "release-notes.py"
TAURI = "apps/shiftanything-tauri-proof"


def load_script():
    spec = importlib.util.spec_from_file_location("release_notes", SCRIPT)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def commit(root, version, windows):
    ids = [f"app-{n}" for n in range(30)]
    files = {
        "crates/core/curated.json": [{"id": app} for app in ids],
        f"{TAURI}/verified-platforms.json": {
            "macos": {"arm64": ids[:2]},
            "linux": {"x64": ids[:2]},
            "windows": {"x64": ids[:windows]},
        },
        f"{TAURI}/tauri.conf.json": {"version": version},
    }
    for name, data in files.items():
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(data), encoding="utf-8")
    git = ["git", "-C", str(root), "-c", "user.name=t", "-c", "user.email=t@example.invalid"]
    subprocess.run([*git, "add", "-A"], check=True)
    subprocess.run([*git, "commit", "-qm", version], check=True)
    return subprocess.check_output([*git, "rev-parse", "HEAD"], text=True).strip()


class ReleaseNotesTests(unittest.TestCase):
    def test_windows_verifications_reach_the_release_target(self):
        notes = load_script()
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            subprocess.run(["git", "init", "-q", str(root)], check=True)
            previous = commit(root, "0.1.0", windows=2)
            current = commit(root, "0.2.0", windows=2 + notes.MIN_NEW_VERIFICATIONS)
            out = io.StringIO()
            argv = ["release-notes.py", current, "--previous", previous]
            with patch.object(notes, "ROOT", root), patch("sys.argv", argv), \
                    contextlib.redirect_stdout(out), contextlib.redirect_stderr(io.StringIO()):
                try:
                    notes.main()
                except SystemExit as exit_:
                    self.fail(f"release-notes.py stopped: exit {exit_.code}")
        self.assertIn(f"**Windows x64** — {2 + notes.MIN_NEW_VERIFICATIONS} app", out.getvalue())


if __name__ == "__main__":
    unittest.main()
