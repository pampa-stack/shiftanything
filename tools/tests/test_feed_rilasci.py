"""Il feed delle release (#661): forma dello schema, URL fuori repo, sequenza che cresce, token mai nei log."""

import base64
import contextlib
import io
import json
import os
import re
import subprocess
import sys
import tempfile
import threading
import unittest
from datetime import datetime, timezone
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import catalogo_remoto
import feed_rilasci as feed

from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.hazmat.primitives.serialization import Encoding, NoEncryption, PrivateFormat, PublicFormat

KEY = Ed25519PrivateKey.generate()
PUBLIC = KEY.public_key().public_bytes(Encoding.PEM, PublicFormat.SubjectPublicKeyInfo)
OTHER_KEY = Ed25519PrivateKey.generate()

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
    def __init__(self, answers, latests=None):
        self.answers = answers
        self.latests = latests or {}
        self.asked = []

    def latest(self, repo):
        """Come GitHub: la `latest` è quella indicata, altrimenti la prima né bozza né prerelease della lista; nessuna → 404 (`None`)."""
        if repo in self.latests:
            return self.latests[repo]
        answer = self.answers.get(repo)
        if not isinstance(answer, list):
            return None
        return next((r for r in answer if not r["draft"] and not r["prerelease"]), None)

    def releases(self, repo, per_page):
        self.asked.append((repo, per_page))
        answer = self.answers[repo]
        if isinstance(answer, Exception):
            raise answer
        return answer


def signed_feed(sequence, key=KEY):
    data = feed.render({}, sequence, NOW)
    if key is KEY:
        return catalogo_remoto.sign(data, key, PUBLIC)
    return base64.b64encode(key.sign(data)) + b"\n" + data  # firmato con una chiave che non è quella del catalogo


def previous_file(directory, sequence, key=KEY):
    path = Path(directory) / "prima.signed"
    path.write_bytes(signed_feed(sequence, key))
    return str(path)


def build_to(directory, api, previous, plan, **options):
    out = Path(directory) / "feed.json"
    log = io.StringIO()
    options.setdefault("public_pem", PUBLIC)
    options.setdefault("lock", Path(directory) / "lock")
    with contextlib.redirect_stderr(log):
        feed.build(out, api, previous=previous, now=NOW, plan=plan, say=lambda *a, **k: print(*a, file=log), **options)
    return out, log.getvalue()


class Shape(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        missing = Path(self.dir.name) / "nessuno.signed"
        self.missing = missing

    def previous(self, sequence):
        return previous_file(self.dir.name, sequence)

    def test_fields_are_the_schema_and_nothing_else(self):
        api = FakeApi({"o/r": [release("o/r", "v1.0.0"), release("o/r", "v0.9.0", draft=True)]})
        out, _ = build_to(self.dir.name, api, self.previous(4), {"o/r": 30})
        document = json.loads(out.read_text())
        self.assertEqual(list(document), ["schema", "sequence", "generated", "expires", "latest", "releases"])
        self.assertEqual(document["latest"], {"o/r": "v1.0.0"})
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

    def test_assets_the_core_never_picks_or_reads_stay_out_and_checksums_and_signatures_stay_in(self):
        names = [
            "app-1.0.0.AppImage", "app-1.0.0.AppImage.zsync", "app-1.0.0.dmg", "app-1.0.0.dmg.BLOCKMAP", "latest.yml", "latest-mac.yaml",
            "app-1.0.0.deb.sig", "app-1.0.0.tar.gz.asc", "app-1.0.0.tar.gz.minisig", "app-1.0.0.delta", "SHA256SUMS", "SHA256SUMS.txt",
            "SHA256SUMS.txt.asc", "checksums.txt", "NIGHTLY.json",
        ]
        api = FakeApi({"o/r": [release("o/r", "v1.0.0", assets=[asset("o/r", "v1.0.0", name) for name in names])]})
        out, log = build_to(self.dir.name, api, self.previous(4), {"o/r": 30})
        kept = [a["name"] for a in json.loads(out.read_text())["releases"]["o/r"][0]["assets"]]
        self.assertEqual(kept, ["app-1.0.0.AppImage", "app-1.0.0.dmg", "app-1.0.0.tar.gz.asc", "SHA256SUMS", "SHA256SUMS.txt", "SHA256SUMS.txt.asc", "checksums.txt", "NIGHTLY.json"])
        self.assertRegex(log, r"asset inerti tolti 7: byte prima (\d+), dopo (\d+)")
        before, after = map(int, re.search(r"byte prima (\d+), dopo (\d+)", log).groups())
        self.assertGreater(before, after)

    def test_the_list_of_dropped_suffixes_holds_no_package_checksum_or_asc(self):
        for suffix in feed.DROPPED_SUFFIXES:
            for kept in (".asc", ".txt", ".sha256", ".json", ".AppImage", ".dmg", ".msi", ".deb", ".rpm", ".zip", ".exe", ".tar.gz", ".tar.xz", ".flatpak", ".pkg"):
                self.assertFalse(kept.lower().endswith(suffix), f"{suffix} toglierebbe {kept}")
        for name in ("SHA256SUMS", "SHA256SUMS.txt", "checksums.txt", "x.tar.gz.asc"):
            self.assertFalse(feed.is_inert(name), name)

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

    def test_urls_the_core_would_not_take_are_dropped_and_refused(self):
        base = "https://github.com/o/r/releases/download/v1/"
        odd = [
            ("a.zip", base + "../a.zip"), ("b.zip", base + "b.zip?x=1"), ("c.zip", base + "c.zip#f"), ("d%2fe.zip", base + "d%2fe.zip"),
            ("f.zip", base + "f%2Fg/f.zip"), ("g.zip", base.replace("download/v1/", "download/v1\\") + "g.zip"), ("h.zip", base + "x/h.zip"),
            ("i+j.zip", base + "i%2Bj.zip"), ("k.zip", "https://github.com/O/R/releases/download/v1/k.zip"),
        ]
        api = FakeApi({"o/r": [release("o/r", "v1", assets=[asset("o/r", "v1", name, url=url) for name, url in odd] + [asset("o/r", "v1", "sp ace.zip", url=base + "sp%20ace.zip"), asset("o/r", "v1", "ok+1.zip")])]})
        out, _ = build_to(self.dir.name, api, self.previous(1), {"o/r": 30})
        document = json.loads(out.read_text())
        self.assertEqual([a["name"] for a in document["releases"]["o/r"][0]["assets"]], ["sp ace.zip", "ok+1.zip"])
        for name, url in odd:
            document["releases"]["o/r"][0]["assets"][0] = {"name": name, "browser_download_url": url, "size": 1, "digest": None}
            with self.assertRaises(feed.Refused, msg=url):
                feed.check_parsed(document)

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
        broken(lambda d: d["releases"]["o/r"][0].update(name=123))
        broken(lambda d: d["releases"]["o/r"][0].update(published_at=False))
        broken(lambda d: d["releases"]["o/r"][0].update(published_at=20261201))

    def test_size_cap_is_checked(self):
        with self.assertRaises(feed.Refused):
            feed.check_document(b" " * (feed.MAX_BYTES + 1))

    def test_a_repo_that_fails_stays_out_and_is_reported(self):
        plan = {f"o/ok{n}": 30 for n in range(60)} | {"o/gone": 30}
        api = FakeApi({repo: [release(repo, "v1")] for repo in plan} | {"o/gone": feed.NotFound("x")})
        out, log = build_to(self.dir.name, api, self.previous(1), plan)
        self.assertNotIn("o/gone", json.loads(out.read_text())["releases"])
        self.assertIn("o/gone", log)

    def tags(self, document, repo="o/r"):
        return [r["tag_name"] for r in document["releases"][repo]]

    def build_list(self, items, **options):
        out = Path(self.dir.name) / "feed.json"
        feed.build(out, FakeApi({"o/r": items}), previous=self.previous(1), now=NOW, plan={"o/r": 30}, say=lambda *a, **k: None,
                   public_pem=PUBLIC, lock=Path(self.dir.name) / "lock", **options)
        return json.loads(out.read_text())

    def test_the_cut_keeps_everything_newer_than_the_fourth_ordinary_release_and_that_release(self):
        items = [release("o/r", "v9", prerelease=True), release("o/r", "v8", prerelease=True), release("o/r", "v7"),
                 release("o/r", "v6-rc", prerelease=True), release("o/r", "v6"), release("o/r", "v5"), release("o/r", "v4"), release("o/r", "v3")]
        self.assertEqual(self.tags(self.build_list(items)), ["v9", "v8", "v7", "v6-rc", "v6", "v5", "v4"])

    def test_a_nightly_without_the_prerelease_flag_is_not_ordinary(self):
        items = [release("o/r", "v3.0.0-nightly.5"), release("o/r", "v3.0.0-Nightly"), release("o/r", "v2"), release("o/r", "v1"), release("o/r", "v0.9"), release("o/r", "v0.8"), release("o/r", "v0.7")]
        self.assertEqual(self.tags(self.build_list(items)), ["v3.0.0-nightly.5", "v3.0.0-Nightly", "v2", "v1", "v0.9", "v0.8"])

    def test_the_ordinary_rule_is_read_from_the_core_and_a_change_falls_back_to_the_first_20(self):
        self.assertTrue(feed.ordinary_rule_is_unchanged())
        items = [release("o/r", f"v{n}") for n in range(40, 0, -1)]
        with mock.patch.object(feed, "ordinary_rule_is_unchanged", return_value=False):
            self.assertEqual(self.tags(self.build_list(items)), [f"v{n}" for n in range(40, 20, -1)])

    def test_the_stable_behind_many_prereleases_is_not_lost(self):
        items = [release("o/r", f"v2-rc{n}", prerelease=True) for n in range(6)] + [release("o/r", "v1")]
        self.assertIn("v1", self.tags(self.build_list(items)))

    def test_drafts_do_not_count_as_ordinary(self):
        items = [release("o/r", "v4", draft=True), release("o/r", "v3"), release("o/r", "v2", draft=True), release("o/r", "v1")]
        self.assertEqual(self.tags(self.build_list(items)), ["v3", "v1"])

    def test_without_an_ordinary_release_only_what_is_there_up_to_the_cap(self):
        few = [release("o/r", f"n{n}", prerelease=True) for n in range(3)]
        self.assertEqual(len(self.tags(self.build_list(few))), 3)
        many = [release("o/r", f"n{n}", prerelease=True) for n in range(30)]
        self.assertEqual(len(self.tags(self.build_list(many))), feed.DEFAULT_MAX_RELEASES)
        self.assertEqual(len(self.tags(self.build_list(many, max_releases=4))), 4)

    def test_latest_is_the_tag_github_names_and_is_always_in_the_list(self):
        # Un monorepo: la prima stabile della lista non è la `latest`.
        items = [release("o/r", "plugin-v9"), release("o/r", "app-v2"), release("o/r", "app-v1"), release("o/r", "app-v0.9")] + [release("o/r", f"old{n}") for n in range(20)]
        document = self.build_list_with(items, latests={"o/r": items[2]})
        self.assertEqual(document["latest"], {"o/r": "app-v1"})
        self.assertIn("app-v1", self.tags(document))
        # Fuori dall'intervallo e fuori dalla pagina chiesta: la risposta di `releases/latest` entra comunque nella lista, entro il tetto.
        far = release("o/r", "far-v1")
        many = [release("o/r", f"n{n}", prerelease=True) for n in range(30)]
        document = self.build_list_with(many, latests={"o/r": far})
        self.assertEqual(document["latest"], {"o/r": "far-v1"})
        self.assertIn("far-v1", self.tags(document))
        self.assertEqual(len(self.tags(document)), feed.DEFAULT_MAX_RELEASES)

    def test_a_repo_without_latest_is_missing_from_latest_and_a_dangling_latest_is_refused(self):
        document = self.build_list_with([release("o/r", "n1", prerelease=True)])
        self.assertEqual(document["latest"], {})
        document = self.build_list_with([release("o/r", "v1")])
        document["latest"] = {"o/r": "v7"}
        with self.assertRaises(feed.Refused):
            feed.check_parsed(document)

    def build_list_with(self, items, latests=None):
        out = Path(self.dir.name) / "feed.json"
        feed.build(out, FakeApi({"o/r": items}, latests), previous=self.previous(1), now=NOW, plan={"o/r": 30}, say=lambda *a, **k: None,
                   public_pem=PUBLIC, lock=Path(self.dir.name) / "lock")
        return json.loads(out.read_text())

    def test_a_file_over_the_cap_is_refused_and_not_written(self):
        big = [release("o/r", f"v{n}", assets=[asset("o/r", f"v{n}", "x" * 150 + str(i)) for i in range(50)]) for n in range(5)]
        out = Path(self.dir.name) / "feed.json"
        with mock.patch.object(feed, "MAX_BYTES", 10_000), self.assertRaises(feed.Refused):
            feed.build(out, FakeApi({"o/r": big}), previous=self.previous(1), now=NOW, plan={"o/r": 30}, say=lambda *a, **k: None,
                       public_pem=PUBLIC, lock=Path(self.dir.name) / "lock")
        self.assertFalse(out.exists())

    def test_per_page_follows_the_plan(self):
        api = FakeApi({"o/a": [release("o/a", "v1")], "o/b": []})
        build_to(self.dir.name, api, self.previous(1), {"o/a": 30, "o/b": 100})
        self.assertEqual(sorted(api.asked), [("o/a", 30), ("o/b", 100)])


class Receipts(unittest.TestCase):
    """Le release che le ricevute citano stanno sempre nel file (#661), oltre la finestra, in ordine di data."""

    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)

    def dated(self, repo, tag, day, **options):
        item = release(repo, tag, **options)
        item["published_at"] = f"2026-11-{day:02d}T10:00:00Z"
        return item

    def build(self, api, receipts, plan=None):
        out = Path(self.dir.name) / "feed.json"
        log = io.StringIO()
        with contextlib.redirect_stderr(log):
            feed.build(out, api, previous=previous_file(self.dir.name, 1), now=NOW, plan=plan or {"o/r": 30}, say=lambda *a, **k: print(*a, file=log),
                       public_pem=PUBLIC, lock=Path(self.dir.name) / "lock", receipts=receipts)
        return json.loads(out.read_text()), log.getvalue()

    def listed(self, count=8):
        return [self.dated("o/r", f"v{n}", n) for n in range(count, 0, -1)]

    def test_a_receipt_tag_outside_the_window_but_in_the_page_is_added_without_a_request(self):
        api = FakeApi({"o/r": self.listed()})
        api.by_tag = mock.Mock(side_effect=AssertionError("the page already had it"))
        document, _ = self.build(api, {"o/r": ["v1"]})
        self.assertEqual([r["tag_name"] for r in document["releases"]["o/r"]], ["v8", "v7", "v6", "v5", "v1"])

    def test_a_receipt_tag_beyond_the_page_is_fetched_and_the_list_stays_in_date_order(self):
        api = FakeApi({"o/r": self.listed()})
        old = self.dated("o/r", "v0.5", 3)
        api.by_tag = mock.Mock(return_value=old)
        document, _ = self.build(api, {"o/r": ["v0.5"]})
        api.by_tag.assert_called_once_with("o/r", "v0.5")
        tags = [r["tag_name"] for r in document["releases"]["o/r"]]
        self.assertEqual(tags, ["v8", "v7", "v6", "v5", "v0.5"])
        self.assertEqual(tags, [r["tag_name"] for r in feed.by_date(document["releases"]["o/r"])])

    def test_a_receipt_tag_that_is_gone_is_counted_reported_and_left_out(self):
        api = FakeApi({"o/r": self.listed()})
        api.by_tag = mock.Mock(side_effect=feed.NotFound("x"))
        document, log = self.build(api, {"o/r": ["v0.1"]})
        self.assertNotIn("v0.1", [r["tag_name"] for r in document["releases"]["o/r"]])
        self.assertIn("o/r@v0.1", log)
        self.assertIn("404 1", log)

    def test_receipts_do_not_count_against_the_cap_and_other_repos_are_ignored(self):
        many = [self.dated("o/r", f"v{n}", 1 + n % 28) for n in range(40, 0, -1)]
        api = FakeApi({"o/r": many})
        api.by_tag = mock.Mock(side_effect=AssertionError("not asked"))
        document, log = self.build(api, {"o/r": ["v1", "v2"], "x/outside": ["v9"]})
        tags = [r["tag_name"] for r in document["releases"]["o/r"]]
        self.assertTrue({"v1", "v2"} <= set(tags))
        self.assertNotIn("x/outside", document["releases"])
        self.assertIn("fuori dal piano 1", log)

    def test_the_receipt_file_is_read_and_a_bad_shape_is_refused(self):
        path = Path(self.dir.name) / "ricevute.json"
        path.write_text(json.dumps({"o/r": ["v1", "v1", "v0"]}))
        self.assertEqual(feed.receipt_tags(path), {"o/r": ["v0", "v1"]})
        for bad in ("[]", "{}", '{"o/r": "v1"}', "no"):
            path.write_text(bad)
            with self.assertRaises(feed.Refused):
                feed.receipt_tags(path)

    def test_the_real_receipt_tables_give_the_tags_the_launcher_needs(self):
        """Fa girare l'example vero del core (se c'è `cargo`): le ricevute di Wordcraft sono la causa del #661."""
        import shutil

        if not shutil.which("cargo"):
            self.skipTest("senza cargo")
        found = feed.receipt_tags()
        self.assertIn("v0.19.1", found["storytold/wordcraft"])


class Sequence(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)

    def test_grows_from_the_previous_file(self):
        out, _ = build_to(self.dir.name, FakeApi({"o/r": [release("o/r", "v1")]}), previous_file(self.dir.name, 41), {"o/r": 30})
        self.assertEqual(json.loads(out.read_text())["sequence"], 42)
        again, _ = build_to(self.dir.name, FakeApi({"o/r": [release("o/r", "v1")]}), previous_file(self.dir.name, 42), {"o/r": 30})
        self.assertGreater(json.loads(again.read_text())["sequence"], 42)

    def test_a_404_without_prima_is_an_error_and_with_prima_starts_at_one(self):
        error = feed.urllib.error.HTTPError("u", 404, "no", {}, None)
        with mock.patch.object(feed.urllib.request, "urlopen", side_effect=error):
            with self.assertRaises(feed.Refused):
                feed.previous_sequence(None, PUBLIC)
            self.assertEqual(feed.previous_sequence(None, PUBLIC, first=True), 0)
            missing = str(Path(self.dir.name) / "nessuno.signed")
            with self.assertRaises(feed.Refused):
                build_to(self.dir.name, FakeApi({"o/r": [release("o/r", "v1")]}), missing, {"o/r": 30})
            self.assertFalse((Path(self.dir.name) / "feed.json").exists())
            out, _ = build_to(self.dir.name, FakeApi({"o/r": [release("o/r", "v1")]}), missing, {"o/r": 30}, first=True)
            self.assertEqual(json.loads(out.read_text())["sequence"], 1)

    def test_a_server_error_stops_even_with_prima(self):
        error = feed.urllib.error.HTTPError("u", 500, "no", {}, None)
        with mock.patch.object(feed.urllib.request, "urlopen", side_effect=error):
            for first in (False, True):
                with self.assertRaises(feed.Refused):
                    feed.previous_sequence(None, PUBLIC, first=first)

    def test_prima_with_a_feed_already_there_stops(self):
        with self.assertRaises(feed.Refused):
            feed.previous_sequence(previous_file(self.dir.name, 8), PUBLIC, first=True)

    def test_a_previous_signed_with_another_key_stops(self):
        forged = previous_file(self.dir.name, 999, key=OTHER_KEY)
        with self.assertRaises(feed.Refused):
            feed.previous_sequence(forged, PUBLIC)
        with self.assertRaises(feed.Refused):
            build_to(self.dir.name, FakeApi({"o/r": [release("o/r", "v1")]}), forged, {"o/r": 30})

    def test_a_previous_without_a_signature_or_with_another_schema_stops(self):
        path = Path(self.dir.name) / "p"
        path.write_bytes(b"AAAA\n" + json.dumps({"schema": feed.SCHEMA, "sequence": 9}).encode())
        with self.assertRaises(feed.Refused):
            feed.previous_sequence(str(path), PUBLIC)
        signed = signed_feed(3)
        path.write_bytes(signed.replace(b'"sequence":3', b'"sequence":9'))  # firma su byte diversi
        with self.assertRaises(feed.Refused):
            feed.previous_sequence(str(path), PUBLIC)

    def test_two_parallel_publications_get_different_sequences(self):
        online = Path(self.dir.name) / "online.signed"
        online.write_bytes(signed_feed(8))
        sequences, errors = [], []

        def publisher(signed_path):
            # Un caricamento lento: senza il lock l'altra generazione leggerebbe ancora 8.
            threading.Event().wait(0.3)
            online.write_bytes(Path(signed_path).read_bytes())

        def run(name):
            try:
                report = feed.publish(Path(self.dir.name) / name, FakeApi({"o/r": [release("o/r", "v1")]}), KEY, publisher, previous=str(online), now=NOW,
                                      plan={"o/r": 30}, say=lambda *a, **k: None, public_pem=PUBLIC, lock=Path(self.dir.name) / "lock")
                sequences.append(report["sequenza"])
            except Exception as error:  # pragma: no cover
                errors.append(error)

        threads = [threading.Thread(target=run, args=(name,)) for name in ("a", "b")]
        for thread in threads:
            thread.start()
        for thread in threads:
            thread.join()
        self.assertEqual(errors, [])
        self.assertEqual(sorted(sequences), [9, 10])

    def test_publishing_stops_when_the_online_sequence_moved_meanwhile(self):
        online = Path(self.dir.name) / "online.signed"
        online.write_bytes(signed_feed(8))
        uploaded = []

        class Racing(FakeApi):
            def releases(self, repo, per_page):
                online.write_bytes(signed_feed(9))  # qualcuno pubblica mentre generiamo (fuori dal nostro lock)
                return super().releases(repo, per_page)

        with self.assertRaises(feed.Refused):
            feed.publish(Path(self.dir.name) / "o", Racing({"o/r": [release("o/r", "v1")]}), KEY, uploaded.append, previous=str(online), now=NOW,
                         plan={"o/r": 30}, say=lambda *a, **k: None, public_pem=PUBLIC, lock=Path(self.dir.name) / "lock")
        self.assertEqual(uploaded, [])


class SequenceLimit(unittest.TestCase):
    def test_a_previous_sequence_at_the_limit_stops_instead_of_writing_a_file_the_check_refuses(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "prima.signed"
            data = json.loads(feed.render({}, 1, NOW))
            data["sequence"] = feed.MAX_SEQUENCE
            path.write_bytes(catalogo_remoto.sign(json.dumps(data, separators=(",", ":")).encode(), KEY, PUBLIC))
            with self.assertRaises(feed.Refused):
                feed.previous_sequence(str(path), PUBLIC)


class SystemErrors(unittest.TestCase):
    def run_main(self, *argv, **patches):
        stderr = io.StringIO()
        with mock.patch.object(feed, "public_key_bytes", return_value=PUBLIC), contextlib.redirect_stderr(stderr):
            code = feed.main(list(argv))
        return code, stderr.getvalue()

    def test_an_os_error_is_a_refusal_not_a_traceback(self):
        with tempfile.TemporaryDirectory() as directory:
            code, text = self.run_main("check", "--in", str(Path(directory) / "non-c-e.json"))
            self.assertEqual(code, 1)
            self.assertIn("RIFIUTATO", text)
            self.assertNotIn(directory, text)
            blocker = Path(directory) / "file"
            blocker.write_text("x")
            with mock.patch.object(feed, "repo_plan", return_value={"o/r": 30}):
                code, text = self.run_main("build", "--out", str(Path(directory) / "f.json"), "--prima", "--lock", str(blocker / "sotto" / "lock"))
            self.assertEqual(code, 1)
            self.assertIn("RIFIUTATO", text)

    def test_the_default_lock_is_in_the_generator_data_directory_and_not_in_tmp(self):
        with tempfile.TemporaryDirectory() as directory, mock.patch.dict(os.environ, {"XDG_DATA_HOME": directory}):
            lock = feed.default_lock()
            self.assertEqual(lock.parent, Path(directory) / "shift-feed-rilasci")
            with feed.locked():
                self.assertTrue(lock.exists())
            self.assertEqual(lock.parent.stat().st_mode & 0o077, 0)
        self.assertNotEqual(Path(tempfile.gettempdir()), lock.parents[1])


class LightFiles(unittest.TestCase):
    def test_gz_and_index_describe_the_exact_bytes_of_the_signed_file(self):
        import gzip, hashlib
        with tempfile.TemporaryDirectory() as directory:
            out = Path(directory) / "o"
            online = Path(directory) / "online.signed"
            online.write_bytes(signed_feed(8))
            feed.publish(out, FakeApi({"o/r": [release("o/r", "v1")]}), KEY, lambda path: None, previous=str(online), now=NOW, plan={"o/r": 30},
                         say=lambda *a, **k: None, public_pem=PUBLIC, lock=Path(directory) / "lock")
            signed = (out / "shift-releases-v1.signed").read_bytes()
            self.assertEqual(gzip.decompress((out / "shift-releases-v1.signed.gz").read_bytes()), signed)
            index = json.loads((out / "shift-releases-v1.indice.json").read_text())
            self.assertEqual(index, {"schema": "shift-releases-indice-v1", "sequence": 9, "sha256": hashlib.sha256(signed).hexdigest(), "bytes": len(signed)})

    def test_the_script_uploads_all_three_files(self):
        calls = []
        with mock.patch.object(feed.subprocess, "run", lambda argv, **kw: calls.append(argv) or subprocess.CompletedProcess(argv, 0)):
            feed.publish_with_script("/x/shift-releases-v1.signed")
        [argv] = calls
        self.assertEqual([Path(a).name for a in argv[2:]], ["shift-releases-v1.signed", "shift-releases-v1.signed.gz", "shift-releases-v1.indice.json"])


class PublisherEnvironment(unittest.TestCase):
    SECRETS = {"SHIFT_CATALOG_SIGNING_KEY": "chiave-pem", "SHIFT_FEED_TOKEN": SECRET, "ALTRA_CHIAVE": "x", "MIO_SEGRETO": "x", "DB_PASSWORD": "x", "NOME_CUSTOM": "x"}

    def test_the_child_gets_no_signing_key_no_feed_token_and_no_secret_named_variable(self):
        calls = []
        env = {**self.SECRETS, "GH_TOKEN": "per-gh", "SHIFT_NOMI_PERSONE": "a,b", "PATH": os.environ.get("PATH", ""), "HOME": "/h"}
        with mock.patch.dict(os.environ, env, clear=True), mock.patch.object(feed.subprocess, "run", lambda argv, **kw: calls.append(kw["env"]) or subprocess.CompletedProcess(argv, 0)):
            feed.publish_with_script("/x/f.signed", hidden=("NOME_CUSTOM",))
        [child] = calls
        for name in self.SECRETS:
            self.assertNotIn(name, child)
        self.assertEqual(child["GH_TOKEN"], "per-gh")  # gh ne ha bisogno per caricare
        self.assertEqual(child["SHIFT_NOMI_PERSONE"], "a,b")
        self.assertEqual(child["GH_REPO"], "pampa-stack/shiftanything")
        self.assertNotIn(SECRET, repr(child))


class NoEmptyFeed(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        self.previous = previous_file(self.dir.name, 4)
        self.out = Path(self.dir.name) / "feed.json"
        self.out.write_bytes(b"FILE PRECEDENTE")

    def refused(self, api, plan, **options):
        with self.assertRaises(feed.Refused):
            build_to(self.dir.name, api, self.previous, plan, **options)
        self.assertEqual(self.out.read_bytes(), b"FILE PRECEDENTE")
        self.assertFalse(self.out.with_name("feed.json.tmp").exists())

    def test_all_requests_failing_keeps_the_previous_file(self):
        self.refused(FakeApi({"o/a": OSError("HTTP 502"), "o/b": OSError("HTTP 502")}), {"o/a": 30, "o/b": 30})

    def test_zero_releases_keeps_the_previous_file(self):
        self.refused(FakeApi({"o/a": [], "o/b": [release("o/b", "v1", draft=True)]}), {"o/a": 30, "o/b": 30})

    def test_more_than_two_percent_failed_keeps_the_previous_file(self):
        plan = {f"o/r{n}": 30 for n in range(50)}
        answers = {repo: [release(repo, "v1")] for repo in plan}
        answers["o/r0"] = answers["o/r1"] = OSError("HTTP 502")  # 4%
        self.refused(FakeApi(answers), plan)

    def test_up_to_two_percent_is_accepted(self):
        plan = {f"o/r{n}": 30 for n in range(50)}
        answers = {repo: [release(repo, "v1")] for repo in plan}
        answers["o/r0"] = OSError("HTTP 502")  # 2%
        build_to(self.dir.name, FakeApi(answers), self.previous, plan)
        self.assertNotEqual(self.out.read_bytes(), b"FILE PRECEDENTE")

    def test_the_empty_feed_is_not_signed_either(self):
        uploaded = []
        with self.assertRaises(feed.Refused):
            feed.publish(Path(self.dir.name) / "o", FakeApi({"o/a": OSError("HTTP 502")}), KEY, uploaded.append, previous=self.previous, now=NOW,
                         plan={"o/a": 30}, say=lambda *a, **k: None, public_pem=PUBLIC, lock=Path(self.dir.name) / "lock")
        self.assertEqual(uploaded, [])
        self.assertFalse((Path(self.dir.name) / "o" / "shift-releases-v1.signed").exists())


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

    def test_gh_stderr_is_not_repeated_only_the_code(self):
        def run(argv, **kwargs):
            return subprocess.CompletedProcess(argv, 1, stdout="", stderr=f"error connecting with {SECRET} at /home/persona/x")

        with mock.patch.object(feed.subprocess, "run", run), mock.patch.object(feed.time, "sleep"):
            with self.assertRaises(OSError) as raised:
                feed.Api(token=None).releases("o/r", 30)
        self.assertNotIn(SECRET, str(raised.exception))
        self.assertNotIn("persona", str(raised.exception))
        self.assertIn("1", str(raised.exception))

    def test_a_whole_run_leaves_the_token_out_of_stdout_stderr_and_file(self):
        with tempfile.TemporaryDirectory() as directory:
            out = Path(directory) / "feed.json"
            previous = previous_file(directory, 1)
            stdout, stderr = io.StringIO(), io.StringIO()
            with (
                mock.patch.dict(os.environ, {feed.DEFAULT_TOKEN_ENV: SECRET}),
                mock.patch.object(feed, "public_key_bytes", return_value=PUBLIC),
                mock.patch.object(feed, "repo_plan", return_value={"o/r": 30}),
                mock.patch.object(feed.Api, "_get", side_effect=OSError(f"boom {SECRET}")),
                mock.patch.object(feed.time, "sleep"),
                contextlib.redirect_stdout(stdout),
                contextlib.redirect_stderr(stderr),
            ):
                feed.main(["build", "--out", str(out), "--previous", str(previous), "--lock", str(Path(directory) / "lock")])
            self.assertNotIn(SECRET, stdout.getvalue() + stderr.getvalue())
            self.assertFalse(out.exists())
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
