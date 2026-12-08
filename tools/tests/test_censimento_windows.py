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
        self.assertEqual(C.classify_asset("App-Setup-1.2.3-x64.exe")[0], "setup_exe")
        self.assertEqual(C.classify_asset("app_1.2.3_installer_x64.exe")[0], "setup_exe")
        self.assertEqual(C.classify_asset("App-1.2.3-win64.exe")[0], "exe")
        self.assertEqual(C.classify_asset("app-1.2.3-win-x64.zip")[0], "zip")
        self.assertEqual(C.classify_asset("app-portable-amd64.zip")[0], "zip")

    def test_x64_is_written_in_all_the_usual_ways(self):
        for name in ["app-x64-setup.exe", "app_x86_64_setup.exe", "app-x86-64-setup.exe", "app.X86_64.setup.exe", "app-amd64-setup.exe", "app-win64-setup.exe", "app-64bit-setup.exe", "app-64-bit-setup.exe", "app-win32-x64-setup.exe"]:
            self.assertEqual(C.classify_asset(name), ("setup_exe", None), name)

    def test_arm_and_32_bit_are_refused_whatever_separates_them_from_the_rest_of_the_name(self):
        for name in ["app-arm.exe", "app_arm.exe", "app.arm.msi", "App Setup arm.exe", "app-arm64-setup.exe", "app_aarch64_setup.exe", "app-win-arm64.zip", "app-armv7-setup.exe",
                     "app-x86-setup.exe", "app_x86_setup.exe", "app-ia32-setup.exe", "app-i686.exe", "app-win32-setup.exe", "app-32bit-setup.exe", "app-32-bit.msi", "app_x32.zip"]:
            self.assertEqual(C.classify_asset(name), (None, "non_x64"), name)

    def test_a_name_that_only_contains_the_letters_of_an_architecture_does_not_have_it(self):
        for name in ["warm-setup.exe", "armor-setup-x64.exe", "alarm_setup_x64.exe", "app-x640-setup.exe"]:
            kind, why = C.classify_asset(name)
            self.assertNotEqual(why, "non_x64", name)
        self.assertEqual(C.classify_asset("warm-setup.exe"), (None, "arch_ignota"))
        self.assertEqual(C.classify_asset("armor-setup-x64.exe"), ("setup_exe", None))

    def test_a_package_that_does_not_say_its_architecture_is_not_x64(self):
        for name in ["app-setup.exe", "App-1.2.3.exe", "App-1.2.3.msi", "app-windows.zip", "app-portable.zip", "app-win.zip"]:
            self.assertEqual(C.classify_asset(name), (None, "arch_ignota"), name)
        # a name that says ARM and x64 together is not clear either
        self.assertEqual(C.classify_asset("app-x64-arm64-universal.exe"), (None, "arch_ignota"))
        # a ZIP that does not even say Windows is nobody's candidate
        self.assertEqual(C.classify_asset("source-1.2.zip"), (None, "non_windows"))

    def test_what_is_not_a_windows_package_says_why(self):
        for name, why in [
            ("app-1.2.3.dmg", "altro_sistema"), ("app-linux-x64.zip", "altro_sistema"), ("app-macos.zip", "altro_sistema"),
            ("app-1.2.3.msix", "formato"), ("app-win-x64.7z", "formato"),
            ("app-Setup-1.2.3.exe.blockmap", "non_pacchetto"), ("SHA256SUMS.txt", "non_pacchetto"), ("app.exe.sha256", "non_pacchetto"),
            ("notes.pdf", "non_windows"),
        ]:
            self.assertEqual(C.classify_asset(name), (None, why), name)


class Pages(unittest.TestCase):
    def test_release_list_keeps_order_and_marks_pre_releases(self):
        box = '<div data-view-component="true" class="Box-body"><a href="/o/r/releases/tag/%s">x</a>%s</div>'
        page = "<html>" + box % ("v3", '<span class="Label--warning">Pre-release</span>') + box % ("v2", "") + box % ("v1", "") + "</html>"
        self.assertEqual(C.parse_releases(page), [("v3", True), ("v2", False), ("v1", False)])

    def test_asset_names_come_from_download_links(self):
        page = '<li data-view-component="true" class="Box-row"><a href="/o/r/releases/download/v1/App-Setup-1.0.exe">a</a></li><li data-view-component="true" class="Box-row"><a href="/o/r/archive/refs/tags/v1.zip">s</a></li>'
        self.assertEqual(C.parse_assets(page), ["App-Setup-1.0.exe"])


class Decide(unittest.TestCase):
    def test_names_without_an_architecture_or_for_arm_and_32_bit_are_never_candidates(self):
        for names in (["A-Setup-2.exe"], ["A-2.msi"], ["A-win.zip"], ["A-Setup-2-arm64.exe"], ["A-Setup-2-x86.exe"], ["A-Setup-2-arm.exe"], ["A-Setup-2-aarch64.exe"], ["A-Setup-2-win32.exe"]):
            got = self.go([release("v2", *names), release("v1", *[n.replace("2", "1") for n in names])])
            self.assertNotEqual(got[0], "candidata", names)
        self.assertEqual(self.go([release("v2", "A-Setup-2.exe"), release("v1", "A-Setup-1.exe")])[0], "architettura_da_accertare")
        self.assertEqual(self.go([release("v2", "A-Setup-2-arm64.exe"), release("v1", "A-Setup-1-arm64.exe")])[0], "nessun_pacchetto")
        self.assertEqual(self.go([release("v2", "A-Setup-2-x86.exe"), release("v1", "A-Setup-1-x86.exe")])[0], "nessun_pacchetto")

    def test_a_clear_x64_package_wins_over_a_nameless_one_in_the_same_release(self):
        got = self.go([release("v2", "A-Setup-2.exe", "A-Setup-2-x64.exe"), release("v1", "A-Setup-1.exe", "A-Setup-1-x64.exe")])
        self.assertEqual(got, ("candidata", "setup_exe", "v2", "v1"))

    def go(self, releases, card_id="x", tried=(), verified=(), delivery="desktop", repo=REPO):
        return C.decide(card_id, dict.fromkeys(tried, "perché"), set(verified), delivery, repo, releases)

    def test_a_candidate_has_the_same_kind_of_package_in_two_stable_releases(self):
        got = self.go([release("v2", "A-Setup-2-x64.exe"), release("v1", "A-Setup-1-x64.exe")])
        self.assertEqual(got, ("candidata", "setup_exe", "v2", "v1"))

    def test_pre_releases_do_not_count_as_the_update_pair(self):
        got = self.go([release("v3", "A-Setup-3-x64.exe", pre=True), release("v2", "A-Setup-2-x64.exe"), release("v1", "A-1-x64.msi")])
        self.assertEqual(got[0], "una_sola_release")

    def test_only_pre_releases_and_only_one_release(self):
        self.assertEqual(self.go([release("v2", "A-Setup-x64.exe", pre=True)])[0], "solo_prerelease")
        self.assertEqual(self.go([release("v1", "A-Setup-1-x64.exe")])[0], "una_sola_release")

    def test_no_package_and_formats_the_launcher_does_not_install(self):
        self.assertEqual(self.go([release("v2", "a.tar.gz"), release("v1", "a.tar.gz")])[0], "nessun_pacchetto")
        self.assertEqual(self.go([release("v2", "a-x64.msix"), release("v1", "a-x64.msix")])[0], "solo_formati_non_installabili")

    def test_the_earlier_reasons_win_over_a_good_package(self):
        good = [release("v2", "A-Setup-2-x64.exe"), release("v1", "A-Setup-1-x64.exe")]
        self.assertEqual(self.go(good, verified=["x"])[0], "verificata")
        self.assertEqual(self.go(good, tried=["x"])[0], "gia_provata")
        self.assertEqual(self.go(good, delivery="self-hosted")[0], "senza_finestra")
        self.assertEqual(self.go(good, repo="https://gitlab.com/o/r")[0], "fonte_non_github")
        self.assertEqual(self.go(None)[0], "release_illeggibili")

    def test_the_most_installable_kind_is_chosen(self):
        got = self.go([release("v2", "A-2-x64.msi", "A-Setup-2-x64.exe"), release("v1", "A-1-x64.msi", "A-Setup-1-x64.exe")])
        self.assertEqual(got[1], "msi")


class ReaderRules(unittest.TestCase):
    def reader(self, fetch):
        import tempfile
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        reader = C.Reader(tmp.name, False, 0)
        reader.fetch = fetch
        return reader

    def test_two_addresses_never_share_a_cache_file(self):
        reader = self.reader(lambda url: "")
        urls = ["https://github.com/a/b/releases", "https://github.com/a_b/releases", "https://github.com/a/b_releases", "https://github.com/o/r/releases/expanded_assets/v1%2B2", "https://github.com/o/r/releases/expanded_assets/v1_2", "https://github.com/o/r/releases/expanded_assets/v1.2"]
        self.assertEqual(len({reader.path_for(url) for url in urls}), len(urls))
        self.assertEqual(reader.path_for(urls[0]), reader.path_for(urls[0]))
        self.assertTrue(all(len(reader.path_for(url).name) < 160 for url in urls + ["https://github.com/" + "x" * 500]))

    def test_each_address_is_read_once_and_answered_from_the_cache_after(self):
        calls = []
        reader = self.reader(lambda url: calls.append(url) or "page")
        for _ in range(3):
            self.assertEqual(reader.get("https://github.com/o/r/releases"), "page")
        self.assertEqual(len(calls), 1)

    def test_after_a_429_nobody_asks_again_not_even_the_jobs_already_running(self):
        import threading
        import urllib.error
        calls, gate, first = [], threading.Event(), threading.Event()

        def fetch(url):
            calls.append(url)
            first.set()
            gate.wait(5)
            raise urllib.error.HTTPError(url, 429, "slow down", None, None)

        reader = self.reader(fetch)
        outcome = []

        def job(url):
            try:
                reader.get(url)
            except C.RateLimited:
                outcome.append("limited")

        waiting = threading.Thread(target=job, args=("https://github.com/o/one/releases",))
        waiting.start()
        first.wait(5)
        gate.set()
        waiting.join(5)
        self.assertEqual(outcome, ["limited"])
        # a job that starts, or is already past its pause, after the 429 does not ask
        for url in ("https://github.com/o/two/releases", "https://github.com/o/three/releases/expanded_assets/v1"):
            with self.assertRaises(C.RateLimited):
                reader.get(url)
        self.assertEqual(len(calls), 1)

    def test_a_cached_page_is_still_given_after_a_429(self):
        reader = self.reader(lambda url: "page")
        reader.get("https://github.com/o/r/releases")
        reader.stopped.set()
        self.assertEqual(reader.get("https://github.com/o/r/releases"), "page")


if __name__ == "__main__":
    unittest.main()
