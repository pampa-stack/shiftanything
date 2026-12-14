"""The release notes count every published platform, Windows included."""

import contextlib
import importlib.util
import io
import json
import subprocess
import sys
import tempfile
import unittest
from datetime import date, timedelta
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import isola_git  # noqa: E402,F401  (git isolato dalla configurazione dell'utente, #144)

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import catalogo_remoto  # noqa: E402
import catalogo_repo  # noqa: E402,F401  (il rilascio lo importa dalla cartella tools)

SCRIPT = Path(__file__).resolve().parents[2] / "packaging" / "release-notes.py"
TAURI = "apps/shiftanything-tauri-proof"


def load_script():
    spec = importlib.util.spec_from_file_location("release_notes", SCRIPT)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def edition_of(cards, verified, stale=False, auto=None):
    """The catalog edition the release script wants (#344): the one `catalogo_remoto.py release` writes for these lists, or an older one."""
    base = {"sequence": 1, "date": "2026-12-01"}
    base["content_sha256"] = catalogo_remoto.content_digest({} if stale else verified)
    base["file_sha256"] = __import__("hashlib").sha256(catalogo_remoto.render(base, {} if stale else verified)).hexdigest()
    views = [catalogo_remoto.card_view(card) for card in cards]
    base["v2"] = {"sequence": 2026120101, "date": "2026-12-01", "content_sha256": catalogo_remoto.content_digest_v2({} if stale else verified, views, auto or {})}
    return base


def commit(root, version, windows, stale_edition=False, proven=None, auto=None, consent=None, repo_lines=None, installable=None, installable_head=None, raw_installable=None):
    """`repo_lines`: righe di `data/repo/repo-verificati.jsonl`, il file da cui nasce il feed Repo pubblicato;
    `proven`: sistema → {id: versione provata} al posto di quella uguale alla scheda (v1.0) per ogni app verificata (#385);
    `False` lascia `verified-versions.json` fuori dal commit; `installable`: sistema → app di `frontend/installabili.json` (#674),
    di base tante quante le verificate di quel sistema; `False` lascia il file fuori dal commit; `installable_head`: campi `format` e `date`
    al posto di quelli buoni (#677); `raw_installable`: il testo del file, anche rotto."""
    ids = [f"app-{n}" for n in range(30)]
    cards = [{"id": app, "release": {"version": "v1.0"}} for app in ids]
    verified = {
        "macos": {"arm64": ids[:2]},
        "linux": {"x64": ids[:2]},
        "windows": {"x64": ids[:windows]},
    }
    versions = {s: {a: {i: "1.0" for i in listed} for a, listed in archs.items()} for s, archs in verified.items()}
    for system, rows in (proven or {}).items():
        versions[system]["arm64" if system == "macos" else "x64"].update(rows)
    files = {
        "crates/core/curated.json": cards,
        f"{TAURI}/verified-platforms.json": verified,
        f"{TAURI}/catalog-edition.json": edition_of(cards, verified, stale_edition, auto),
        f"{TAURI}/tauri.conf.json": {"version": version},
    }
    if proven is not False:
        files[f"{TAURI}/verified-versions.json"] = versions
    if installable is not False:
        files[f"{TAURI}/frontend/installabili.json"] = {"date": (date.today() - timedelta(days=1)).isoformat(), "format": "shift-installabili-v1",
                                                         **(installable_head or {}), "systems": installable or {
            "macos": ids[:2], "linux": ids[:2], "windows": ids[:windows]}}
    if auto is not None:
        files[f"{TAURI}/auto-checked-platforms.json"] = auto
    for name, data in files.items():
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(raw_installable if raw_installable is not None and name.endswith("installabili.json") else json.dumps(data), encoding="utf-8")
    if repo_lines is not None:
        path = root / "data/repo/repo-verificati.jsonl"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("".join(json.dumps(line) + "\n" for line in repo_lines), encoding="utf-8")
    if consent is not None:
        path = root / "crates/core/src/mac_consent.rs"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(consent, encoding="utf-8")
    git = ["git", "-C", str(root), "-c", "user.name=t", "-c", "user.email=t@example.invalid"]
    subprocess.run([*git, "add", "-A"], check=True)
    subprocess.run([*git, "commit", "-qm", version], check=True)
    return subprocess.check_output([*git, "rev-parse", "HEAD"], text=True).strip()


class ReleaseNotesTests(unittest.TestCase):
    def test_previous_release_does_not_require_new_verifications(self):
        notes = load_script()
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            subprocess.run(["git", "init", "-q", str(root)], check=True)
            previous = commit(root, "0.1.0", windows=2)
            current = commit(root, "0.2.0", windows=2)
            out = io.StringIO()
            argv = ["release-notes.py", current, "--previous", previous]
            with patch.object(notes, "ROOT", root), patch("sys.argv", argv), \
                    contextlib.redirect_stdout(out), contextlib.redirect_stderr(io.StringIO()):
                try:
                    notes.main()
                except SystemExit as exit_:
                    self.fail(f"release-notes.py stopped: exit {exit_.code}")
        self.assertIn("Si installano con un clic: Mac Apple Silicon 2, Linux x64 2, Windows x64 2.", out.getvalue())

    def test_an_app_verified_once_stays_counted_and_the_proven_version_is_only_information(self):
        # #387: every listed app is counted, whatever version it was tested on; the notes do not say how many were tested on the current one.
        notes = load_script()
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            subprocess.run(["git", "init", "-q", str(root)], check=True)
            ref = commit(root, "0.1.0", windows=5, proven={"macos": {"app-1": "v0.9"}, "linux": {"app-1": "sconosciuta"}, "windows": {"app-2": "v0.9", "app-3": "sconosciuta", "app-4": "v1.0"}})
            code, out, err = self.run_notes(notes, root, ref)
        self.assertEqual(code, 0, err)
        self.assertIn("Si installano con un clic: Mac Apple Silicon 2, Linux x64 2, Windows x64 5.", out)
        # The version an app was tested on is internal data: the notes carry no quality label and no "tested on" line.
        for dropped in ("precedente", "non nota", "non ancora provata", "Di cui", "verificat", "Verificat", "Installabil"):
            self.assertNotIn(dropped, out)

    def test_the_notes_count_the_apps_as_the_app_section_does(self):
        # #674: one number, one source. The notes say what `installabili.json` of the release commit lists, which is what the App
        # section shows, even when the recipes of `controllo_automatico.counts` (a fresh check, a consent recipe) say more.
        notes = load_script()
        sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
        import controllo_automatico

        today = __import__("datetime").datetime.now(__import__("datetime").timezone.utc).date()
        def entry(app_id):
            sample = controllo_automatico.in_sample(app_id) or "AppImage" in controllo_automatico.FIRST_TIME_KINDS
            return {"asset": "a.AppImage", "date": today.isoformat(), "kind": "AppImage", "sha256": "0" * 64, "size": 1, "tag": "v1.0",
                    "sample": sample, "source": "digest"}
        auto = {"linux": {"x64": {"app-20": entry("app-20")}}}
        ids = [f"app-{n}" for n in range(30)]
        listed = {"macos": ids[:3], "linux": ids[:5], "windows": ids[:4]}
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            subprocess.run(["git", "init", "-q", str(root)], check=True)
            ref = commit(root, "0.1.0", windows=2, auto=auto, consent='    ..dmg(\n        "app-25",\n', installable=listed)
            code, out, err = self.run_notes(notes, root, ref, "--counts-out", str(root / "counts.json"))
            written = json.loads((root / "counts.json").read_text(encoding="utf-8"))
            verified = json.loads((root / TAURI / "verified-platforms.json").read_text(encoding="utf-8"))
            recipes = controllo_automatico.counts(verified, auto, consent=controllo_automatico.consent_ids(root / "crates/core/src/mac_consent.rs"))
        self.assertEqual(code, 0, err)
        self.assertIn("Si installano con un clic: Mac Apple Silicon 3, Linux x64 5, Windows x64 4.", out)
        self.assertEqual(written["install"], {"mac": 3, "linux": 5, "windows": 4})
        self.assertNotEqual(recipes["linux/x64"]["dopo"], 5, "the recipes disagree: the notes must not follow them")

    def test_a_release_without_a_readable_installabili_json_is_stopped(self):
        notes = load_script()
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            subprocess.run(["git", "init", "-q", str(root)], check=True)
            missing = commit(root, "0.1.0", windows=2, installable=False)
            code, out, err = self.run_notes(notes, root, missing)
            self.assertEqual(code, 2)
            self.assertEqual(out, "")
            self.assertIn("installabili.json", err)
            broken = commit(root, "0.2.0", windows=2, installable={"macos": ["app-1"], "linux": ["app-1", "app-1"], "windows": ["app-1"]})
            code, out, err = self.run_notes(notes, root, broken)
            self.assertEqual(code, 2)
            self.assertIn("linux", err)

    def stopped(self, **kwargs):
        notes = load_script()
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            subprocess.run(["git", "init", "-q", str(root)], check=True)
            ref = commit(root, "0.1.0", windows=2, **kwargs)
            code, out, err = self.run_notes(notes, root, ref)
        self.assertEqual(code, 2, out)
        self.assertEqual(out, "")
        return err

    def test_an_id_the_catalog_of_the_same_edition_does_not_have_is_not_counted(self):
        # #677: a wrong or removed ID would make the notes say N+1 while the App section shows N.
        err = self.stopped(installable={"macos": ["app-1"], "linux": ["app-1", "app-gone"], "windows": ["app-1"]})
        self.assertIn("app-gone", err)
        self.assertIn("linux", err)

    def test_a_file_of_another_format_or_without_a_date_is_stopped(self):
        # #677: the same format and date that tools/installabili_sistema.py knows.
        self.assertIn("format", self.stopped(installable_head={"format": "shift-installabili-v0"}))
        self.assertIn("date", self.stopped(installable_head={"date": "ieri"}))

    def test_a_file_older_than_thirty_days_is_stopped_and_thirty_is_fine(self):
        # #677: the age rule of `installabili_sistema.py --scadenza`: a stale file would announce expired numbers as current.
        old = (date.today() - timedelta(days=31)).isoformat()
        self.assertIn("30", self.stopped(installable_head={"date": old}))
        notes = load_script()
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            subprocess.run(["git", "init", "-q", str(root)], check=True)
            ref = commit(root, "0.1.0", windows=2, installable_head={"date": (date.today() - timedelta(days=30)).isoformat()})
            code, _, err = self.run_notes(notes, root, ref)
        self.assertEqual(code, 0, err)

    def test_a_broken_installabili_json_names_the_file(self):
        # #677: a JSON that does not parse says which file, not just "Expecting value".
        self.assertIn("installabili.json", self.stopped(raw_installable="{not json"))

    def test_counts_json_says_which_number_is_the_app_count(self):
        # #677: `sistemi/*/dopo` are recipes (they can differ from the apps); the app count of the notes is `install`.
        notes = load_script()
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            subprocess.run(["git", "init", "-q", str(root)], check=True)
            ref = commit(root, "0.1.0", windows=2)
            code, _, err = self.run_notes(notes, root, ref, "--counts-out", str(root / "counts.json"))
            written = json.loads((root / "counts.json").read_text(encoding="utf-8"))
        self.assertEqual(code, 0, err)
        self.assertIn("install", written["nota_sistemi"])
        self.assertIn("ricett", written["nota_sistemi"])

    def test_counts_json_counts_the_repo_cards_of_the_published_feed(self):
        # The Repo cards live in data/repo/repo-verificati.jsonl and reach the launcher through the feed `catalogo_repo.py` builds;
        # a counts.json that says repo 0 while the notes announce a Repo section would be wrong (#641).
        notes = load_script()
        def line(name):
            return {"repo": f"https://github.com/o/{name}", "nome": name, "category": "dati", "language": "Rust", "licenza": "MIT",
                    "stelle": 10, "updated": "2026-12-01", "fonte": "github-graphql", "id_fonte": name,
                    "description": {"it": "x", "en": "x"}, "audience": {"it": "y", "en": "y"}}
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            subprocess.run(["git", "init", "-q", str(root)], check=True)
            ref = commit(root, "0.1.0", windows=2, repo_lines=[line("uno"), line("due"), line("tre")])
            counts = root / "counts.json"
            code, out, err = self.run_notes(notes, root, ref, "--counts-out", str(counts))
            written = json.loads(counts.read_text(encoding="utf-8"))
        self.assertEqual(code, 0, err)
        self.assertEqual(written["repo"], 3)

    def test_a_release_without_the_proven_versions_or_with_other_apps_than_the_list_is_stopped(self):
        notes = load_script()
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            subprocess.run(["git", "init", "-q", str(root)], check=True)
            without = commit(root, "0.1.0", windows=2, proven=False)
            code, out, err = self.run_notes(notes, root, without)
            self.assertEqual(code, 2)
            self.assertEqual(out, "")
            self.assertIn("verified-versions.json", err)
            extra = commit(root, "0.2.0", windows=2, proven={"windows": {"app-9": "1.0"}})
            code, out, err = self.run_notes(notes, root, extra)
            self.assertEqual(code, 2)
            self.assertIn("app-9", err)

    def run_notes(self, notes, root, ref, *extra):
        out, err = io.StringIO(), io.StringIO()
        with patch.object(notes, "ROOT", root), patch("sys.argv", ["release-notes.py", ref, *extra]), \
                contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            try:
                notes.main()
            except SystemExit as exit_:
                return exit_.code, out.getvalue(), err.getvalue()
        return 0, out.getvalue(), err.getvalue()

    def test_a_release_with_an_edition_older_than_the_lists_is_stopped_before_any_build(self):
        # #344: a data PR no longer rewrites the edition, so main may carry an old one; the release must not go out with it.
        notes = load_script()
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            subprocess.run(["git", "init", "-q", str(root)], check=True)
            fresh = commit(root, "0.1.0", windows=2)
            old = commit(root, "0.2.0", windows=2, stale_edition=True)
            code, out, _ = self.run_notes(notes, root, fresh)
            self.assertEqual(code, 0, "a fresh edition passes")
            self.assertIn("0.1.0", out)
            code, out, err = self.run_notes(notes, root, old)
            self.assertEqual(code, 2)
            self.assertEqual(out, "", "no notes for a release that must not go out")
            self.assertIn("catalog edition is not ready for a release", err)
            self.assertIn("release --out DIR", err)
            # An urgent launcher fix (no --previous) carries the same embedded edition: same stop.
            self.assertEqual(self.run_notes(notes, root, old, "--previous", fresh)[0], 2)


class ReleaseProcedureTests(unittest.TestCase):
    """#344: the edition check is a step of the procedure that the release scripts run, not a command to remember."""

    def test_the_updater_script_refuses_an_old_edition_before_it_signs_anything(self):
        script = (SCRIPT.parent / "package-tauri-updater.sh").read_text(encoding="utf-8")
        check = script.find('catalogo_remoto.py" check --release')
        self.assertGreater(check, 0, "package-tauri-updater.sh must run catalogo_remoto.py check --release")
        self.assertIn("|| fail", script[check : check + 400], "a failing check must stop the script")
        for later in ("signer sign", "mount", "hdiutil"):
            at = script.find(later)
            self.assertTrue(at == -1 or at > check, f"{later} comes before the edition check")

    def test_the_procedure_names_the_edition_step_before_the_builds(self):
        steps = (SCRIPT.parent / "RELEASE.md").read_text(encoding="utf-8").split("## Chiave degli aggiornamenti")[0]
        numbered = [line for line in steps.splitlines() if line[:2].rstrip(". ").isdigit()]
        self.assertIn("catalogo_remoto.py release", numbered[0])
        self.assertIn("check --release", numbered[0])
        build = next(i for i, line in enumerate(numbered) if "Compila il setup Windows" in line)
        self.assertLess(0, build, "the edition step comes before the Windows build")
        self.assertIn("release-notes.py", numbered[1], "the release notes script is the step that runs the check")


if __name__ == "__main__":
    unittest.main()
