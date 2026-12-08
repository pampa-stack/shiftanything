import importlib.util
import unittest
from pathlib import Path

SPEC = importlib.util.spec_from_file_location("censimento", Path(__file__).resolve().parents[1] / "censimento_windows.py")
C = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(C)

REPO = "https://github.com/o/r"


def release(tag, *names, pre=False):
    return (tag, pre, list(names))


class Classify(unittest.TestCase):
    def test_the_kinds_of_windows_x64_package(self):
        self.assertEqual(C.classify_asset("App-1.2.3-x64.msi")[0], "msi")
        self.assertEqual(C.classify_asset("App-Setup-1.2.3.exe")[0], "setup_exe")
        self.assertEqual(C.classify_asset("app_1.2.3_installer_x64.exe")[0], "setup_exe")
        self.assertEqual(C.classify_asset("App-1.2.3.exe")[0], "exe")
        self.assertEqual(C.classify_asset("app-1.2.3-win-x64.zip")[0], "zip")
        self.assertEqual(C.classify_asset("app-portable.zip")[0], "zip")

    def test_what_is_not_a_windows_x64_package_says_why(self):
        for name, why in [
            ("App-Setup-1.2.3-arm64.exe", "non_x64"), ("app-ia32-setup.exe", "non_x64"), ("app-win32-setup.exe", "non_x64"),
            ("app-1.2.3.dmg", "altro_sistema"), ("app-linux-x64.zip", "altro_sistema"), ("app-macos.zip", "altro_sistema"),
            ("app-1.2.3.msix", "formato"), ("app-win-x64.7z", "formato"),
            ("app-Setup-1.2.3.exe.blockmap", "non_pacchetto"), ("SHA256SUMS.txt", "non_pacchetto"), ("app.exe.sha256", "non_pacchetto"),
            ("source.zip", "non_windows"),
        ]:
            self.assertEqual(C.classify_asset(name), (None, why), name)

    def test_x86_64_is_not_taken_for_32_bit(self):
        self.assertEqual(C.classify_asset("app-x86_64-setup.exe")[0], "setup_exe")
        self.assertEqual(C.classify_asset("app-x86-setup.exe")[0], None)


class Pages(unittest.TestCase):
    def test_release_list_keeps_order_and_marks_pre_releases(self):
        box = '<div data-view-component="true" class="Box-body"><a href="/o/r/releases/tag/%s">x</a>%s</div>'
        page = "<html>" + box % ("v3", '<span class="Label--warning">Pre-release</span>') + box % ("v2", "") + box % ("v1", "") + "</html>"
        self.assertEqual(C.parse_releases(page), [("v3", True), ("v2", False), ("v1", False)])

    def test_asset_names_come_from_download_links(self):
        page = '<li data-view-component="true" class="Box-row"><a href="/o/r/releases/download/v1/App-Setup-1.0.exe">a</a></li><li data-view-component="true" class="Box-row"><a href="/o/r/archive/refs/tags/v1.zip">s</a></li>'
        self.assertEqual(C.parse_assets(page), ["App-Setup-1.0.exe"])


class Decide(unittest.TestCase):
    def go(self, releases, card_id="x", tried=(), verified=(), delivery="desktop", repo=REPO):
        return C.decide(card_id, dict.fromkeys(tried, "perché"), set(verified), delivery, repo, releases)

    def test_a_candidate_has_the_same_kind_of_package_in_two_stable_releases(self):
        got = self.go([release("v2", "A-Setup-2.exe"), release("v1", "A-Setup-1.exe")])
        self.assertEqual(got, ("candidata", "setup_exe", "v2", "v1"))

    def test_pre_releases_do_not_count_as_the_update_pair(self):
        got = self.go([release("v3", "A-Setup-3.exe", pre=True), release("v2", "A-Setup-2.exe"), release("v1", "A-Setup-1.msi")])
        self.assertEqual(got[0], "una_sola_release")

    def test_only_pre_releases_and_only_one_release(self):
        self.assertEqual(self.go([release("v2", "A-Setup.exe", pre=True)])[0], "solo_prerelease")
        self.assertEqual(self.go([release("v1", "A-Setup-1.exe")])[0], "una_sola_release")

    def test_no_package_and_formats_the_launcher_does_not_install(self):
        self.assertEqual(self.go([release("v2", "a.tar.gz"), release("v1", "a.tar.gz")])[0], "nessun_pacchetto")
        self.assertEqual(self.go([release("v2", "a.msix"), release("v1", "a.msix")])[0], "solo_formati_non_installabili")

    def test_the_earlier_reasons_win_over_a_good_package(self):
        good = [release("v2", "A-Setup-2.exe"), release("v1", "A-Setup-1.exe")]
        self.assertEqual(self.go(good, verified=["x"])[0], "verificata")
        self.assertEqual(self.go(good, tried=["x"])[0], "gia_provata")
        self.assertEqual(self.go(good, delivery="self-hosted")[0], "senza_finestra")
        self.assertEqual(self.go(good, repo="https://gitlab.com/o/r")[0], "fonte_non_github")
        self.assertEqual(self.go(None)[0], "release_illeggibili")

    def test_the_most_installable_kind_is_chosen(self):
        got = self.go([release("v2", "A-2.msi", "A-Setup-2.exe"), release("v1", "A-1.msi", "A-Setup-1.exe")])
        self.assertEqual(got[1], "msi")


if __name__ == "__main__":
    unittest.main()
