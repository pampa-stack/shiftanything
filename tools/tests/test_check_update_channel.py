"""packaging/check-update-channel.py stops a package whose launcher cannot update itself (0.30.0-0.30.2)."""
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "packaging" / "check-update-channel.py"
ENDPOINT_FILE = ROOT / "packaging" / "updater-endpoint.txt"
ENDPOINT = ENDPOINT_FILE.read_bytes().strip()
KEY = (ROOT / "packaging" / "updater-public-key.txt").read_bytes().strip()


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

    def test_release_dmg_ricontrolla_canale_su_dmg_riusato(self):
        # #724.1: anche il riuso di un DMG già fatto deve fermarsi senza canale.
        sh = (ROOT / "packaging" / "macos" / "release-dmg.sh").read_text(encoding="utf-8")
        start = sh.index('if [[ -f "${released[0]}" ]]')
        end = sh.index("exit 0", start)
        self.assertIn("check-update-channel.py", sh[start:end])

    def test_package_updater_esegue_launcher_montato(self):
        # #724.2: sul Mac il launcher montato gira con --check-update-channel e si confronta l'indirizzo.
        sh = (ROOT / "packaging" / "package-tauri-updater.sh").read_text(encoding="utf-8")
        self.assertIn("--check-update-channel", sh)
        self.assertIn("expected_channel", sh)
        self.assertIn("updater-endpoint.txt", sh)
        self.assertIn("darwin-aarch64", sh[sh.index("--check-update-channel") - 2000:])

    def test_release_nsis_rifiuta_variabili_di_soli_spazi(self):
        # #724.3: endpoint e chiave di soli spazi non passano.
        ps1 = (ROOT / "packaging" / "windows" / "release-nsis.ps1").read_text(encoding="utf-8")
        self.assertIn("SHIFT_LAUNCHER_UPDATE_ENDPOINT.Trim()", ps1)
        self.assertIn("SHIFT_LAUNCHER_UPDATE_PUBKEY.Trim()", ps1)
        self.assertIn("$value.Trim()", ps1)


if __name__ == "__main__":
    unittest.main()
