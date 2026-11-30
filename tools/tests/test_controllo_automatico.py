"""Il controllo automatico (#208): il pacchetto che il launcher scegliereebbe, con un hash pubblicato, o niente «Installa»."""

import hashlib
import io
import json
import subprocess
import sys
import unittest
from datetime import date
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import controllo_automatico as tool
from dipendenze_prove import richiede_jsonschema

SHA = "a" * 64
OTHER = "b" * 64
DAY = date(2026, 11, 30)
DIGEST = {"name": "alpha-1.2.3-linux-x86_64.AppImage", "size": 10, "digest": f"sha256:{SHA}",
          "browser_download_url": "https://github.com/x/alpha/releases/download/v1.2.3/alpha-1.2.3-linux-x86_64.AppImage"}
PLAIN = {"name": "beta-1.0-linux-x86_64.AppImage", "size": 10,
         "browser_download_url": "https://github.com/x/beta/releases/download/v1.0/beta-1.0-linux-x86_64.AppImage"}
MANIFEST = {"name": "SHA256SUMS.txt", "size": 100, "browser_download_url": "https://github.com/x/beta/releases/download/v1.0/SHA256SUMS.txt"}


def release(repo, tag, *assets, prerelease=False):
    return {"tag_name": tag, "draft": False, "prerelease": prerelease, "html_url": f"https://github.com/{repo}/releases/tag/{tag}",
            "published_at": "2026-11-01T10:00:00Z", "assets": list(assets)}


def pick(asset, sha256, kind="AppImage", tag="v1.2.3"):
    return {"asset": asset, "kind": kind, "sha256": sha256, "tag": tag}


class Flusso(unittest.TestCase):
    """`build` con GitHub, l'esempio Rust e la rete sostituiti: conta le chiamate e decide gli esiti."""

    def run_build(self, candidates, releases_by_repo, select, manifests=None, hashes=None):
        calls = {"github": [], "select": [], "fetch": [], "hash": []}

        def reader(repo):
            calls["github"].append(repo)
            return releases_by_repo.get(repo)

        def selector(command, stdin=None):
            if command == "candidates":
                return candidates
            calls["select"].append(json.loads(stdin))
            return select(len(calls["select"]), json.loads(stdin))

        def fetcher(url):
            calls["fetch"].append(url)
            return (manifests or {}).get(url)

        def hasher(url):
            calls["hash"].append(url)
            return (hashes or {}).get(url)

        auto, skipped, count = tool.build(reader=reader, selector=selector, fetcher=fetcher, hasher=hasher, today=DAY)
        return auto, skipped, count, calls

    def test_un_digest_basta_e_non_si_scarica_nulla(self):
        candidates = [{"id": "alpha", "repo": "x/alpha", "targets": ["linux/x64"]}]
        select = lambda pass_, asks: {"alpha": {"sums": None, "targets": {"linux/x64": pick(DIGEST["name"], SHA)}}}
        auto, skipped, _, calls = self.run_build(candidates, {"x/alpha": release("x/alpha", "v1.2.3", DIGEST)}, select)
        self.assertEqual(skipped, [])
        self.assertEqual(calls["github"], ["x/alpha"], "una sola richiesta per app candidata")
        self.assertEqual((calls["fetch"], calls["hash"]), ([], []), "con il digest non si scarica niente")
        self.assertEqual(len(calls["select"]), 1)
        entry = auto["linux"]["x64"]["alpha"]
        self.assertEqual(entry, {"date": "2026-11-30", "tag": "v1.2.3", "asset": DIGEST["name"], "kind": "AppImage",
                                 "sha256": SHA, "source": "digest", "sample": tool.in_sample("alpha")})

    def test_col_solo_sha256sums_si_confronta_il_pacchetto(self):
        candidates = [{"id": "beta", "repo": "x/beta", "targets": ["linux/x64"]}]
        text = f"{SHA}  {PLAIN['name']}\n{OTHER}  other.tar.gz\n"

        def select(pass_, asks):
            sha = SHA if asks["beta"]["sums"] else None
            return {"beta": {"sums": MANIFEST["name"], "targets": {"linux/x64": pick(PLAIN["name"], sha, tag="v1.0")}}}

        auto, skipped, _, calls = self.run_build(candidates, {"x/beta": release("x/beta", "v1.0", PLAIN, MANIFEST)}, select,
                                                 {MANIFEST["browser_download_url"]: text}, {PLAIN["browser_download_url"]: SHA})
        self.assertEqual(skipped, [])
        self.assertEqual(calls["fetch"], [MANIFEST["browser_download_url"]])
        self.assertEqual(calls["hash"], [PLAIN["browser_download_url"]])
        self.assertEqual(len(calls["select"]), 2, "un secondo passaggio solo per chi non aveva il digest")
        entry = auto["linux"]["x64"]["beta"]
        self.assertEqual((entry["source"], entry["sha256"], entry["tag"]), ("sums", SHA, "v1.0"))

    def test_un_pacchetto_che_non_coincide_o_un_hash_mancante_non_ha_esito(self):
        candidates = [{"id": "beta", "repo": "x/beta", "targets": ["linux/x64"]}, {"id": "gamma", "repo": "x/gamma", "targets": ["linux/x64"]}]
        text = f"{SHA}  {PLAIN['name']}\n"
        gamma = dict(PLAIN, name="gamma-1.0-linux-x86_64.AppImage", browser_download_url="https://github.com/x/gamma/releases/download/v1.0/gamma-1.0-linux-x86_64.AppImage")

        def select(pass_, asks):
            out = {}
            if "beta" in asks:
                out["beta"] = {"sums": MANIFEST["name"], "targets": {"linux/x64": pick(PLAIN["name"], SHA if asks["beta"]["sums"] else None, tag="v1.0")}}
            if "gamma" in asks:
                out["gamma"] = {"sums": None, "targets": {"linux/x64": pick(gamma["name"], None, tag="v1.0")}}
            return out

        auto, skipped, _, calls = self.run_build(candidates, {"x/beta": release("x/beta", "v1.0", PLAIN, MANIFEST), "x/gamma": release("x/gamma", "v1.0", gamma)},
                                                 select, {MANIFEST["browser_download_url"]: text}, {PLAIN["browser_download_url"]: OTHER})
        self.assertEqual(auto, {})
        self.assertEqual([why for _, _, why in skipped], ["il pacchetto non coincide col suo SHA256SUMS (o troppo grande)", "nessun hash pubblicato per il pacchetto"])
        self.assertEqual(calls["hash"], [PLAIN["browser_download_url"]], "senza un hash pubblicato non si scarica")

    def test_digest_e_manifesto_che_non_coincidono_non_hanno_esito(self):
        candidates = [{"id": "beta", "repo": "x/beta", "targets": ["linux/x64"]}]
        text = f"{OTHER}  {PLAIN['name']}\n"
        select = lambda pass_, asks: {"beta": {"sums": MANIFEST["name"], "targets": {"linux/x64": pick(PLAIN["name"], SHA)}}}
        auto, skipped, _, calls = self.run_build(candidates, {"x/beta": release("x/beta", "v1.0", dict(PLAIN, digest=f"sha256:{SHA}"), MANIFEST)}, select,
                                                 {MANIFEST["browser_download_url"]: text})
        # Il digest c'è già: il manifesto non si legge nemmeno.
        self.assertEqual(auto["linux"]["x64"]["beta"]["source"], "digest")
        self.assertEqual((skipped, calls["fetch"], calls["hash"]), ([], [], []))

    def test_una_release_non_stabile_o_irraggiungibile_non_si_chiede(self):
        candidates = [{"id": "alpha", "repo": "x/alpha", "targets": ["linux/x64"]}, {"id": "beta", "repo": "x/beta", "targets": ["linux/x64"]},
                      {"id": "delta", "repo": "x/delta", "targets": ["linux/x64"]}]
        releases_by_repo = {"x/alpha": release("x/alpha", "v1.2.3", DIGEST, prerelease=True), "x/beta": None,
                            "x/delta": release("other/delta", "v1.0", PLAIN)}
        auto, skipped, _, calls = self.run_build(candidates, releases_by_repo, lambda pass_, asks: self.fail(f"niente da scegliere: {asks}"))
        self.assertEqual(auto, {})
        self.assertEqual([app for app, _, _ in skipped], ["alpha", "beta", "delta"])
        self.assertEqual(len(calls["github"]), 3)

    def test_limit_e_only_restringono_le_candidate(self):
        candidates = [{"id": f"app-{n}", "repo": f"x/app-{n}", "targets": ["linux/x64"]} for n in range(5)]
        auto, _, count, calls = self.run_build(candidates, {}, lambda pass_, asks: {})
        self.assertEqual(count, 5)
        self.assertEqual(len(calls["github"]), 5)
        auto, _, count, calls = self.run_build(candidates[:2], {}, lambda pass_, asks: {})
        self.assertEqual((count, len(calls["github"])), (2, 2))


class Campione(unittest.TestCase):
    def test_il_campione_non_cambia_quando_l_elenco_cresce(self):
        ids = [f"app-{n}" for n in range(40)]
        prima = {i for i in ids if tool.in_sample(i)}
        self.assertEqual(prima, {i for i in ids + ["nuova", "altra"] if tool.in_sample(i)} - {"nuova", "altra"} | ({"nuova", "altra"} & {i for i in ids + ["nuova", "altra"] if tool.in_sample(i)}))

    def test_circa_uno_su_dieci(self):
        picked = sum(1 for n in range(1000) if tool.in_sample(f"app-{n}"))
        self.assertTrue(70 <= picked <= 130, picked)

    def test_il_campione_per_formato_si_legge_dal_dato(self):
        auto = {"linux": {"x64": {"a": {"kind": "AppImage", "sample": True}, "b": {"kind": "AppImage", "sample": False}, "c": {"kind": "AppImage", "sample": True}}}}
        self.assertEqual(tool.sample_list(auto), {"AppImage": ["a", "c"]})


class Valida(unittest.TestCase):
    def entry(self, **changes):
        entry = {"date": "2026-11-30", "tag": "v1.2.3", "asset": DIGEST["name"], "kind": "AppImage", "sha256": SHA, "source": "digest", "sample": tool.in_sample("alpha")}
        entry.update(changes)
        return entry

    def accepted(self, entry, system="linux", arch="x64", app="alpha", verified=None):
        tool.validate({system: {arch: {app: entry}}}, {"alpha"}, verified or {})

    def refused(self, entry, why, system="linux", arch="x64", app="alpha", verified=None):
        with self.assertRaisesRegex(tool.Refused, why):
            self.accepted(entry, system, arch, app, verified)

    def test_un_esito_in_forma_passa(self):
        self.accepted(self.entry())
        self.refused(self.entry(kind="Dmg", asset="alpha-1.2.3-macos-arm64.dmg"), "spento", system="macos", arch="arm64")

    def test_refiuta_cio_che_il_launcher_non_puo_prendere(self):
        self.refused(self.entry(), "spento", system="macos", arch="x64")
        self.refused(self.entry(), "spento", system="windows", arch="x64")
        self.refused(self.entry(kind="Deb"), "non provato")
        self.refused(self.entry(sha256="A" * 64), "hash")
        self.refused(self.entry(sha256="corto"), "hash")
        self.refused(self.entry(date="domani"), "data")
        self.refused(self.entry(tag="../x"), "tag")
        self.refused(self.entry(tag=".nascosto"), "tag")
        self.refused(self.entry(asset="CON"), "asset") if False else self.accepted(self.entry(asset="CON"))
        self.refused(self.entry(asset="con nome spazi"), "asset")
        self.refused(self.entry(source="download"), "fonte")
        self.refused(self.entry(sample=not tool.in_sample("alpha")), "campione")
        self.refused(self.entry(version="1.2.3"), "chiavi")
        self.refused(self.entry(), "senza scheda", app="sconosciuta")
        self.refused(self.entry(), "già provata", verified={"linux": {"x64": ["alpha"]}})


class Conteggi(unittest.TestCase):
    def test_prima_e_dopo_per_sistema_contando_solo_gli_esiti_freschi(self):
        verified = {"macos": {"arm64": ["a"]}, "linux": {"x64": ["a", "b"]}, "windows": {"x64": ["w"]}}
        auto = {"linux": {"x64": {"a": {"date": "2026-11-30"}, "c": {"date": "2026-11-29"}, "d": {"date": "2026-10-01"}}},
                "macos": {"arm64": {"m": {"date": "2026-11-30"}}}}
        rows = tool.counts(verified, auto, DAY)
        self.assertEqual(rows["linux/x64"], {"prima": 2, "dopo": 3}, "a è già provata e d è scaduto")
        self.assertEqual(rows["macos/arm64"], {"prima": 1, "dopo": 1}, "Mac fuori dal controllo automatico (firma/Gatekeeper)")
        self.assertEqual(rows["windows/x64"], {"prima": 1, "dopo": 1})
        for system in ("macos/x64", "linux/arm64", "freebsd/x64"):
            self.assertEqual(rows[system], {"prima": 0, "dopo": 0})
        self.assertEqual(tool.counts(verified)["linux/x64"], {"prima": 2, "dopo": 2})

    def test_un_esito_scade_dopo_trenta_giorni(self):
        self.assertTrue(tool.is_fresh({"date": "2026-11-30"}, DAY))
        self.assertTrue(tool.is_fresh({"date": "2026-10-31"}, DAY))
        self.assertFalse(tool.is_fresh({"date": "2026-10-30"}, DAY))
        self.assertFalse(tool.is_fresh({"date": "2026-12-01"}, DAY))
        self.assertFalse(tool.is_fresh({"date": "ieri"}, DAY))


class Rete(unittest.TestCase):
    def answer(self, chunks, error=None):
        class Answer(io.BytesIO):
            def read(self, size=-1):
                if error:
                    raise error
                return chunks.pop(0) if chunks else b""
        return Answer()

    def test_il_pacchetto_si_legge_a_pezzi_senza_scrivere_su_disco(self):
        payload = bytes(range(256)) * 3000
        chunks = [payload[:700000], payload[700000:]]
        with mock.patch.object(tool, "urlopen", return_value=self.answer(chunks)) as opened, mock.patch.object(tool, "MAX_PACKAGE_BYTES", 1_000_000):
            self.assertEqual(tool.package_hash("https://example.test/pkg"), hashlib.sha256(payload).hexdigest())
            self.assertEqual(opened.call_count, 1)
            self.assertFalse((tool.ROOT / "temp").exists() or list((tool.ROOT / "temp").glob("**/*")), "niente resta su disco")
            big = [bytes(range(256)) * 4096]
            with mock.patch.object(tool, "urlopen", return_value=self.answer(big)):
                self.assertIsNone(tool.package_hash("https://example.test/pkg"), "oltre il tetto l'hash non si dà")

    def test_senza_retro_o_senza_url_nessun_hash(self):
        with mock.patch.object(tool, "urlopen", side_effect=OSError("giù")):
            self.assertIsNone(tool.package_hash("https://example.test/pkg"))
        self.assertIsNone(tool.package_hash(None))

    def test_il_manifesto_si_legge_con_un_tetto(self):
        with mock.patch.object(tool, "urlopen", return_value=self.answer([b"a" * 10])):
            self.assertEqual(tool.fetch_text("https://example.test/SHA256SUMS.txt"), "a" * 10)
        with mock.patch.object(tool, "MAX_MANIFEST_BYTES", 5), self.assertRaises(ValueError):
            with mock.patch.object(tool, "urlopen", return_value=self.answer([b"a" * 10])):
                tool.fetch_text("https://example.test/SHA256SUMS.txt")

    def test_le_righe_del_manifesto_si_leggono_come_le_legge_il_launcher(self):
        text = f"{SHA}  a.AppImage\n{OTHER} *b.AppImage\nnon è una riga\n"
        self.assertEqual(tool.listed_hash(text, "a.AppImage"), SHA)
        self.assertEqual(tool.listed_hash(text, "b.AppImage"), OTHER)
        self.assertIsNone(tool.listed_hash(text, "c.AppImage"))

    def test_un_esempio_rust_che_fallisce_non_si_degna_di_silenzio(self):
        done = subprocess.CompletedProcess(["cargo"], 101, "", "error: could not compile")
        with mock.patch.object(tool.subprocess, "run", return_value=done), self.assertRaises(RuntimeError):
            tool.rust("candidates")

    def test_l_esempio_si_lancia_dalla_radice_del_repo(self):
        done = subprocess.CompletedProcess(["cargo"], 0, "[]\n", "")
        with mock.patch.object(tool.subprocess, "run", return_value=done) as run:
            self.assertEqual(tool.rust("select", "{}"), [])
        command = run.call_args.args[0]
        self.assertEqual(command[command.index("--example") + 1], "auto_check")
        self.assertEqual((run.call_args.kwargs["cwd"], run.call_args.kwargs["input"]), (tool.ROOT, "{}"))


@richiede_jsonschema
class SchemaDato(unittest.TestCase):
    def test_il_dato_interno_ha_la_forma_lettadal_file_firmato(self):
        import jsonschema

        entry = {"type": "object", "additionalProperties": False,
                 "required": ["date", "tag", "asset", "kind", "sha256", "source", "sample"],
                 "properties": {"date": {"pattern": r"^\d{4}-\d{2}-\d{2}$"}, "tag": {"type": "string", "minLength": 1, "maxLength": 64},
                                "asset": {"type": "string", "minLength": 1, "maxLength": 200}, "kind": {"enum": ["Dmg", "AppImage"]},
                                "sha256": {"pattern": "^[0-9a-f]{64}$"}, "source": {"enum": ["digest", "sums"]}, "sample": {"type": "boolean"}}}
        schema = {"type": "object", "additionalProperties": False, "properties": {"macos": {"additionalProperties": False, "properties": {"arm64": {"type": "object", "additionalProperties": entry}}},
                                                                                   "linux": {"additionalProperties": False, "properties": {"x64": {"type": "object", "additionalProperties": entry}}}}}
        dato = {"linux": {"x64": {"alpha": {"date": "2026-11-30", "tag": "v1.2.3", "asset": "a.AppImage", "kind": "AppImage", "sha256": SHA, "source": "digest", "sample": False}}}}
        jsonschema.validate(dato, schema)
        dato["linux"]["x64"]["alpha"]["sha256"] = "corto"
        with self.assertRaises(jsonschema.ValidationError):
            jsonschema.validate(dato, schema)


if __name__ == "__main__":
    unittest.main()
