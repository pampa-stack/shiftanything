"""Offline replay of the official Meetily GitHub and GIMP Flathub responses."""

import io
import json
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from copy import deepcopy
from pathlib import Path
from unittest.mock import patch
from urllib.parse import unquote

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import isola_git  # noqa: E402,F401  (git isolato dalla configurazione dell'utente, #144)
import aggiorna_release as updater


FIXTURES = Path(__file__).resolve().parent / "fixtures" / "release-watch"
APPSTREAM = "appstream/org.gimp.GIMP"
SUMMARY = "summary/org.gimp.GIMP"
GIMP_SOURCE = "https://flathub.org/apps/org.gimp.GIMP"
MEETILY_SOURCE = "https://github.com/Zackriya-Solutions/meetily/releases/tag/v0.5.0"
AS_OF = "2026-11-27"


class ReleaseWatchTests(unittest.TestCase):
    def setUp(self):
        self.github = updater.json_file(FIXTURES / "meetily-v0.5.0.json")
        self.flathub = {
            APPSTREAM: updater.json_file(FIXTURES / "gimp-appstream.json"),
            SUMMARY: updater.json_file(FIXTURES / "gimp-summary.json"),
        }
        self.catalog = [
            {"id": "meetily", "repo": "https://github.com/Zackriya-Solutions/meetily"},
            {"id": "gimp", "repo": "https://gitlab.gnome.org/GNOME/gimp",
             "release": {"version": "3.2.6", "date": "2026-09-10", "source": GIMP_SOURCE, "packages": []},
             "distribution": [{"manager": "flatpak", "id": "org.gimp.GIMP", "source": GIMP_SOURCE}]},
        ]
        self.shifter = {"checked_on": "2026-11-26", "profiles": [
            {"id": "granola", "features": [{"id": "transcript"}],
             "candidates": [{"app_id": "meetily", "evidence": {"transcript": {"state": "supported"}}}]},
        ]}
        github = patch.object(updater, "github", side_effect=self.fixture_github)
        flathub = patch.object(updater, "flathub", side_effect=self.flathub.__getitem__)
        github.start()
        flathub.start()
        self.addCleanup(github.stop)
        self.addCleanup(flathub.stop)

    def fixture_github(self, repo, *, tag=None):
        self.assertEqual(repo, "Zackriya-Solutions/meetily")
        return self.github

    def refresh(self, baseline=None, as_of=AS_OF):
        return updater.refresh(self.catalog, self.shifter, baseline or {}, set(), as_of)

    def test_godot_reads_separate_stable_builds_and_the_exact_mac_zip(self):
        repo = "godotengine/godot-builds"
        tag = "4.7.2-stable"
        name = f"Godot_v{tag}_macos.universal.zip"
        url = f"https://github.com/{repo}/releases"
        release = {
            "tag_name": tag, "html_url": f"{url}/tag/{tag}", "published_at": "2026-08-18T15:56:46Z",
            "assets": [
                {"name": name, "size": 170622178, "browser_download_url": f"{url}/download/{tag}/{name}"},
                {"name": name.replace("_macos", "_mono_macos"), "size": 200756622,
                 "browser_download_url": f"{url}/download/{tag}/{name.replace('_macos', '_mono_macos')}"},
            ],
        }
        with patch.object(updater, "github", return_value=release) as github:
            app = {"id": "godot-engine", "repo": "https://github.com/godotengine/godot"}
            current, _ = updater.release_for(app)
            github.assert_called_once_with(repo)
        self.assertEqual(updater.version_key(current["version"]), (4, 7, 2))
        self.assertEqual(current["packages"], [{"platform": "macos", "size_min": 170622178, "size_max": 170622178}])
        release["tag_name"] = "4.8-rc1"
        self.assertIsNone(updater.github_release(repo, release))

    def test_new_versions_and_changelog_proposal_are_independent(self):
        comparison_before = deepcopy(self.shifter)
        report, proposals, notes = self.refresh()
        self.assertEqual([(row["id"], row["release"]["version"], row["kind"]) for row in report["changes"]],
                         [("meetily", "v0.5.0", "release"), ("gimp", "3.2.8", "release")])
        self.assertEqual(report["changes"][0]["release"]["source"], MEETILY_SOURCE)
        self.assertIn({"platform": "macos", "size_min": 48053942, "size_max": 48053942},
                      self.catalog[0]["release"]["packages"])
        self.assertEqual(self.catalog[1]["release"]["source"], GIMP_SOURCE)
        gimp_channel = self.catalog[1]["distribution"][0]
        self.assertEqual(gimp_channel["download_size"], self.flathub[SUMMARY]["download_size"])
        self.assertEqual(gimp_channel["download_size_checked"], AS_OF)
        self.assertEqual(proposals, [{
            "id": "meetily", "version": "v0.5.0", "source": MEETILY_SOURCE,
            "quote": "feat(linux): add native system audio and harden recording device switching",
            "profiles": ["granola"], "status": "needs_review",
        }])
        self.assertEqual(self.shifter, comparison_before)
        self.assertEqual(updater.notes_baseline(notes)["gimp"]["lines"], [])

    def test_nextcloud_desktop_uses_the_official_binary_repository(self):
        repo = "nextcloud-releases/desktop"
        tag = "v35.0.3"
        name = "Nextcloud-35.0.3-x86_64.AppImage"
        url = f"https://github.com/{repo}/releases"
        release = {
            "tag_name": tag, "html_url": f"{url}/tag/{tag}", "published_at": "2026-11-26T10:00:00Z",
            "assets": [{"name": name, "size": 63248888, "browser_download_url": f"{url}/download/{tag}/{name}"}],
        }
        app = {"id": "nextcloud-desktop", "repo": "https://github.com/nextcloud/desktop",
               "release": {"source": f"{url}/tag/v35.0.2"}}
        with patch.object(updater, "github", return_value=release) as github:
            current, _ = updater.release_for(app)
            github.assert_called_once_with(repo)
            self.assertEqual(current["version"], tag)
            self.assertEqual(current["packages"], [{"platform": "linux", "size_min": 63248888, "size_max": 63248888}])
            self.assertIsNone(updater.release_for({**app, "id": "other"}))

    def tag_report(self, source, published, *, down=False, git_tags=(), version="v1.8.5", repo="https://github.com/invoke-ai/InvokeAI", latest=None):
        """Report of a card whose code repo differs from the repo of its release (invoke-community, #136).

        `published` are (repo, tag) with a published release, `git_tags` those with only a git tag."""
        calls = []

        def github(repo, *, tag=None):
            calls.append((repo, tag))
            if down:
                raise ValueError("GitHub non raggiungibile")
            if tag is None:
                return latest
            return {"tag_name": tag} if (repo, tag) in published else None

        def github_api(endpoint):
            if down:
                raise ValueError("GitHub non raggiungibile")
            owner_repo, _, tag = endpoint.removeprefix("repos/").partition("/git/matching-refs/tags/")
            return [{"ref": f"refs/tags/{unquote(tag)}"}] if (owner_repo, unquote(tag)) in git_tags else []

        card = {"id": "invoke-community", "repo": repo, "release": {"version": version, "source": source}}
        with patch.object(updater, "github", side_effect=github), patch.object(updater, "github_api", side_effect=github_api):
            report, _, _ = updater.refresh([card], self.shifter, {}, set(), AS_OF)
        return report, calls

    def test_card_whose_tag_is_missing_from_the_repo_of_its_release_is_reported(self):
        launcher = "https://github.com/invoke-ai/launcher/releases/tag/"
        exists = {("invoke-ai/launcher", "v1.8.5")}
        report, calls = self.tag_report(launcher + "v1.8.5", exists)
        self.assertEqual((report["tag_inesistente"], calls), ([], [("invoke-ai/launcher", "v1.8.5")]))
        # The tag is looked up where the source publishes it, never in the card's code repo.
        report, calls = self.tag_report("https://github.com/invoke-ai/InvokeAI/releases/tag/v1.8.5", exists)
        self.assertEqual(report["tag_inesistente"], [{"id": "invoke-community", "repo": "invoke-ai/InvokeAI", "tag": "v1.8.5"}])
        report, _ = self.tag_report(launcher + "v1.8.99", exists)
        self.assertEqual(report["tag_inesistente"], [{"id": "invoke-community", "repo": "invoke-ai/launcher", "tag": "v1.8.99"}])

    def test_a_git_tag_without_a_published_release_is_not_a_missing_tag(self):
        source = "https://github.com/invoke-ai/launcher/releases/tag/v1.8.5"
        report, _ = self.tag_report(source, set(), git_tags={("invoke-ai/launcher", "v1.8.5")})
        self.assertEqual(report["tag_inesistente"], [])
        # Tags with an escaped character or a slash are looked up as they are written in git.
        source = "https://github.com/example/prova/releases/tag/player%401.56.4"
        report, _ = self.tag_report(source, set(), git_tags={("example/prova", "player@1.56.4")})
        self.assertEqual(report["tag_inesistente"], [])
        report, _ = self.tag_report("https://github.com/example/prova/releases/tag/pkg/v2.0.0", set())
        self.assertEqual(report["tag_inesistente"], [{"id": "invoke-community", "repo": "example/prova", "tag": "pkg/v2.0.0"}])

    def test_a_card_newer_than_the_latest_release_still_has_its_tag_checked(self):
        # The card says v9.9.9, the latest stable release is v1.0.0: the refresh skips it as a rollback and the tag is not there.
        latest = {"tag_name": "v1.0.0", "published_at": "2026-11-28T10:00:00Z", "draft": False, "prerelease": False,
                  "html_url": "https://github.com/example/prova/releases/tag/v1.0.0", "assets": [], "body": ""}
        report, _ = self.tag_report("https://github.com/example/prova/releases/tag/v9.9.9", set(), version="v9.9.9",
                                    repo="https://github.com/example/prova", latest=latest)
        self.assertEqual([item["reason"] for item in report["skipped"]], ["rollback"])
        self.assertEqual(report["tag_inesistente"], [{"id": "invoke-community", "repo": "example/prova", "tag": "v9.9.9"}])

    def test_tag_check_needs_a_github_release_source_and_a_clear_answer(self):
        report, calls = self.tag_report("https://flathub.org/apps/org.example.App", set())
        self.assertEqual((report["tag_inesistente"], report["tag_non_controllati"], calls), ([], [], []))
        report, _ = self.tag_report("https://github.com/invoke-ai/launcher/releases/tag/v1.8.5", set(), down=True)
        self.assertEqual((report["tag_inesistente"], report["tag_non_controllati"]), ([], ["invoke-community"]))

    def test_opencode_watches_the_desktop_channel_not_github_latest(self):
        repo = "anomalyco/opencode"
        base = f"https://github.com/{repo}/releases"
        tag = "v2.4.2"
        manifest = {"channel": "latest", "distribution": "opencode", "name": "desktop", "active": True, "version": "2.4.2"}
        release = {
            "tag_name": tag, "html_url": f"{base}/tag/{tag}", "published_at": "2026-11-26T00:59:05Z",
            "assets": [
                {"name": name, "size": size, "browser_download_url": f"{base}/download/{tag}/{name}"}
                for name, size in {
                    "opencode-desktop-mac-arm64.dmg": 345253101,
                    "opencode-desktop-mac-x64.dmg": 354523109,
                    "opencode-desktop-win-x64.exe": 275562904,
                    "opencode-desktop-linux-aarch64.rpm": 219581093,
                    "opencode-linux-x86_64.deb": 1000,
                    "opencode-desktop-win-x64.exe.blockmap": 2000,
                }.items()
            ],
        }
        app = {"id": "opencode", "repo": f"https://github.com/{repo}",
               "release": {"version": "v1.19.6", "source": f"{base}/tag/v1.19.6"}}
        with patch.object(updater, "https_json", return_value=manifest) as feed, \
             patch.object(updater, "github", return_value=release) as github:
            current, _ = updater.release_for(app)
            feed.assert_called_once_with("https://opencode.ai/update/api/latest/desktop/opencode/", 32 * 1024)
            github.assert_called_once_with(repo, tag=tag)
        self.assertEqual(current["version"], tag)
        self.assertEqual(current["packages"], [
            {"platform": "linux", "size_min": 219581093, "size_max": 219581093},
            {"platform": "macos", "size_min": 345253101, "size_max": 354523109},
            {"platform": "windows", "size_min": 275562904, "size_max": 275562904},
        ])
        for invalid in [
            [],
            {**manifest, "active": 1},
            {**manifest, "channel": "beta"},
            {**manifest, "version": "1.19.6"},
            {**manifest, "version": "2.4.2-rc.1"},
        ]:
            with patch.object(updater, "https_json", return_value=invalid), patch.object(updater, "github") as github:
                self.assertIsNone(updater.release_for(app))
                github.assert_not_called()
        with patch.object(updater, "https_json", return_value=manifest), \
             patch.object(updater, "github", return_value={**release, "tag_name": "v1.19.6"}):
            self.assertIsNone(updater.release_for(app))

    def test_failed_sources_preserve_last_metadata_and_other_apps_continue(self):
        self.catalog[0]["release"] = {"version": "v0.4.1", "source": MEETILY_SOURCE}
        meetily_before = deepcopy(self.catalog[0])
        self.catalog[1]["distribution"][0]["download_size"] = 1000
        self.flathub[SUMMARY] = None

        def partial_flathub(path):
            if path == SUMMARY:
                raise TimeoutError("unavailable in this run")
            return self.flathub[path]

        with patch.object(updater, "github", side_effect=ValueError("quota exhausted")), \
             patch.object(updater, "flathub", side_effect=partial_flathub):
            report, _, notes = self.refresh()

        self.assertEqual(self.catalog[0], meetily_before)
        self.assertEqual(report["checked"], ["gimp"])
        self.assertEqual(report["skipped"], [{"id": "meetily", "reason": "release_source_error"}])
        self.assertEqual(report["size_errors"], ["gimp"])
        self.assertEqual(self.catalog[1]["release"]["version"], "3.2.8")
        self.assertEqual(self.catalog[1]["distribution"][0]["download_size"], 1000)
        self.assertNotIn("meetily", notes["apps"])

    def test_catalog_flatpak_channel_requires_the_exact_app_id(self):
        gimp = self.catalog[1]
        gimp.pop("release")
        release, _ = updater.release_for(gimp)
        self.assertEqual(release["source"], GIMP_SOURCE)
        gimp["distribution"][0]["id"] = "org.example.Other"
        self.assertIsNone(updater.release_for(gimp))

    def test_unchanged_replay_and_new_note_on_same_version(self):
        _, _, notes = self.refresh()
        original = deepcopy(self.catalog)
        report, proposals, replayed = self.refresh(notes["apps"], "2026-11-28")
        self.assertEqual(report["unchanged"], ["meetily", "gimp"])
        self.assertEqual(report["changes"], [])
        self.assertEqual(proposals, [])
        self.assertEqual(notes, replayed)
        self.assertEqual(self.catalog, original)

        self.github["body"] += "\n* Added a synthetic test entry\n```\n* Added example code\n```\n"
        report, proposals, next_notes = self.refresh(notes["apps"])
        self.assertEqual(report["changes"], [])
        self.assertEqual([row["quote"] for row in proposals], ["Added a synthetic test entry"])
        self.assertEqual(self.refresh(next_notes["apps"])[1], [])
        self.assertEqual(self.catalog, original)

    def test_rollback_and_nightly_preserve_last_working_snapshot(self):
        _, _, notes = self.refresh()
        self.catalog[0]["release"]["version"] = "v0.5.1"
        self.github["published_at"] = "2026-11-28T01:00:00Z"
        self.flathub[APPSTREAM]["releases"] = self.flathub[APPSTREAM]["releases"][1:]
        original = deepcopy(self.catalog)
        report, proposals, replayed = self.refresh(notes["apps"])
        self.assertEqual([row["reason"] for row in report["skipped"]], ["rollback", "rollback"])
        self.assertEqual(proposals, [])
        self.assertEqual(notes, replayed)
        self.assertEqual(self.catalog, original)

        self.github["name"] = "Meetily Nightly"
        report, proposals, _ = self.refresh(notes["apps"])
        self.assertEqual(report["skipped"][0], {"id": "meetily", "reason": "no_stable_supported_source"})
        self.assertEqual(proposals, [])
        self.assertEqual(self.catalog, original)

    def test_stable_release_promotes_a_catalog_preview_without_rolling_back(self):
        self.catalog[0]["release"] = {
            "version": "v0.5.1-beta.2", "date": "2026-11-20",
            "source": "https://github.com/Zackriya-Solutions/meetily/releases/tag/v0.5.1-beta.2", "packages": [],
        }
        self.github["published_at"] = "2026-11-27T08:00:00Z"
        report, _, _ = self.refresh()
        self.assertEqual(report["skipped"][0]["reason"], "rollback")
        self.assertEqual(self.catalog[0]["release"]["version"], "v0.5.1-beta.2")

        self.catalog[0]["release"]["version"] = "v0.5.0-beta.2"
        report, _, _ = self.refresh()
        self.assertEqual(report["changes"][0]["kind"], "release")
        self.assertEqual(self.catalog[0]["release"]["version"], "v0.5.0")
        self.assertEqual(self.catalog[0]["release"]["date"], "2026-11-27")

    def test_new_release_keeps_platforms_whose_downloads_are_still_published(self):
        # Synthetic release metadata, written here: no upstream code or fixture copied.
        cases = [
            ("example/editor", "PortableEditor-2.0.dmg", "macos"),
            ("example/editor", "PortableEditor-2.0.AppImage", "linux"),
            ("example/editor", "PortableEditor-2.0.msi", "windows"),
            ("example/editor", "PortableEditor-Setup-2.0.exe", "windows"),
            ("example/editor", "Editor-2.0.exe", "windows"),
            ("example/editor", "EditorSetup.exe", "windows"),
            ("example/editor", "editor-linux-x64.tar.gz", "linux"),
            ("example/editor", "editor-linux-arm64.tar.zst", "linux"),
            ("example/editor", "editor-linux-x64", "linux"),
            ("example/editor", "editor_darwin_arm64_2.0", "macos"),
            ("example/editor", "Editor-macos.zip", "macos"),
            ("example/editor", "Editor-windows.zip", "windows"),
            ("lwouis/alt-tab-macos", "AltTab-2.0.zip", "macos"),
            ("desktop/desktop", "GitHub.Desktop-arm64.zip", "macos"),
        ]
        for repo, filename, platform in cases:
            with self.subTest(filename=filename):
                base = f"https://github.com/{repo}/releases"
                before = {"platform": platform, "size_min": 10, "size_max": 10}
                card = {"id": "editor", "repo": f"https://github.com/{repo}", "release": {
                    "version": "v1.0", "date": "2026-11-01", "source": f"{base}/tag/v1.0", "packages": [before]}}
                data = {"tag_name": "v2.0", "html_url": f"{base}/tag/v2.0", "published_at": "2026-12-07T00:00:00Z",
                        "assets": [{"name": filename, "size": 20, "browser_download_url": f"{base}/download/v2.0/{filename}"}]}
                with patch.object(updater, "github", return_value=data):
                    report, _, _ = updater.refresh([card], {"profiles": []}, {}, set(), "2026-12-07")
                self.assertEqual(report["skipped"], [])
                self.assertEqual({row["platform"] for row in card["release"]["packages"]}, {platform})
                self.assertGreater(card["release"]["packages"][0]["size_min"], before["size_min"])
                # Once the asset really disappears, never carry an old version's size forward.
                data["assets"] = []
                data.update(tag_name="v3.0", html_url=f"{base}/tag/v3.0")
                with patch.object(updater, "github", return_value=data):
                    updater.refresh([card], {"profiles": []}, {}, set(), "2026-12-07")
                self.assertEqual(card["release"]["packages"], [])

    def test_same_version_keeps_curated_platform_with_unrecognized_package(self):
        windows = {"platform": "windows", "size_min": 100, "size_max": 100}
        self.catalog[0]["release"] = {
            "version": "0.5.0", "date": "2026-11-14", "source": MEETILY_SOURCE, "packages": [windows],
        }
        self.github["assets"] = [asset for asset in self.github["assets"] if asset["name"].endswith(".dmg")]
        report, _, _ = self.refresh()
        release = self.catalog[0]["release"]
        self.assertEqual(report["changes"][0]["kind"], "metadata")
        self.assertEqual(release["version"], "0.5.0")
        self.assertEqual(release["packages"], [windows, {"platform": "macos", "size_min": 48053942, "size_max": 48053942}])

    def test_installer_assets_exclude_portable_sidecars_and_symbols(self):
        repo = "laurent22/joplin"
        base = f"https://github.com/{repo}/releases"
        version = "v3.7.24"
        release = {
            "tag_name": version,
            "html_url": f"{base}/tag/{version}",
            "published_at": "2026-11-19T10:00:00Z",
            "assets": [
                {"name": name, "size": size, "browser_download_url": f"{base}/download/{version}/{name}"}
                for name, size in {
                    "Joplin-3.7.24-arm64.DMG": 212067439,
                    "Joplin-3.7.24-arm64.pkg": 211736094,
                    "Joplin-Setup-3.7.24.exe": 368947560,
                    "Joplin-Setup-3.7.24-arm64.exe": 147284606,
                    "Joplin-Setup-3.7.24.exe.blockmap": 386692,
                    "JoplinPortable.exe": 368718896,
                    "Symbols-dSYMs.tar.xz": 39300540,
                    "Joplin-3.7.24.ddeb": 263879,
                }.items()
            ],
        }
        result, _ = updater.github_release(repo, release)
        self.assertEqual(result["packages"], [
            {"platform": "macos", "size_min": 211736094, "size_max": 212067439},
            {"platform": "windows", "size_min": 147284606, "size_max": 368947560},
        ])

    def test_companion_tools_do_not_widen_the_download_intervals(self):
        # Synthetic release metadata, written here: no upstream code or fixture copied.
        repo = "example/editor"
        base = f"https://github.com/{repo}/releases"
        version = "v2.1"
        release = {
            "tag_name": version,
            "html_url": f"{base}/tag/{version}",
            "published_at": "2026-12-07T00:00:00Z",
            "assets": [
                {"name": name, "size": size, "browser_download_url": f"{base}/download/{version}/{name}"}
                for name, size in {
                    "editor-2.1-macos-universal.dmg": 200000000,
                    "editor-2.1-x64.msi": 90000000,
                    "editor-2.1-x86_64.AppImage": 80000000,
                    # Companion downloads of the same release (#299): a command-line client,
                    # an MCP bridge and the standalone server.
                    "editor-cli-2.1-macos-universal.zip": 50000000,
                    "editor-cli-2.1-windows-x64.zip": 30000000,
                    "editor-server-2.1-linux-x64.tar.gz": 40000000,
                    "editor-mcp-2.1-linux-x64.tar.gz": 10000000,
                }.items()
            ],
        }
        result, _ = updater.github_release(repo, release)
        self.assertEqual(result["packages"], [
            {"platform": "linux", "size_min": 80000000, "size_max": 80000000},
            {"platform": "macos", "size_min": 200000000, "size_max": 200000000},
            {"platform": "windows", "size_min": 90000000, "size_max": 90000000},
        ])

    def test_excluded_files_never_count_even_with_platform_markers(self):
        # Synthetic release metadata, written here: no upstream code or fixture copied.
        repo = "example/editor"
        base = f"https://github.com/{repo}/releases"
        version = "v2.1"
        release = {
            "tag_name": version,
            "html_url": f"{base}/tag/{version}",
            "published_at": "2026-12-07T00:00:00Z",
            "assets": [
                {"name": name, "size": size, "browser_download_url": f"{base}/download/{version}/{name}"}
                for name, size in {
                    "editor-2.1-macos-universal.dmg": 200000000,
                    "editor-2.1-x64.msi": 90000000,
                    "editor-2.1-x86_64.AppImage": 80000000,
                    "editor-2.1-windows-x64-portable.zip": 70000000,
                    "editor-2.1-macos-universal-symbols.zip": 6000000,
                    "editor-2.1-macos-universal-dsym.zip": 500000,
                    "editor-src-2.1-linux-x64.tar.gz": 4000000,
                }.items()
            ],
        }
        result, _ = updater.github_release(repo, release)
        self.assertEqual(result["packages"], [
            {"platform": "linux", "size_min": 80000000, "size_max": 80000000},
            {"platform": "macos", "size_min": 200000000, "size_max": 200000000},
            {"platform": "windows", "size_min": 90000000, "size_max": 90000000},
        ])

    def test_a_platform_reached_only_by_a_companion_keeps_it(self):
        # Synthetic release metadata, written here: no upstream code or fixture copied.
        # A card whose only download for a platform is the server is not the desktop app
        # of #299: the server is what its users download, so the platform stays.
        repo = "example/serverboard"
        base = f"https://github.com/{repo}/releases"
        version = "v1.0"
        release = {
            "tag_name": version,
            "html_url": f"{base}/tag/{version}",
            "published_at": "2026-12-07T00:00:00Z",
            "assets": [
                {"name": name, "size": size, "browser_download_url": f"{base}/download/{version}/{name}"}
                for name, size in {
                    "serverboard-1.0.dmg": 200000000,
                    "serverboard-server-linux-x86_64.tar.gz": 40000000,
                    "serverboard-server-windows-x64.zip": 30000000,
                }.items()
            ],
        }
        result, _ = updater.github_release(repo, release)
        self.assertEqual(result["packages"], [
            {"platform": "linux", "size_min": 40000000, "size_max": 40000000},
            {"platform": "macos", "size_min": 200000000, "size_max": 200000000},
            {"platform": "windows", "size_min": 30000000, "size_max": 30000000},
        ])

    def test_an_app_that_is_itself_a_server_keeps_its_own_packages(self):
        # Synthetic release metadata, written here: no upstream code or fixture copied.
        # The repository name already says what the app is: its archives are the download, while a
        # command-line client published beside them stays out of the interval.
        repo = "example/dns-server"
        base = f"https://github.com/{repo}/releases"
        version = "v1.0"
        release = {
            "tag_name": version,
            "html_url": f"{base}/tag/{version}",
            "published_at": "2026-12-07T00:00:00Z",
            "assets": [
                {"name": name, "size": size, "browser_download_url": f"{base}/download/{version}/{name}"}
                for name, size in {
                    "dns-server-1.0-linux-x86_64.tar.gz": 40000000,
                    "dns-server-1.0-linux-arm64.tar.gz": 39000000,
                    "dns-server-cli-1.0-linux-x86_64.tar.gz": 5000000,
                }.items()
            ],
        }
        result, _ = updater.github_release(repo, release)
        self.assertEqual(result["packages"], [
            {"platform": "linux", "size_min": 39000000, "size_max": 40000000},
        ])

    def test_debug_symbols_policy_templates_and_seconv_stay_out_of_the_interval(self):
        # Synthetic release metadata, written here: no upstream code or fixture copied (#377, #378).
        for repo, names in {
            "example/solidish": {
                "solidish-1.0-windows-x64.msi": 90000000,
                "solidish-1.0-windows-arm64.msi": 80000000,
                "solidish-1.0-windows-x64.pdb.zip": 400000000,
                "solidish-1.0-windows-policy-templates.zip": 9000,
            },
            "example/subtitler": {
                "SubtitlerApp-1.0-Windows-x64.zip": 110000000,
                "SubtitlerApp-1.0-Windows-ARM64.zip": 100000000,
                "SeConv-Windows-x64.zip": 41000000,
                "SeConv-Windows-ARM64.zip": 40000000,
            },
        }.items():
            base = f"https://github.com/{repo}/releases"
            release = {
                "tag_name": "v1.0", "html_url": f"{base}/tag/v1.0", "published_at": "2026-12-07T00:00:00Z",
                "assets": [{"name": n, "size": z, "browser_download_url": f"{base}/download/v1.0/{n}"}
                           for n, z in names.items()],
            }
            result, _ = updater.github_release(repo, release)
            real = [z for n, z in names.items() if n.startswith(("solidish-1.0-windows-x64.msi", "solidish-1.0-windows-arm64.msi", "SubtitlerApp"))]
            self.assertEqual(result["packages"], [
                {"platform": "windows", "size_min": min(real), "size_max": max(real)}])

    def test_card_without_receipt_keeps_the_interval(self):
        # CodeNomad v1.3.0 (ticket #324) has no receipt on Linux: the launcher installs
        # nothing of it, so the card keeps the interval instead of weighing the Tauri file
        # it cannot install (review of #533). Elsewhere the choice is unknown too.
        # Three app builds per system plus a server (#299).
        repo = "NeuralNomadsAI/CodeNomad"
        base = f"https://github.com/{repo}/releases"
        tag = "v1.3.0"
        sizes = {
            "CodeNomad-Electron-linux-x64-1.3.0.deb": 162418992,
            "CodeNomad-Rune-linux-arm64-1.3.0.AppImage": 58812936,
            "CodeNomad-Rune-linux-x64-1.3.0.AppImage": 61467128,
            "CodeNomad-Server-linux-arm64-1.3.0.tar.gz": 25827174,
            "CodeNomad-Server-linux-x64-1.3.0.tar.gz": 26710638,
            "CodeNomad-Tauri-linux-x64-1.3.0.AppImage": 213727736,
            "CodeNomad-Electron-macos-arm64-1.3.0.zip": 205643871,
            "CodeNomad-Electron-macos-x64-1.3.0.zip": 211445638,
            "CodeNomad-Rune-macos-arm64-1.3.0.app.tar.gz": 58441633,
            "CodeNomad-Rune-macos-x64-1.3.0.app.tar.gz": 61992892,
            "CodeNomad-Tauri-macos-arm64-1.3.0.app.tar.gz": 139035165,
            "CodeNomad-Tauri-macos-arm64-1.3.0.zip": 144544445,
            "CodeNomad-Tauri-macos-x64-1.3.0.app.tar.gz": 140449971,
            "CodeNomad-Tauri-macos-x64-1.3.0.zip": 146228029,
            "CodeNomad-Server-macos-arm64-1.3.0.tar.gz": 25499217,
            "CodeNomad-Server-macos-x64-1.3.0.tar.gz": 26708515,
            "CodeNomad-Electron-windows-x64-1.3.0.zip": 233339954,
            "CodeNomad-Rune-windows-x64-1.3.0-setup.exe": 62912512,
            "CodeNomad-Tauri-windows-x64-1.3.0.exe": 85202327,
            "CodeNomad-Server-windows-x64-1.3.0.zip": 27948102,
        }
        release = {
            "tag_name": tag, "html_url": f"{base}/tag/{tag}", "published_at": "2026-12-05T00:00:00Z",
            "assets": [{"name": name, "size": size, "browser_download_url": f"{base}/download/{tag}/{name}"}
                       for name, size in sizes.items()],
        }
        result, _ = updater.github_release(repo, release, "codenomad")
        self.assertEqual(result["packages"], [
            {"platform": "linux", "size_min": 58812936, "size_max": 213727736},
            {"platform": "macos", "size_min": 58441633, "size_max": 211445638},
            {"platform": "windows", "size_min": 62912512, "size_max": 233339954},
        ])
        # Without the app the watcher cannot know the choice: the interval stays everywhere.
        result, _ = updater.github_release(repo, release)
        self.assertEqual(result["packages"], [
            {"platform": "linux", "size_min": 58812936, "size_max": 213727736},
            {"platform": "macos", "size_min": 58441633, "size_max": 211445638},
            {"platform": "windows", "size_min": 62912512, "size_max": 233339954},
        ])

    def test_card_weighs_the_receipted_codenomad(self):
        # A receipted release weighs the receipted file, the one Install takes: CodeNomad
        # v1.2.0 on Linux x64 weighs the Tauri AppImage, not the Rune minimum (#324).
        repo = "NeuralNomadsAI/CodeNomad"
        base = f"https://github.com/{repo}/releases"
        tag = "v1.2.0"
        sizes = {
            "CodeNomad-Rune-linux-x64-1.2.0.AppImage": 61000000,
            "CodeNomad-Tauri-linux-x64-1.2.0.AppImage": 229386744,
        }
        release = {
            "tag_name": tag, "html_url": f"{base}/tag/{tag}", "published_at": "2026-12-05T00:00:00Z",
            "assets": [{"name": name, "size": size, "browser_download_url": f"{base}/download/{tag}/{name}"}
                       for name, size in sizes.items()],
        }
        result, _ = updater.github_release(repo, release, "codenomad")
        self.assertEqual(result["packages"], [
            {"platform": "linux", "size_min": 229386744, "size_max": 229386744},
        ])

    def test_card_weighs_the_receipted_file(self):
        # A release with a receipt weighs the receipted file even when the variant matches
        # several files (#324). Synthetic release metadata, written here: no upstream code or
        # fixture copied; names and receipt sizes are the published ones.
        cases = [
            ("beekeeper-studio", "beekeeper-studio/beekeeper-studio", "v6.3.5", {
                "Beekeeper-Studio-6.3.5-arm64.AppImage": 363233178,
                "Beekeeper-Studio-6.3.5.AppImage": 364281356,
                "Beekeeper-Studio-6.3.5-x86_64.flatpak": 232836216,
            }, {"platform": "linux", "size_min": 364281356, "size_max": 364281356}),
            ("koboldcpp", "LostRuins/koboldcpp", "v1.126.2", {
                "koboldcpp-linux-x64-nocuda": 109352008,
                "koboldcpp-linux-x64-cuda": 668218528,
            }, {"platform": "linux", "size_min": 109352008, "size_max": 109352008}),
        ]
        for app_id, repo, tag, sizes, package in cases:
            with self.subTest(app=app_id):
                base = f"https://github.com/{repo}/releases"
                release = {
                    "tag_name": tag, "html_url": f"{base}/tag/{tag}", "published_at": "2026-12-05T00:00:00Z",
                    "assets": [{"name": name, "size": size, "browser_download_url": f"{base}/download/{tag}/{name}"}
                               for name, size in sizes.items()],
                }
                result, _ = updater.github_release(repo, release, app_id)
                self.assertIn(package, result["packages"])

    def test_card_weighs_the_receipted_windows_msi_for_anicraft(self):
        # AniCraft v0.3.0 (current catalog tag): the watcher weighs the receipted MSI, not
        # the interval with the setup sidecar (#324, review of #533). The receipted name and
        # size are the published ones; the sidecar size is the catalog minimum from the
        # original refresh, its name follows the house setup naming (inclusion as a Windows
        # installer is checked below, offline). Without the app the watcher cannot know the
        # choice and the interval stays, as before.
        repo = "storytold/anicraft"
        base = f"https://github.com/{repo}/releases"
        tag = "v0.3.0"
        sizes = {
            "anicraft-0.3.0-windows-x64.msi": 29470720,
            "anicraft-0.3.0-windows-x64-setup.exe": 26714112,
        }
        release = {
            "tag_name": tag, "html_url": f"{base}/tag/{tag}", "published_at": "2026-11-28T00:00:00Z",
            "assets": [{"name": name, "size": size, "browser_download_url": f"{base}/download/{tag}/{name}"}
                       for name, size in sizes.items()],
        }
        for name in sizes:
            self.assertEqual(updater.package_platform(name, repo), "windows")
        result, _ = updater.github_release(repo, release, "anicraft")
        self.assertIn({"platform": "windows", "size_min": 29470720, "size_max": 29470720}, result["packages"])
        result, _ = updater.github_release(repo, release)
        self.assertIn({"platform": "windows", "size_min": 26714112, "size_max": 29470720}, result["packages"])

    def test_card_weighs_a_historic_receipted_windows_msi(self):
        # MailCraft v0.15.0: a historic tag with a receipt. The card weighs the receipted
        # MSI once the index carries it; until then the interval stays (red before the
        # historic enumeration, green after). Receipted name and size are the published ones.
        repo = "UCSLabs/mailcraft"
        base = f"https://github.com/{repo}/releases"
        tag = "v0.15.0"
        sizes = {
            "mailcraft-0.15.0-windows-x64.msi": 29908992,
            "mailcraft-0.15.0-windows-x64-setup.exe": 27000000,
        }
        release = {
            "tag_name": tag, "html_url": f"{base}/tag/{tag}", "published_at": "2026-10-02T00:00:00Z",
            "assets": [{"name": name, "size": size, "browser_download_url": f"{base}/download/{tag}/{name}"}
                       for name, size in sizes.items()],
        }
        result, _ = updater.github_release(repo, release, "mailcraft")
        self.assertIn({"platform": "windows", "size_min": 29908992, "size_max": 29908992}, result["packages"])

    def test_card_weighs_the_receipted_windows_msi(self):
        # A Windows release with a receipt weighs the receipted MSI, the one Install takes:
        # Mailcraft v0.16.0 (verified on Windows x64) weighs its installer, not the interval
        # with the setup sidecar (#324). The receipted name and size are the published ones;
        # the exact row comes from crates/core/card-weights.json, regenerated from the receipts,
        # so this test fails until the file carries the Windows rows.
        repo = "UCSLabs/mailcraft"
        base = f"https://github.com/{repo}/releases"
        tag = "v0.16.0"
        sizes = {
            "mailcraft-0.16.0-windows-x64.msi": 32894976,
            "mailcraft-0.16.0-windows-x64-setup.exe": 31000000,
        }
        release = {
            "tag_name": tag, "html_url": f"{base}/tag/{tag}", "published_at": "2026-12-05T00:00:00Z",
            "assets": [{"name": name, "size": size, "browser_download_url": f"{base}/download/{tag}/{name}"}
                       for name, size in sizes.items()],
        }
        result, _ = updater.github_release(repo, release, "mailcraft")
        self.assertIn({"platform": "windows", "size_min": 32894976, "size_max": 32894976}, result["packages"])

    def test_flathub_fallback_keeps_the_curated_source_link(self):
        # The card links the official downloads page; Flathub only supplies version and date (#379).
        curated = "https://example.org/downloads/"
        self.catalog[1]["release"]["source"] = curated
        self.catalog[1]["release"]["version"] = "3.0.0"
        report, _, _ = self.refresh()
        self.assertEqual(self.catalog[1]["release"]["source"], curated)
        gimp = next(change for change in report["changes"] if change["id"] == "gimp")
        self.assertEqual(gimp["release"]["source"], curated)
        self.assertNotEqual(self.catalog[1]["release"]["version"], "3.0.0")

    def test_openrefine_recognizes_only_the_official_linux_archive(self):
        repo = "OpenRefine/OpenRefine"
        tag = "3.10.1"
        url = f"https://github.com/{repo}/releases"
        release = {
            "tag_name": tag, "html_url": f"{url}/tag/{tag}", "published_at": "2026-11-01T00:00:00Z",
            "assets": [
                {"name": name, "size": size, "browser_download_url": f"{url}/download/{tag}/{name}"}
                for name, size in {
                    f"openrefine-linux-{tag}.tar.gz": 148777227,
                    f"openrefine-src-{tag}.tar.gz": 9000000,
                    "openrefine-linux-3.10.0.tar.gz": 180000000,
                }.items()
            ],
        }
        result, _ = updater.github_release(repo, release)
        self.assertEqual(result["packages"], [
            {"platform": "linux", "size_min": 148777227, "size_max": 148777227},
        ])
        release["assets"][0]["browser_download_url"] = "https://example.org/openrefine.tar.gz"
        result, _ = updater.github_release(repo, release)
        self.assertEqual(result["packages"], [])

    def test_approved_evidence_requires_exact_source_and_changelog_line(self):
        rule, = updater.json_file(updater.ROOT / "tools/release-evidence.json")
        original = deepcopy(self.shifter)
        changed = {**rule, "release_source": "https://github.com/example/other/releases/tag/v0.5.0"}
        report, proposals, _ = updater.refresh(deepcopy(self.catalog), self.shifter, {}, set(), AS_OF, [changed])
        self.assertEqual(report["shifter_updates"], [])
        self.assertEqual(proposals[0]["status"], "needs_review")
        self.assertEqual(self.shifter, original)

        changed = {**rule, "line": "Added a synthetic test entry"}
        report, proposals, _ = updater.refresh(deepcopy(self.catalog), self.shifter, {}, set(), AS_OF, [changed])
        self.assertEqual(report["shifter_updates"], [])
        self.assertEqual(proposals[0]["status"], "needs_review")
        self.assertEqual(self.shifter, original)

        report, proposals, baseline = updater.refresh(self.catalog, self.shifter, {}, set(), AS_OF, [rule])
        self.assertEqual(proposals, [])
        self.assertEqual(report["shifter_updates"], [{
            "id": "meetily", "version": "v0.5.0", "profile": "granola", "feature": "transcript",
            "source": rule["evidence"]["source"],
        }])
        self.assertEqual(self.shifter["checked_on"], AS_OF)
        self.assertEqual(self.shifter["profiles"][0]["candidates"][0]["evidence"]["transcript"], rule["evidence"])

        report, proposals, _ = updater.refresh(self.catalog, self.shifter, baseline["apps"], set(), "2026-11-28", [rule])
        self.assertEqual(report["shifter_updates"], [])
        self.assertEqual(proposals, [])
        self.assertEqual(self.shifter["checked_on"], AS_OF)

    def test_cli_dry_run_and_new_snapshot_leave_inputs_untouched(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            catalog_path, shifter_path = root / "catalog.json", root / "shifter.json"
            catalog_path.write_text(json.dumps(self.catalog), encoding="utf-8")
            shifter_path.write_text(json.dumps(self.shifter), encoding="utf-8")
            original = catalog_path.read_bytes(), shifter_path.read_bytes()
            flags = ["--catalog", str(catalog_path), "--shifter", str(shifter_path), "--as-of", AS_OF]
            stdout = io.StringIO()
            with redirect_stdout(stdout):
                updater.main(flags)
            self.assertEqual(set(root.iterdir()), {catalog_path, shifter_path})

            output = root / "snapshot"
            with redirect_stdout(io.StringIO()):
                updater.main([*flags, "--output", str(output)])
            self.assertEqual({path.name for path in output.iterdir()},
                             {"curated.json", "shifter.json", "release-report.json", "shifter-proposals.json", "release-notes.json"})
            report = json.loads(stdout.getvalue())
            self.assertEqual(report["catalog"], updater.json_file(output / "release-report.json"))
            self.assertEqual(report["shifter_proposals"], updater.json_file(output / "shifter-proposals.json"))
            self.assertEqual(original, (catalog_path.read_bytes(), shifter_path.read_bytes()))
            saved = (output / "release-report.json").read_bytes()
            with redirect_stdout(io.StringIO()), patch.object(sys, "stderr", io.StringIO()):
                with self.assertRaises(SystemExit) as exit_code:
                    updater.main([*flags, "--output", str(output)])
            self.assertEqual(exit_code.exception.code, 1)
            self.assertEqual((output / "release-report.json").read_bytes(), saved)


if __name__ == "__main__":
    unittest.main()
