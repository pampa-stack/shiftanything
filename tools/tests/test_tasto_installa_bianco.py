"""Il tasto Installa attivo della scheda AI è bianco come quello delle App (design system), non trasparente."""
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

try:
    import playwright  # noqa: F401
    HA_PLAYWRIGHT = True
except ImportError:
    HA_PLAYWRIGHT = False


@unittest.skipUnless(HA_PLAYWRIGHT, "serve Playwright con Chromium")
class TastoInstallaBianco(unittest.TestCase):
    def test_il_tasto_ai_attivo_e_bianco(self):
        import json
        import subprocess
        with tempfile.TemporaryDirectory() as cartella:
            script = Path(__file__).resolve().parent.parent / "catture_scheda_ai.py"
            subprocess.run([sys.executable, str(script), cartella], check=True, timeout=300, capture_output=True)
            misure = json.loads((Path(cartella) / "misure-it.json").read_text())
        self.assertGreater(misure["ai_tasti_attivi"], 0)
        self.assertEqual(misure["colore_installa_ai_attivo"], "rgb(255, 255, 255)")


if __name__ == "__main__":
    unittest.main()
