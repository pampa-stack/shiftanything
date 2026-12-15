"""packaging/check-update-channel.py stops a package whose launcher cannot update itself (0.30.0-0.30.2)."""
import base64
import hashlib
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "packaging" / "check-update-channel.py"
PACKAGING = ROOT / "packaging"
ENDPOINT_FILE = ROOT / "packaging" / "updater-endpoint.txt"
ENDPOINT = ENDPOINT_FILE.read_bytes().strip()
KEY = (ROOT / "packaging" / "updater-public-key.txt").read_bytes().strip()
APP_NAME = "Sh*ftAnything.app"

UPDATER_SCRIPT = PACKAGING / "package-tauri-updater.sh"
RELEASE_DMG = PACKAGING / "macos" / "release-dmg.sh"


def expected_channel(endpoint: bytes = ENDPOINT, key: bytes = KEY) -> str:
    """L'indirizzo atteso dal launcher: endpoint con latest.json -> latest-<ID chiave>.json (#724)."""
    lines = base64.b64decode(key.strip(), validate=True).decode("utf-8").splitlines()
    record = base64.b64decode(lines[1], validate=True)
    key_id = record[2:10][::-1].hex().upper()
    return endpoint.decode("utf-8").replace("latest.json", f"latest-{key_id}.json")


def run_bash_harness(preamble: str, fragment: str, env_extra: dict | None = None) -> subprocess.CompletedProcess:
    """Esegue un frammento VERO di script dentro un harness bash con finti per gli esterni."""
    with tempfile.TemporaryDirectory() as folder:
        harness = Path(folder, "harness.sh")
        harness.write_text(preamble + fragment, encoding="utf-8")
        env = {**os.environ, **(env_extra or {})}
        return subprocess.run(["bash", str(harness)], capture_output=True, text=True, env=env)


class CheckUpdateChannel(unittest.TestCase):
    def run_on(self, *contents: bytes) -> subprocess.CompletedProcess:
        with tempfile.TemporaryDirectory() as folder:
            paths = []
            for number, content in enumerate(contents):
                path = Path(folder, f"launcher-{number}")
                path.write_bytes(b"\x7fELF padding " + content + b" more code")
                paths.append(str(path))
            return subprocess.run([sys.executable, str(SCRIPT), *paths], capture_output=True, text=True)

    def test_a_launcher_with_address_and_key_passes(self):
        self.assertEqual(self.run_on(ENDPOINT + b"\0" + KEY).returncode, 0)

    def test_a_launcher_built_without_the_two_variables_is_stopped(self):
        result = self.run_on(b"no channel compiled in")
        self.assertEqual(result.returncode, 1)
        self.assertIn("never update", result.stderr)

    def test_the_address_alone_or_the_key_alone_is_not_enough(self):
        self.assertEqual(self.run_on(ENDPOINT).returncode, 1)
        self.assertEqual(self.run_on(KEY).returncode, 1)

    def test_another_key_is_stopped(self):
        other = KEY[:-8] + (b"AAAAAAAA" if not KEY.endswith(b"AAAAAAAA") else b"BBBBBBBB")
        self.assertEqual(self.run_on(ENDPOINT + other).returncode, 1)

    def test_one_bad_launcher_among_good_ones_stops_the_whole_package(self):
        self.assertEqual(self.run_on(ENDPOINT + KEY, b"nothing", ENDPOINT + KEY).returncode, 1)

    def test_endpoint_in_posto_unico(self):
        # #724.4: l'indirizzo sta in packaging/updater-endpoint.txt, letto dallo script.
        text = SCRIPT.read_text(encoding="utf-8")
        self.assertIn("updater-endpoint.txt", text)
        self.assertTrue(ENDPOINT_FILE.is_file())
        file_bytes = ENDPOINT_FILE.read_bytes().strip()
        self.assertTrue(file_bytes.startswith(b"https://"))
        self.assertTrue(file_bytes.endswith(b"/latest.json"))
        self.assertNotIn("https://github.com/pampa-stack/shiftanything/releases/latest/download/latest.json", text)

    def updater_fragment(self) -> str:
        # Il frammento VERO di package-tauri-updater.sh che calcola l'indirizzo atteso,
        # esegue il launcher montato e confronta: se cambia, il test lo segue (#731).
        sh = UPDATER_SCRIPT.read_text(encoding="utf-8")
        start = sh.index('expected_channel="$(python3')
        end_marker = "printf 'PASS macOS app update channel"
        end = sh.index(end_marker, start) + len(end_marker)
        end = sh.index("\n", end)
        return sh[start:end] + "\n"

    def run_updater_fragment(self, launcher_stdout: str, launcher_exit: int, key: str) -> subprocess.CompletedProcess:
        # Finti per gli esterni: il launcher montato è uno script che stampa/esce come deciso;
        # il calcolo dell'indirizzo e il confronto sono quelli veri dello script.
        # Senza set -e: se manca «|| fail», un launcher che esce male passa oltre e il test lo vede.
        with tempfile.TemporaryDirectory() as folder:
            launcher = Path(folder, "mount", APP_NAME, "Contents", "MacOS", "ShiftAnything")
            launcher.parent.mkdir(parents=True)
            launcher.write_text(
                "#!/bin/sh\nif [ \"${1:-}\" = \"--check-update-channel\" ]; then\n"
                f"  printf '%s' '{launcher_stdout}'\n  exit {launcher_exit}\nfi\nexit {launcher_exit}\n",
                encoding="utf-8",
            )
            launcher.chmod(0o755)
            preamble = (
                "set -uo pipefail\n"
                "fail() { printf 'error: %s\\n' \"$*\" >&2; exit 1; }\n"
                f"here='{PACKAGING}'\n"
                f"mount='{Path(folder, 'mount')}'\n"
                f"app_name='{APP_NAME}'\n"
            )
            return run_bash_harness(preamble, self.updater_fragment(),
                                    {"SHIFT_LAUNCHER_UPDATE_PUBKEY": key})

    def test_package_updater_esegue_launcher_montato(self):
        # #724.2 provato davvero: il launcher montato gira e l'indirizzo si confronta.
        # Rosso se si toglie «|| fail» o il confronto dell'indirizzo (#731).
        buono = f"darwin-aarch64 {expected_channel()}"
        ok = self.run_updater_fragment(buono, 0, KEY.decode())
        self.assertEqual(ok.returncode, 0, ok.stderr)
        self.assertIn("PASS macOS app update channel", ok.stdout)
        sbagliato = self.run_updater_fragment("darwin-aarch64 https://example.invalid/latest-X.json", 0, KEY.decode())
        self.assertNotEqual(sbagliato.returncode, 0)
        muto = self.run_updater_fragment(buono, 1, KEY.decode())
        self.assertNotEqual(muto.returncode, 0)

    def test_package_updater_chiave_malformata_fail_pulito(self):
        # #731.3: con chiave malformata esce non-zero con un FAIL chiaro, mai un traceback.
        buono = f"darwin-aarch64 {expected_channel()}"
        esito = self.run_updater_fragment(buono, 0, "chiave-malformata!!!")
        self.assertNotEqual(esito.returncode, 0)
        self.assertNotIn("Traceback", esito.stderr)
        self.assertIn("Cannot compute the expected update channel", esito.stderr)

    def dmg_reuse_fragment(self) -> str:
        # Il blocco VERO di release-dmg.sh che riusa un DMG già fatto (#731).
        sh = RELEASE_DMG.read_text(encoding="utf-8")
        start = sh.index('released=("$output"/ShiftAnything-')
        exit_at = sh.index("\n  exit 0", start)
        end = sh.index("\nfi", exit_at) + len("\nfi")
        return sh[start:end] + "\n"

    def run_dmg_reuse_block(self, launcher_bytes: bytes) -> subprocess.CompletedProcess:
        # Finti per i comandi solo-macOS (codesign, xcrun, spctl, hdiutil): funzioni che
        # approvano tutto; il ricontrollo del canale è quello vero, su un launcher finto.
        with tempfile.TemporaryDirectory() as folder:
            base = Path(folder)
            dmg = base / "ShiftAnything-1.2.3-macos-arm64.dmg"
            dmg.write_bytes(b"fake-dmg-bytes")
            digest = hashlib.sha256(b"fake-dmg-bytes").hexdigest()
            (base / "SHA256SUMS.txt").write_text(f"{digest}  {dmg.name}\n", encoding="utf-8")
            fixture = base / "fixture"
            launcher = fixture / APP_NAME / "Contents" / "MacOS" / "ShiftAnything"
            launcher.parent.mkdir(parents=True)
            launcher.write_bytes(b"\x7fELF padding " + launcher_bytes + b" more code")
            preamble = (
                "set -uo pipefail\n"
                "fail() { printf 'error: %s\\n' \"$*\" >&2; exit 1; }\n"
                "codesign() { return 0; }\n"
                "xcrun() { return 0; }\n"
                "assess() { printf '%s\\n' 'source=Notarized Developer ID'; return 0; }\n"
                "verify_signature() { return 0; }\n"
                "retry() { \"$@\"; }\n"
                "mount_installer() {\n"
                f"  mount='{base}/fakemount'\n"
                "  mkdir -p \"$mount\"\n"
                f"  cp -R '{fixture}/.' \"$mount\"/\n"
                "  mounted=1\n"
                "}\n"
                f"HERE='{PACKAGING / 'macos'}'\n"
                f"output='{base}'\n"
                f"APP_NAME='{APP_NAME}'\n"
                "mount=\n"
                "mounted=0\n"
            )
            return run_bash_harness(preamble, self.dmg_reuse_fragment())

    def test_release_dmg_ricontrolla_canale_su_dmg_riusato(self):
        # #724.1 provato davvero: il riuso di un DMG passa solo se il launcher ha il canale.
        # Rosso se si toglie il ricontrollo del canale sul dmg riusato (#731).
        ok = self.run_dmg_reuse_block(ENDPOINT + KEY)
        self.assertEqual(ok.returncode, 0, ok.stderr)
        self.assertIn("PASS verified existing", ok.stdout)
        senza_canale = self.run_dmg_reuse_block(b"launcher senza canale compilato")
        self.assertNotEqual(senza_canale.returncode, 0)

    def test_release_nsis_rifiuta_variabili_di_soli_spazi(self):
        # #724.3: endpoint e chiave di soli spazi non passano.
        ps1 = (ROOT / "packaging" / "windows" / "release-nsis.ps1").read_text(encoding="utf-8")
        self.assertIn("SHIFT_LAUNCHER_UPDATE_ENDPOINT.Trim()", ps1)
        self.assertIn("SHIFT_LAUNCHER_UPDATE_PUBKEY.Trim()", ps1)
        self.assertIn("$value.Trim()", ps1)


if __name__ == "__main__":
    unittest.main()
