import sys
import tempfile
import unittest
from datetime import date
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import catalogo_appimagehub as tool

TODAY = date(2026, 12, 13)
DIGEST = "sha256:" + "ab" * 32


def release(repo, asset, tag="v1.2.0", stars=40, license="MIT"):
    return {"tag_name": tag, "draft": False, "prerelease": False, "published_at": "2026-11-01T10:00:00Z",
            "stars": stars, "license": license, "html_url": "https://example.test",
            "assets": [{"name": asset, "size": 1000, "digest": DIGEST,
                        "browser_download_url": f"https://github.com/{repo}/releases/download/{tag}/{asset}"}]}


def feed_entry(name, repo, description="A small tool"):
    return {"name": name, "repo": repo, "categories": ["Utility"], "description": description, "feed_license": "MIT"}


class FeedTests(unittest.TestCase):
    def test_only_entries_with_a_github_repository_are_kept_once(self):
        feed = {"items": [
            {"name": "A", "links": [{"type": "GitHub", "url": "o/a"}]},
            {"name": "A again", "links": [{"type": "GitHub", "url": "O/A"}]},
            {"name": "B", "links": [{"type": "Download", "url": "https://example.test/b"}]},
        ]}
        kept, refused = tool.feed_entries(feed)
        self.assertEqual([entry["repo"] for entry in kept], ["o/a"])
        self.assertEqual(sum(refused.values()), 2)


class BuildTests(unittest.TestCase):
    def build(self, entries, releases, readme="Plain notes about the app.", reserved=()):
        def read(repos, save):
            for repo in repos:
                save(repo, releases[repo])
            return {}

        detail = {"description": "desc", "homepageUrl": "", "isArchived": False, "repositoryTopics": {"nodes": []},
                  "defaultBranchRef": {"target": {"oid": "c" * 40}}}
        with tempfile.TemporaryDirectory() as tmp, \
                mock.patch.object(tool, "tagged_license", return_value={"tag": "v1.2.0", "license": "MIT",
                                                                         "source": "https://github.com/o/r/blob/v1.2.0/LICENSE"}), \
                mock.patch.object(tool, "graphql_details", side_effect=lambda repos: {repo: detail for repo in repos}), \
                mock.patch.object(tool, "fetch_readme", return_value={"text": readme, "name": "README.md"}):
            return tool.build(entries, list(reserved), Path(tmp), TODAY, read=read)

    def test_an_appimage_with_a_published_hash_becomes_a_candidate(self):
        result = self.build([feed_entry("Notes App", "o/notes-app")],
                            {"o/notes-app": release("o/notes-app", "Notes-App-1.2.0-x86_64.AppImage")})
        (row,) = result["candidates"]
        self.assertEqual(row["packages"]["linux/x64"]["scan"]["kind"], "AppImage")
        self.assertEqual(row["packages"]["linux/x64"]["release"]["sha256"], "ab" * 32)
        self.assertEqual(row["documentation"]["source"], f"https://github.com/o/notes-app/blob/{'c' * 40}/README.md")
        self.assertEqual(result["controls"][row["identity"]][0]["kind"], "none")

    def test_what_the_catalog_already_has_or_cannot_install_is_refused_with_a_reason(self):
        entries = [feed_entry("Held", "o/held"), feed_entry("Debby", "o/debby"), feed_entry("Rolling", "o/rolling"),
                   feed_entry("Ai Thing", "o/ai-thing")]
        releases = {"o/held": release("o/held", "Held-x86_64.AppImage"), "o/debby": release("o/debby", "debby_1.2.0_amd64.deb"),
                    "o/rolling": release("o/rolling", "Rolling-x86_64.AppImage", tag="continuous"),
                    "o/ai-thing": release("o/ai-thing", "Ai-Thing-x86_64.AppImage")}
        reserved = [{"id": "held", "name": "Held", "repo": "https://github.com/o/held", "website": None}]
        result = self.build(entries, releases, reserved=reserved)
        self.assertEqual(result["candidates"], [])
        self.assertIn("già presente (repository)", result["scrap"]["o/held"])
        self.assertIn("nessuna ricetta generica", result["scrap"]["o/debby"])
        self.assertIn("tag mobile", result["scrap"]["o/rolling"])
        self.assertIn("spazio dei nomi", result["scrap"]["o/ai-thing"])

    def test_a_readme_that_documents_an_api_or_mcp_leaves_the_access_to_be_checked(self):
        result = self.build([feed_entry("Mcp App", "o/mcp-app")], {"o/mcp-app": release("o/mcp-app", "Mcp-App-x86_64.AppImage")},
                            readme="It ships an MCP server and a REST API.")
        self.assertEqual(result["candidates"], [])
        self.assertEqual(result["scrap"]["o/mcp-app"], "controllo agente da accertare")

    def test_a_licence_outside_the_free_list_is_refused(self):
        result = self.build([feed_entry("Closed", "o/closed")],
                            {"o/closed": release("o/closed", "Closed-x86_64.AppImage", license="NOASSERTION")})
        self.assertEqual(result["scrap"]["o/closed"], "licenza non libera o non riconosciuta")


if __name__ == "__main__":
    unittest.main()
