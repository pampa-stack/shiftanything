"""La conferma della versione provata (#385): una riga di referto vale solo per sistema, architettura, esito e versione cercata."""

import importlib.util
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("derivazione", ROOT / "docs/verification/versione-provata-385/derivazione.py")
derivazione = importlib.util.module_from_spec(spec)
spec.loader.exec_module(derivazione)
valid = derivazione.valid_for

LINUX = "docs/verification/pro-371-linux-x64/readme.md"
MAC = "docs/verification/pro-371-macos-arm64/readme.md"


class ConfirmationTests(unittest.TestCase):
    def test_an_update_counts_only_when_it_arrives_at_the_version_looked_for(self):
        self.assertTrue(valid("| gimp | 3.2.6 → 3.2.8 | linux |", LINUX, "linux", "x64", "3.2.8"))
        # The cycle started from 3.2.6 and went elsewhere: it does not prove 3.2.6.
        self.assertFalse(valid("| gimp | 3.2.6 → 3.2.8 | linux |", LINUX, "linux", "x64", "3.2.6"))
        # A longer number is not the same version.
        self.assertFalse(valid("| gimp | 3.2.6 → 3.2.80 | linux |", LINUX, "linux", "x64", "3.2.8"))

    def test_an_explicit_pass_counts_and_a_failure_on_the_line_cancels_it(self):
        self.assertTrue(valid("pass preflight aionui v2.2.2", MAC, "macos", "arm64", "2.2.2"))
        self.assertFalse(valid("pass install aionui v2.2.2, fail remove", MAC, "macos", "arm64", "2.2.2"))
        self.assertFalse(valid("aionui v2.2.2 sha256 abc", MAC, "macos", "arm64", "2.2.2"))

    def test_an_update_proves_only_the_version_it_arrives_at_even_with_a_pass_on_the_line(self):
        self.assertTrue(valid("pass update gimp 3.2.6 → 3.2.8", LINUX, "linux", "x64", "3.2.8"))
        self.assertFalse(valid("pass update gimp 3.2.6 → 3.2.8", LINUX, "linux", "x64", "3.2.6"))

    def test_an_architecture_nobody_names_proves_nothing(self):
        silent = "docs/verification/pro-371-linux/readme.md"
        self.assertFalse(valid("pass install app 1.0 linux", silent, "linux", "x64", "1.0"))
        self.assertTrue(valid("pass install app 1.0 linux x64", silent, "linux", "x64", "1.0"))

    def test_the_line_or_the_report_must_be_about_the_system(self):
        self.assertFalse(valid("pass install aionui v2.2.2", LINUX, "macos", "arm64", "2.2.2"))
        self.assertFalse(valid("pass install aionui v2.2.2 on linux", MAC, "macos", "arm64", "2.2.2"))
        self.assertTrue(valid("pass install aionui v2.2.2 on macos arm64", LINUX, "macos", "arm64", "2.2.2"))

    def test_another_architecture_on_the_line_or_in_the_report_name_is_refused(self):
        self.assertFalse(valid("pass install app 1.0 linux arm64", LINUX, "linux", "x64", "1.0"))
        self.assertTrue(valid("pass install app 1.0 linux amd64", LINUX, "linux", "x64", "1.0"))
        self.assertFalse(valid("pass install app 1.0 linux", "docs/verification/linux-arm64/readme.md", "linux", "x64", "1.0"))
        self.assertTrue(valid("pass install app 1.0 linux", "docs/verification/linux-x64/readme.md", "linux", "x64", "1.0"))


if __name__ == "__main__":
    unittest.main()
