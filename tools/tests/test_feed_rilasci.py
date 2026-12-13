"""Il feed delle release (#661): forma dello schema, URL fuori repo, sequenza che cresce, token mai nei log."""

import contextlib
import io
import json
import os
import subprocess
import sys
import tempfile
import unittest
from datetime import datetime, timezone
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import catalogo_remoto
import feed_rilasci as feed

try:
    from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
    from cryptography.hazmat.primitives.serialization import Encoding, NoEncryption, PrivateFormat, PublicFormat
except ImportError:  # pragma: no cover
    Ed25519PrivateKey = None

NOW = datetime(2026, 12, 13, 20, 0, 0, tzinfo=timezone.utc)
SECRET = "ghp_SEGRETO_DI_PROVA_1234567890"
DIGEST = "sha256:" + "ab" * 32


def asset(repo, tag, name, digest=DIGEST, url=None):
    return {
        "name": name,
        "browser_download_url": url or f"https://github.com/{repo}/releases/download/{tag}/{name}",
        "size": 123,
        "digest": digest,
        "download_count": 99,
        "content_type": "application/octet-stream",
    }


def release(repo, tag, assets=None, draft=False, prerelease=False):
    return {
        "tag_name": tag,
        "name": tag.lstrip("v"),
        "draft": draft,
        "prerelease": prerelease,
        "published_at": "2026-12-01T10:00:00Z",
        "body": "note lunghe che non entrano nel feed",
        "html_url": f"https://github.com/{repo}/releases/tag/{tag}",
        "assets": [asset(repo, tag, f"app-{tag}.AppImage")] if assets is None else assets,
    }


class FakeApi:
    def __init__(self, answers):
        self.answers = answers
        self.asked = []

    def releases(self, repo, per_page):
        self.asked.append((repo, per_page))
        answer = self.answers[repo]
        if isinstance(answer, Exception):
            raise answer
        return answer


def build_to(directory, api, previous, plan):
    out = Path(directory) / "feed.json"
    log = io.StringIO()
    with contextlib.redirect_stderr(log):
        feed.build(out, api, previous=previous, now=NOW, plan=plan, say=lambda *a, **k: print(*a, file=log))
    return out, log.getvalue()


class Shape(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        missing = Path(self.dir.name) / "nessuno.signed"
        self.missing = missing

    def previous(self, sequence):
        path = Path(self.dir.name) / "prima.signed"
        path.write_bytes(b"c2lnbmF0dXJl\n" + json.dumps({"schema": feed.SCHEMA, "sequence": sequence}).encode())
        return str(path)

    def test_fields_are_the_schema_and_nothing_else(self):
        api = FakeApi({"o/r": [release("o/r", "v1.0.0"), release("o/r", "v0.9.0", draft=True)]})
        out, _ = build_to(self.dir.name, api, self.previous(4), {"o/r": 30})
        document = json.loads(out.read_text())
        self.assertEqual(list(document), ["schema", "sequence", "generated", "expires", "releases"])
        self.assertEqual(document["generated"], "2026-12-13T20:00:00Z")
        self.assertEqual(document["expires"], "2026-12-20T20:00:00Z")
        [only] = document["releases"]["o/r"]  # la bozza non c'è
        self.assertEqual(list(only), list(feed.RELEASE_KEYS))
        self.assertEqual(list(only["assets"][0]), list(feed.ASSET_KEYS))
        feed.check_document(out.read_bytes())

    def test_missing_digest_is_null_and_is_counted(self):
        odd = asset("o/r", "v1", "a.zip", digest=None)
        wrong = asset("o/r", "v1", "b.zip", digest="md5:abc")
        api = FakeApi({"o/r": [release("o/r", "v1", assets=[odd, wrong, asset("o/r", "v1", "c.zip")])]})
        out, log = build_to(self.dir.name, api, self.previous(1), {"o/r": 30})
        digests = [a["digest"] for a in json.loads(out.read_text())["releases"]["o/r"][0]["assets"]]
        self.assertEqual(digests, [None, None, DIGEST])
        self.assertIn("asset senza digest 2", log)

    def test_urls_outside_the_repo_are_dropped(self):
        bad = [
            asset("o/r", "v1", "x.zip", url="https://github.com/altro/repo/releases/download/v1/x.zip"),
            asset("o/r", "v1", "y.zip", url="https://evil.example/o/r/releases/download/v1/y.zip"),
            asset("o/r", "v1", "z.zip", url="https://github.com/o/r-fork/releases/download/v1/z.zip"),
            asset("o/r", "v1", "w.zip", url="http://github.com/o/r/releases/download/v1/w.zip"),
        ]
        api = FakeApi({"o/r": [release("o/r", "v1", assets=bad + [asset("o/r", "v1", "ok.zip")])]})
        out, log = build_to(self.dir.name, api, self.previous(1), {"o/r": 30})
        names = [a["name"] for a in json.loads(out.read_text())["releases"]["o/r"][0]["assets"]]
        self.assertEqual(names, ["ok.zip"])
        self.assertIn("asset scartati 4", log)

    def test_check_refuses_what_the_core_would_refuse(self):
        good = json.loads(feed.render({"o/r": [feed.trim_release(release("o/r", "v1"), "o/r", {"drafts": 0})]}, 3, NOW))
        feed.check_parsed(good)

        def broken(change):
            document = json.loads(json.dumps(good))
            change(document)
            with self.assertRaises(feed.Refused):
                feed.check_parsed(document)

        broken(lambda d: d["releases"]["o/r"][0]["assets"][0].update(browser_download_url="https://github.com/x/y/releases/download/v1/a"))
        broken(lambda d: d["releases"]["o/r"][0].update(draft=True))
        broken(lambda d: d["releases"]["o/r"][0]["assets"][0].update(digest="sha256:xyz"))
        broken(lambda d: d["releases"]["o/r"][0].update(extra=1))
        broken(lambda d: d.update(sequence=0))
        broken(lambda d: d.update(expires="2027-01-20T20:00:00Z"))
        broken(lambda d: d.update(schema="shift-releases-v2"))
        broken(lambda d: d["releases"].update({"non un repo": []}))

    def test_size_cap_is_checked(self):
        with self.assertRaises(feed.Refused):
            feed.check_document(b" " * (feed.MAX_BYTES + 1))

    def test_a_repo_that_fails_stays_out_and_is_reported(self):
        api = FakeApi({"o/ok": [release("o/ok", "v1")], "o/gone": feed.NotFound("x"), "o/down": OSError("HTTP 502")})
        out, log = build_to(self.dir.name, api, self.previous(1), {"o/ok": 30, "o/gone": 30, "o/down": 30})
        self.assertEqual(list(json.loads(out.read_text())["releases"]), ["o/ok"])
        self.assertIn("o/gone", log)
        self.assertIn("o/down", log)

    def test_only_the_newest_releases_enter_the_file(self):
        api = FakeApi({"o/r": [release("o/r", f"v{n}") for n in range(9, 0, -1)]})
        out = Path(self.dir.name) / "feed.json"
        feed.build(out, api, previous=self.previous(1), now=NOW, plan={"o/r": 30}, say=lambda *a, **k: None, max_releases=3)
        self.assertEqual([r["tag_name"] for r in json.loads(out.read_text())["releases"]["o/r"]], ["v9", "v8", "v7"])

    def test_a_file_over_the_cap_is_refused_and_not_written(self):
        big = [release("o/r", f"v{n}", assets=[asset("o/r", f"v{n}", "x" * 200 + str(i)) for i in range(50)]) for n in range(5)]
        out = Path(self.dir.name) / "feed.json"
        with mock.patch.object(feed, "MAX_BYTES", 10_000), self.assertRaises(feed.Refused):
            feed.build(out, FakeApi({"o/r": big}), previous=self.previous(1), now=NOW, plan={"o/r": 30}, say=lambda *a, **k: None)
        self.assertFalse(out.exists())

    def test_per_page_follows_the_plan(self):
        api = FakeApi({"o/a": [], "o/b": []})
        build_to(self.dir.name, api, self.previous(1), {"o/a": 30, "o/b": 100})
        self.assertEqual(sorted(api.asked), [("o/a", 30), ("o/b", 100)])


class Sequence(unittest.TestCase):
    def test_grows_from_the_previous_file(self):
        with tempfile.TemporaryDirectory() as directory:
            previous = Path(directory) / "p.signed"
            previous.write_bytes(b"AAAA\n" + json.dumps({"schema": feed.SCHEMA, "sequence": 41}).encode())
            out, _ = build_to(directory, FakeApi({}), str(previous), {})
            self.assertEqual(json.loads(out.read_text())["sequence"], 42)
            previous.write_bytes(b"AAAA\n" + json.dumps({"schema": feed.SCHEMA, "sequence": 42}).encode())
            again, _ = build_to(directory, FakeApi({}), str(previous), {})
            self.assertGreater(json.loads(again.read_text())["sequence"], 42)

    def test_a_missing_publication_starts_at_one_but_an_unreadable_one_stops(self):
        error = feed.urllib.error.HTTPError("u", 404, "no", {}, None)
        with mock.patch.object(feed.urllib.request, "urlopen", side_effect=error):
            self.assertEqual(feed.previous_sequence(None), 0)
        error = feed.urllib.error.HTTPError("u", 500, "no", {}, None)
        with mock.patch.object(feed.urllib.request, "urlopen", side_effect=error):
            with self.assertRaises(feed.Refused):
                feed.previous_sequence(None)

    def test_a_previous_file_with_another_schema_stops(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "p"
            path.write_bytes(b"AAAA\n" + json.dumps({"format": 2, "sequence": 9}).encode())
            with self.assertRaises(feed.Refused):
                feed.previous_sequence(str(path))


class TokenNeverShows(unittest.TestCase):
    def test_token_goes_in_a_header_and_not_in_argv_or_messages(self):
        api = feed.Api(token=SECRET)
        seen = {}

        def refuse(request, timeout):
            seen["headers"] = dict(request.header_items())
            seen["url"] = request.full_url
            raise feed.urllib.error.URLError(f"connection to {SECRET} failed")

        with mock.patch.object(feed.urllib.request, "urlopen", refuse), mock.patch.object(feed.time, "sleep"):
            with self.assertRaises(OSError) as raised:
                api.releases("o/r", 30)
        self.assertEqual(seen["headers"]["Authorization"], f"Bearer {SECRET}")
        self.assertNotIn(SECRET, seen["url"])
        self.assertNotIn(SECRET, str(raised.exception))

    def test_gh_is_called_without_any_token_in_argv(self):
        calls = []

        def run(argv, **kwargs):
            calls.append(argv)
            return subprocess.CompletedProcess(argv, 0, stdout="[]", stderr="")

        with mock.patch.dict(os.environ, {feed.DEFAULT_TOKEN_ENV: SECRET}), mock.patch.object(feed.subprocess, "run", run):
            feed.Api(token=None).releases("o/r", 30)
        self.assertEqual(calls, [["gh", "api", "repos/o/r/releases?per_page=30"]])

    def test_a_whole_run_leaves_the_token_out_of_stdout_stderr_and_file(self):
        with tempfile.TemporaryDirectory() as directory:
            out = Path(directory) / "feed.json"
            previous = Path(directory) / "p"
            previous.write_bytes(b"AAAA\n" + json.dumps({"schema": feed.SCHEMA, "sequence": 1}).encode())
            stdout, stderr = io.StringIO(), io.StringIO()
            with (
                mock.patch.dict(os.environ, {feed.DEFAULT_TOKEN_ENV: SECRET}),
                mock.patch.object(feed, "repo_plan", return_value={"o/r": 30}),
                mock.patch.object(feed.Api, "_get", side_effect=OSError(f"boom {SECRET}")),
                mock.patch.object(feed.time, "sleep"),
                contextlib.redirect_stdout(stdout),
                contextlib.redirect_stderr(stderr),
            ):
                feed.main(["build", "--out", str(out), "--previous", str(previous)])
            self.assertNotIn(SECRET, stdout.getvalue() + stderr.getvalue() + out.read_text())
            self.assertIn("o/r", stderr.getvalue())


class Plan(unittest.TestCase):
    """Sui dati veri della repo: l'elenco dei repo si ricava, e non porta le fonti con percorso proprio."""

    @classmethod
    def setUpClass(cls):
        cls.plan = feed.repo_plan()

    def test_repos_are_github_names_and_not_own_source(self):
        for repo in self.plan:
            self.assertRegex(repo, feed.REPO_RULE.pattern)
        for own in ("blender/blender", "mozilla/gecko-dev", "Termix-SSH/Termix", "yetone/magpie", "anomalyco/opencode", "ente/ente"):
            self.assertNotIn(own, self.plan)

    def test_release_repository_replaces_the_card_repo(self):
        self.assertIn("godotengine/godot-builds", self.plan)
        self.assertNotIn("godotengine/godot", self.plan)

    def test_separate_nightly_apps_ask_the_long_page(self):
        self.assertEqual(self.plan["storytold/photocraft"], feed.VERSIONS_PAGE)
        self.assertEqual(self.plan["cjpais/Handy"], feed.LIST_PAGE)

    def test_an_unreadable_source_stops_instead_of_guessing(self):
        with mock.patch.object(feed, "_own_source_repos", side_effect=feed.Unreliable("no")):
            with self.assertRaises(feed.Unreliable):
                feed.repo_plan()


@unittest.skipIf(Ed25519PrivateKey is None, "serve `cryptography`")
class SignedWithTheCatalogChain(unittest.TestCase):
    def test_sign_and_verify_with_a_test_key_without_the_edition_checks(self):
        key = Ed25519PrivateKey.generate()
        public = key.public_key().public_bytes(Encoding.PEM, PublicFormat.SubjectPublicKeyInfo)
        pem = key.private_bytes(Encoding.PEM, PrivateFormat.PKCS8, NoEncryption()).decode()
        data = feed.render({"o/r": [feed.trim_release(release("o/r", "v1"), "o/r", {"drafts": 0})]}, 5, NOW)
        signed = catalogo_remoto.sign(data, key, public)
        catalogo_remoto.verify(signed, public)
        with tempfile.TemporaryDirectory() as directory:
            source, out, public_path = (Path(directory) / name for name in ("in.json", "out.signed", "pub.pem"))
            source.write_bytes(data)
            public_path.write_bytes(public)
            with (
                mock.patch.dict(os.environ, {"SHIFT_FEED_TEST_KEY": pem}),
                mock.patch.object(catalogo_remoto, "PUBLIC_KEY", public_path),
                mock.patch.object(catalogo_remoto, "check_edition", side_effect=AssertionError("l'edizione del catalogo non c'entra")),
            ):
                self.assertEqual(catalogo_remoto.main(["sign", "--in", str(source), "--out", str(out), "--key-env", "SHIFT_FEED_TEST_KEY"]), 0)
            self.assertEqual(catalogo_remoto.main(["verify", "--in", str(out), "--public-key", str(public_path)]), 0)

    def test_the_bigger_cap_is_only_for_the_release_feed(self):
        feed_document = json.loads(feed.render({}, 1, NOW))
        padding = " " * (catalogo_remoto.MAX_REPO_BYTES + 10)
        catalogo_remoto.read_signed_document((json.dumps(feed_document) + padding).encode())
        with self.assertRaises(catalogo_remoto.Refused):
            catalogo_remoto.read_signed_document((json.dumps({"format": 2}) + padding).encode())


if __name__ == "__main__":
    unittest.main()
