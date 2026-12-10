"""Lo script del catalogo remoto (#10): costruisce, riconta, firma solo se tutto torna."""

import base64
import json
import os
import sys
import tempfile
import unittest
from datetime import datetime, timezone
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import catalogo_remoto as tool

try:
    from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
    from cryptography.hazmat.primitives.serialization import Encoding, NoEncryption, PrivateFormat, PublicFormat
except ImportError:  # pragma: no cover
    Ed25519PrivateKey = None

CARDS = [{"id": "alpha", "name": "Alpha"}, {"id": "beta", "name": "Beta"}, {"id": "gamma", "name": "Gamma"}]
VERIFIED = {"linux": {"x64": ["alpha", "beta"]}, "macos": {"arm64": ["alpha"]}}
DAY = datetime(2026, 12, 4, tzinfo=timezone.utc)


class Workspace(unittest.TestCase):
    """Dati finti in una cartella temporanea: lo script legge i percorsi dai suoi nomi di modulo."""

    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        root = Path(self.dir.name)
        self.cards, self.verified, self.edition = root / "cards.json", root / "verified.json", root / "edition.json"
        self.cards.write_text(json.dumps(CARDS))
        self.verified.write_text(json.dumps(VERIFIED))
        for name, path in (("CARDS", self.cards), ("VERIFIED", self.verified), ("EDITION", self.edition), ("AUTO_CHECKED", root / "auto.json")):
            patch = mock.patch.object(tool, name, path)
            patch.start()
            self.addCleanup(patch.stop)
        self.addCleanup(self.dir.cleanup)
        self.out = root / "out"

    def build(self, today=DAY):
        edition = tool.build(self.out, today)
        return edition, (self.out / "shift-catalog-v1.json").read_bytes()


class BuildTests(Workspace):
    def test_counts_are_recomputed_from_the_listed_ids(self):
        _, data = self.build()
        document = json.loads(data)
        self.assertEqual(document["counts"], {"linux": {"x64": 2}, "macos": {"arm64": 1}})
        self.assertEqual(document["format"], 1)
        self.assertNotIn("apps", document)  # le schede non viaggiano nel file

    def test_unchanged_data_gives_the_same_file_and_sequence(self):
        first, data = self.build()
        second, again = self.build(datetime(2027, 1, 1, tzinfo=timezone.utc))
        self.assertEqual((first["sequence"], first["date"]), (second["sequence"], second["date"]))
        self.assertEqual(data, again)

    def test_changed_data_raises_the_sequence_and_the_date(self):
        first, _ = self.build()
        self.verified.write_text(json.dumps({**VERIFIED, "windows": {"x64": ["gamma"]}}))
        second, data = self.build(datetime(2026, 12, 9, tzinfo=timezone.utc))
        self.assertEqual(second["sequence"], first["sequence"] + 1)
        self.assertEqual(second["date"], "2026-12-09")
        self.assertEqual(json.loads(data)["sequence"], second["sequence"])

    def test_a_verified_id_without_a_card_or_a_duplicate_is_refused(self):
        self.verified.write_text(json.dumps({"linux": {"x64": ["alpha", "nobody"]}}))
        with self.assertRaises(tool.Refused):
            self.build()
        self.verified.write_text(json.dumps({"linux": {"x64": ["alpha", "alpha"]}}))
        with self.assertRaises(tool.Refused):
            self.build()
        self.cards.write_text(json.dumps(CARDS + [CARDS[0]]))
        with self.assertRaises(tool.Refused):
            self.build()

    def test_over_the_id_or_platform_limits_is_refused(self):
        with mock.patch.object(tool, "MAX_IDS", 1), self.assertRaises(tool.Refused):
            self.build()
        with mock.patch.object(tool, "MAX_SYSTEMS", 1), self.assertRaises(tool.Refused):
            self.build()
        with mock.patch.object(tool, "MAX_ARCHITECTURES", 0), self.assertRaises(tool.Refused):
            self.build()
        for bad in ({"Linux": {"x64": ["alpha"]}}, {"linux": {"x64": ["Alpha"]}}, {"linux": {"x64": ["al pha"]}}, {"linux": {"x" * 17: ["alpha"]}}):
            self.verified.write_text(json.dumps(bad))
            with self.assertRaises(tool.Refused, msg=str(bad)):
                self.build()
        with mock.patch.object(tool, "MAX_ID_LEN", 3), self.assertRaises(tool.Refused):
            self.build()

    def test_release_check_fails_when_the_recorded_file_hash_is_wrong(self):
        self.build()
        edition = json.loads(self.edition.read_text())
        edition["file_sha256"] = "0" * 64
        self.edition.write_text(json.dumps(edition))
        tool.check_edition()  # in una PR l'edizione non si confronta con i dati
        with self.assertRaises(tool.Refused):
            tool.check_edition(release=True)

    def test_a_pr_with_newer_data_than_the_edition_passes_and_the_release_does_not(self):
        # La regola di #344: i dati cambiano in ogni PR, l'edizione solo al rilascio. Prima questa `check` falliva e ogni PR di dati
        # doveva riscrivere `catalog-edition.json`, in conflitto con tutte le altre.
        self.build()
        tool.check_edition()
        tool.check_edition(release=True)
        self.verified.write_text(json.dumps({**VERIFIED, "windows": {"x64": ["gamma"]}}))
        tool.check_edition()
        with self.assertRaises(tool.Refused):
            tool.check_edition(release=True)

    def test_a_malformed_edition_is_refused_in_every_pr(self):
        self.build()
        good = json.loads(self.edition.read_text())
        broken = [
            {**good, "sequence": 0},
            {**good, "date": "domani"},
            {**good, "content_sha256": "xyz"},
            {**good, "v2": {**good["v2"], "date": "2001-01-01"}},
            {k: v for k, v in good.items() if k != "v2"},
        ]
        for edition in broken:
            self.edition.write_text(json.dumps(edition))
            with self.assertRaises(tool.Refused, msg=str(edition)):
                tool.check_edition()

    def test_a_data_pr_leaves_the_edition_file_alone(self):
        first, _ = self.build()
        before = self.edition.read_bytes()
        self.verified.write_text(json.dumps({**VERIFIED, "windows": {"x64": ["gamma"]}}))
        # `build` senza scrivere l'edizione (come in una PR): produce i file ma il file dell'edizione resta com'era.
        tool.build(self.out, datetime(2026, 12, 9, tzinfo=timezone.utc), write_edition=False)
        self.assertEqual(self.edition.read_bytes(), before)
        # La CLI di una PR (`build` senza --release) fa lo stesso, e quella del rilascio la riscrive.
        self.assertEqual(tool.main(["build", "--out", str(self.out)]), 0)
        self.assertEqual(self.edition.read_bytes(), before)
        self.assertEqual(tool.main(["build", "--out", str(self.out), "--release"]), 0)
        self.assertEqual(json.loads(self.edition.read_text())["sequence"], first["sequence"] + 1)

    def test_the_release_command_regenerates_and_checks_in_one_step(self):
        self.build()
        self.verified.write_text(json.dumps({**VERIFIED, "windows": {"x64": ["gamma"]}}))
        with self.assertRaises(tool.Refused):
            tool.check_edition(release=True)
        self.assertEqual(tool.main(["release", "--out", str(self.out)]), 0)
        tool.check_edition(release=True)
        # Un'edizione vecchia al rilascio è un errore, non un avviso.
        self.verified.write_text(json.dumps({**VERIFIED, "windows": {"x64": ["beta"]}}))
        self.assertEqual(tool.main(["check", "--release"]), 1)
        self.assertEqual(tool.main(["check"]), 0)


class EditionCommittedTests(Workspace):
    def test_the_edition_must_be_committed_before_signing(self):
        _, data = self.build()
        source, signed = Path(self.dir.name) / "v1.json", Path(self.dir.name) / "v1.signed"
        source.write_bytes(data)
        argv = ["sign", "--in", str(source), "--out", str(signed), "--key-env", "SHIFT_TEST_KEY"]
        with mock.patch.object(tool, "edition_committed", return_value=False):
            self.assertEqual(tool.main(argv), 1)
        self.assertFalse(signed.exists())
        # Dove non si può sapere (niente git), la firma non si blocca per questo: la blocca la chiave mancante, qui.
        with mock.patch.object(tool, "edition_committed", return_value=None), mock.patch.dict("os.environ", {}, clear=True):
            self.assertEqual(tool.main(argv), 1)

    def sign_argv(self):
        _, data = self.build()
        source, signed = Path(self.dir.name) / "v1.json", Path(self.dir.name) / "v1.signed"
        source.write_bytes(data)
        return ["sign", "--in", str(source), "--out", str(signed), "--key-env", "SHIFT_TEST_KEY"], signed

    def test_signing_is_refused_when_the_edition_is_older_than_the_data(self):
        argv, signed = self.sign_argv()
        self.verified.write_text(json.dumps({**VERIFIED, "windows": {"x64": ["gamma"]}}))
        with mock.patch.object(tool, "edition_committed", return_value=True), mock.patch.object(tool, "edition_on_main", return_value=True):
            self.assertEqual(tool.main(argv), 1)
        self.assertFalse(signed.exists())

    def test_signing_is_refused_when_the_edition_is_not_yet_on_main(self):
        argv, signed = self.sign_argv()
        with mock.patch.object(tool, "edition_committed", return_value=True), mock.patch.object(tool, "edition_on_main", return_value=False):
            self.assertEqual(tool.main(argv), 1)
        self.assertFalse(signed.exists())

    def test_signing_is_refused_when_origin_main_cannot_be_fetched(self):
        argv, signed = self.sign_argv()
        with mock.patch.object(tool, "edition_committed", return_value=True), mock.patch.object(tool, "edition_on_main", return_value=True), \
                mock.patch.object(tool, "fetch_main", return_value=False) as fetch:
            self.assertEqual(tool.main(argv), 1)
        fetch.assert_called_once()
        self.assertFalse(signed.exists())

    def test_the_fetch_before_signing_never_sees_the_private_key(self):
        """The fetch runs ssh, credential helpers and hooks: the catalog key must not reach them. A stand-in git records
        whether it saw the key variable, so the test fails if the fetch inherits it, and also if the fetch never ran."""
        root = Path(self.dir.name)
        bin_dir, seen = root / "bin", root / "seen"
        bin_dir.mkdir()
        fake_git = bin_dir / "git"
        fake_git.write_text('#!/bin/sh\nif [ -n "${SHIFT_TEST_KEY+set}" ]; then echo key > "$SEEN"; else echo clean > "$SEEN"; fi\n')
        fake_git.chmod(0o755)
        environment = {"PATH": f"{bin_dir}:{os.environ.get('PATH', '')}", "SEEN": str(seen), "SHIFT_TEST_KEY": "made-up-key"}
        with mock.patch.dict("os.environ", environment):
            self.assertTrue(tool.fetch_main(root, hidden=("SHIFT_TEST_KEY",)))
            self.assertEqual(seen.read_text().strip(), "clean")
            self.assertTrue(tool.fetch_main(root))
            self.assertEqual(seen.read_text().strip(), "key", "without hiding it, the stand-in sees the variable")

    def test_signing_hides_its_key_variable_from_the_fetch(self):
        argv, signed = self.sign_argv()
        with mock.patch.object(tool, "edition_committed", return_value=True), mock.patch.object(tool, "edition_on_main", return_value=True), \
                mock.patch.object(tool, "fetch_main", return_value=False) as fetch:
            self.assertEqual(tool.main(argv), 1)
        self.assertEqual(fetch.call_args.kwargs.get("hidden"), ("SHIFT_TEST_KEY",))
        self.assertFalse(signed.exists())

    def test_the_release_check_reads_the_built_commit_not_the_folder(self):
        """#369: an edition fresh in the folder does not hide a stale edition in the commit the packages were built from."""
        import subprocess

        root = Path(self.dir.name)
        git = lambda *args: subprocess.run(["git", "-C", str(root), *args], check=True, capture_output=True, text=True).stdout.strip()
        git("init", "-q")
        git("config", "user.email", "test@example.invalid")
        git("config", "user.name", "Test")
        self.build()
        self.verified.write_text(json.dumps({**VERIFIED, "windows": {"x64": ["gamma"]}}))
        git("add", "-A")
        git("commit", "-q", "-m", "lists newer than the edition")
        stale = git("rev-parse", "HEAD")
        self.build()  # the folder now has a fresh edition, not committed
        tool.check_edition(release=True)
        with self.assertRaises(tool.Refused):
            tool.check_edition_at(stale, root)
        git("add", "-A")
        git("commit", "-q", "-m", "fresh edition")
        self.assertEqual(tool.check_edition_at("HEAD", root), git("rev-parse", "HEAD"))
        with self.assertRaises(tool.Refused):
            tool.check_edition_at("0" * 40, root)

    def test_the_edition_on_main_is_the_one_in_origin_main(self):
        def git(shown, found=True):
            def run(command, **kwargs):
                if "--is-inside-work-tree" in command:
                    return mock.Mock(returncode=0, stdout="true\n")
                if "--show-toplevel" in command:
                    return mock.Mock(returncode=0, stdout=str(self.edition.parent) + "\n")
                return mock.Mock(returncode=0 if found else 128, stdout=shown)

            return mock.patch.object(tool.subprocess, "run", side_effect=run)

        self.edition.write_bytes(b'{"sequence": 3}\n')
        with git(b'{"sequence": 3}\n'):
            self.assertIs(tool.edition_on_main(), True)
        with git(b'{"sequence": 2}\n'):
            self.assertIs(tool.edition_on_main(), False)
        with git(b"", found=False):  # no origin/main: not known to be on main
            self.assertIs(tool.edition_on_main(), False)
        with mock.patch.object(tool.subprocess, "run", return_value=mock.Mock(returncode=128, stdout="")):
            self.assertIsNone(tool.edition_on_main())

    def test_a_modified_or_untracked_edition_is_not_committed(self):
        def git(modified, tracked=True):
            def run(command, **kwargs):
                if "rev-parse" in command:
                    return mock.Mock(returncode=0, stdout="true\n")
                if "ls-files" in command:
                    return mock.Mock(returncode=0 if tracked else 1, stdout="")
                return mock.Mock(returncode=0, stdout=" M catalog-edition.json\n" if modified else "")

            return mock.patch.object(tool.subprocess, "run", side_effect=run)

        with git(modified=False):
            self.assertIs(tool.edition_committed(), True)
        with git(modified=True):
            self.assertIs(tool.edition_committed(), False)
        with git(modified=False, tracked=False):
            self.assertIs(tool.edition_committed(), False)
        with mock.patch.object(tool.subprocess, "run", return_value=mock.Mock(returncode=128, stdout="")):
            self.assertIsNone(tool.edition_committed())


class CardsFileTests(Workspace):
    """Il v2 (#81): schede nel file, il v1 intatto per la 0.22.0."""

    def setUp(self):
        super().setUp()
        self.cards.write_text(json.dumps([{**card, "functions": {"compare": []}, "description": {"it": "a", "en": "b"}} for card in CARDS]))

    def build_v2(self, today=DAY):
        edition = tool.build(self.out, today)
        return edition, (self.out / "shift-catalog-v2.json").read_bytes()

    def test_the_v2_carries_the_cards_without_the_data_that_stays_built_in(self):
        edition, data = self.build_v2()
        document = json.loads(data)
        self.assertEqual((document["format"], document["card_count"]), (2, 3))
        self.assertEqual([card["id"] for card in document["cards"]], ["alpha", "beta", "gamma"])
        self.assertTrue(all("functions" not in card for card in document["cards"]))
        self.assertEqual(document["sequence"], 2026120401)
        self.assertEqual(document["date"], "2026-12-04")
        self.assertEqual(document["sequence"] // 100, int(document["date"].replace("-", "")))
        self.assertEqual(edition["v2"]["sequence"], document["sequence"])

    def test_the_v2_carries_automatic_checks_and_the_v1_never_does(self):
        # gamma non è provata su linux/x64 (lo sono alpha e beta): può avere un esito.
        import controllo_automatico

        auto = {"linux": {"x64": {"gamma": {"date": "2026-12-04", "tag": "v1.0", "asset": "g.AppImage", "kind": "AppImage",
                                            "sha256": "a" * 64, "size": 10, "source": "digest", "sample": controllo_automatico.in_sample("gamma")}}}}
        Path(self.dir.name, "auto.json").write_text(json.dumps(auto))
        _, data = self.build_v2()
        self.assertEqual(json.loads(data)["auto_checked"], auto)
        _, v1 = self.build()
        self.assertNotIn("auto_checked", json.loads(v1))
        auto["linux"]["x64"]["gamma"]["kind"] = "Deb"
        Path(self.dir.name, "auto.json").write_text(json.dumps(auto))
        with self.assertRaises(tool.Refused):
            self.build_v2()

    def test_the_v1_file_does_not_change_when_only_cards_change(self):
        _, v1 = self.build()
        first = json.loads(self.edition.read_text())
        self.cards.write_text(json.dumps([{**card, "description": {"it": "nuova", "en": "new"}} for card in CARDS]))
        second_edition, v1_again = self.build(datetime(2026, 12, 9, tzinfo=timezone.utc))
        self.assertEqual(v1, v1_again, "la 0.22.0 non deve accorgersi di niente")
        for key in ("sequence", "date", "content_sha256", "file_sha256"):
            self.assertEqual(first[key], second_edition[key], key)
        self.assertGreater(second_edition["v2"]["sequence"], first["v2"]["sequence"])

    def test_the_v2_sequence_rises_by_one_in_a_day_and_restarts_on_a_new_day(self):
        first, _ = self.build_v2()
        self.cards.write_text(json.dumps(CARDS + [{"id": "delta", "name": "Delta"}]))
        second, _ = self.build_v2()
        self.assertEqual(second["v2"]["sequence"], first["v2"]["sequence"] + 1)
        self.cards.write_text(json.dumps(CARDS))
        third, data = self.build_v2(datetime(2026, 12, 9, tzinfo=timezone.utc))
        self.assertEqual((third["v2"]["sequence"], third["v2"]["date"]), (2026120901, "2026-12-09"))
        self.assertEqual(json.loads(data)["date"], "2026-12-09")

    def test_unchanged_data_gives_the_same_v2_file(self):
        _, first = self.build_v2()
        _, again = self.build_v2(datetime(2027, 1, 1, tzinfo=timezone.utc))
        self.assertEqual(first, again)

    def test_duplicate_card_ids_odd_ids_or_too_many_cards_are_refused(self):
        for bad in (CARDS + [CARDS[0]], [{"id": "Bad Id", "name": "x"}], [{"id": "a", "name": "x"}]):
            self.cards.write_text(json.dumps(bad))
            with self.assertRaises(tool.Refused, msg=str(bad)), mock.patch.object(tool, "check_inputs"):
                self.build_v2()
        self.cards.write_text(json.dumps(CARDS))
        with mock.patch.object(tool, "MAX_CARDS", 2), self.assertRaises(tool.Refused):
            self.build_v2()

    def test_a_key_repeated_inside_an_object_is_refused(self):
        self.cards.write_text('[{"id":"alpha","name":"A","name":"B"}]')
        with self.assertRaises(tool.Refused):
            self.build_v2()

    def test_check_asks_for_the_v2_edition_only_at_release(self):
        self.build_v2()
        tool.check_edition()
        tool.check_edition(release=True)
        self.cards.write_text(json.dumps([{**card, "description": {"it": "cambiata", "en": "changed"}} for card in CARDS]))
        tool.check_edition()  # ogni giorno cambiano le schede: la CI non chiede una nuova edizione
        with self.assertRaises(tool.Refused):
            tool.check_edition(release=True)

    def test_the_v2_over_the_cap_is_not_written(self):
        with mock.patch.object(tool, "MAX_BYTES", 400), self.assertRaises(tool.Refused):
            self.build_v2()


@unittest.skipIf(Ed25519PrivateKey is None, "serve il pacchetto cryptography")
class SigningV2Tests(CardsFileTests):
    def setUp(self):
        super().setUp()
        self.key = Ed25519PrivateKey.generate()
        self.public = self.key.public_key().public_bytes(Encoding.PEM, PublicFormat.SubjectPublicKeyInfo)
        patch = mock.patch.object(tool, "utc_today", return_value=DAY.date())
        patch.start()
        self.addCleanup(patch.stop)

    def test_the_v2_is_signed_and_verified_like_the_v1(self):
        _, data = self.build_v2()
        signed = tool.sign(data, self.key, self.public)
        self.assertEqual(signed.partition(b"\n")[2], data)
        tool.verify(signed, self.public)

    def test_signing_is_refused_when_the_cards_or_the_numbers_do_not_match_the_data(self):
        _, data = self.build_v2()
        document = json.loads(data)
        for change in (
            lambda d: d.update(card_count=9),
            lambda d: d["cards"][0].update(name="Altro"),
            lambda d: d.update(sequence=d["sequence"] + 1),
            lambda d: d.update(date="2026-12-05"),
            lambda d: d["cards"].append({"id": "extra", "name": "Extra"}),
        ):
            edited = json.loads(json.dumps(document))
            change(edited)
            with self.assertRaises(tool.Refused):
                tool.sign(json.dumps(edited).encode(), self.key, self.public)

    def test_a_date_after_tomorrow_is_refused(self):
        _, data = self.build_v2(datetime(2026, 12, 20, tzinfo=timezone.utc))
        with self.assertRaises(tool.Refused):
            tool.sign(data, self.key, self.public)


@unittest.skipIf(Ed25519PrivateKey is None, "serve il pacchetto cryptography")
class SigningTests(Workspace):
    def setUp(self):
        super().setUp()
        self.key = Ed25519PrivateKey.generate()  # chiave di prova: nasce e muore nel test
        self.pem = self.key.private_bytes(Encoding.PEM, PrivateFormat.PKCS8, NoEncryption())
        self.public = self.key.public_key().public_bytes(Encoding.PEM, PublicFormat.SubjectPublicKeyInfo)
        self.signed = lambda data: tool.sign(data, self.key, self.public)

    def test_signed_file_is_a_signature_line_then_the_exact_bytes(self):
        _, data = self.build()
        signed = self.signed(data)
        line, _, body = signed.partition(b"\n")
        self.assertEqual(len(base64.b64decode(line)), 64)
        self.assertEqual(body, data)
        tool.verify(signed, self.public)

    def test_signing_is_refused_when_counts_do_not_match(self):
        _, data = self.build()
        document = json.loads(data)
        document["counts"]["linux"]["x64"] = 3
        with self.assertRaises(tool.Refused):
            self.signed(json.dumps(document).encode())
        with self.assertRaises(tool.Refused):
            self.signed(data + b" ")  # byte diversi da quelli dell'edizione

    def test_signing_is_refused_when_the_file_is_not_the_current_edition(self):
        _, data = self.build()
        document = json.loads(data)
        document["sequence"] += 5
        with self.assertRaises(tool.Refused):
            self.signed(json.dumps(document).encode())

    def test_a_changed_byte_or_another_key_fails_verification(self):
        from cryptography.exceptions import InvalidSignature

        _, data = self.build()
        signed = self.signed(data)
        with self.assertRaises(InvalidSignature):
            tool.verify(signed + b" ", self.public)
        other = Ed25519PrivateKey.generate().public_key().public_bytes(Encoding.PEM, PublicFormat.SubjectPublicKeyInfo)
        with self.assertRaises(InvalidSignature):
            tool.verify(signed, other)
        with self.assertRaises(tool.Refused):
            tool.verify(data, self.public)  # senza riga di firma

    def test_signing_is_refused_with_the_wrong_key_or_while_no_public_key_is_configured(self):
        _, data = self.build()
        other = Ed25519PrivateKey.generate()
        with self.assertRaises(tool.Refused):
            tool.sign(data, other, self.public)
        with self.assertRaises(tool.Refused):
            tool.sign(data, self.key, b"nota: nessuna chiave ancora")

    def test_a_signature_line_that_is_not_strict_base64_is_refused(self):
        _, data = self.build()
        line, _, body = self.signed(data).partition(b"\n")
        from cryptography.exceptions import InvalidSignature

        with self.assertRaises((tool.Refused, InvalidSignature, ValueError)):
            tool.verify(line + b"!!\n" + body, self.public)

    def test_the_key_comes_from_the_environment_only(self):
        with mock.patch.dict("os.environ", {"SHIFT_TEST_KEY": self.pem.decode()}):
            self.assertIsNotNone(tool.private_key("SHIFT_TEST_KEY"))
        with mock.patch.dict("os.environ", {}, clear=True), self.assertRaises(tool.Refused):
            tool.private_key("SHIFT_TEST_KEY")


class RealDataTests(unittest.TestCase):
    def test_the_committed_edition_is_well_formed_and_at_release_matches_the_data(self):
        # In una PR l'edizione può essere più vecchia dei dati (si rigenera solo al rilascio: #344). Con SHIFT_CATALOG_RELEASE=1, che il
        # rilascio imposta, deve coincidere: altrimenti il rilascio si ferma qui.
        tool.check_edition(release=os.environ.get("SHIFT_CATALOG_RELEASE") == "1")

    def test_the_repository_data_passes_the_input_checks(self):
        tool.check_inputs(tool.read_json(tool.CARDS), tool.read_json(tool.VERIFIED))


if __name__ == "__main__":
    unittest.main()
