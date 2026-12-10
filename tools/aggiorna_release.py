"""Controlla i rilasci stabili e raccoglie proposte SH*FTER dai changelog ufficiali."""

import argparse
import hashlib
import http.client
import json
import re
import subprocess
from collections import Counter, defaultdict
from datetime import UTC, date, datetime
from html.parser import HTMLParser
from pathlib import Path
from tempfile import TemporaryDirectory
from urllib.parse import quote, unquote, urlsplit
from urllib.request import HTTPRedirectHandler, Request, build_opener

ROOT = Path(__file__).resolve().parents[1]
REPO = re.compile(r"https://github\.com/([\w.-]+/[\w.-]+)/?")
# `release.source` di una scheda GitHub: la release letta nel repo che la pubblica, che può non essere quello del codice (#136).
SOURCE_TAG = re.compile(r"https://github\.com/([\w.-]+/[\w.-]+)/releases/tag/([^\s?#]+)")
FLATPAK = re.compile(r"https://flathub\.org/apps/([\w.-]+)")
VERSION = re.compile(r"(?:[vV]|release-)?(\d+(?:\.\d+)*)(?:\+[\w.-]+)?")
GODOT_REPO = "godotengine/godot"
GODOT_BUILDS = "godotengine/godot-builds"
GODOT_TAG = re.compile(r"\d+\.\d+(?:\.\d+)?-stable")
OPENREFINE_REPO = "openrefine/openrefine"
OPENCODE_REPO = "anomalyco/opencode"
OPENCODE_FEED = "https://opencode.ai/update/api/latest/desktop/opencode/"
OPENCODE_TAG = re.compile(r"v2\.(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)")
OPENCODE_PACKAGE = re.compile(
    r"opencode-desktop-(?:mac-(?:arm64|x64)\.dmg|win-(?:arm64|x64)\.exe|"
    r"linux-(?:(?:amd64|arm64)\.deb|(?:x86_64|aarch64)\.rpm|(?:x86_64|arm64)\.AppImage))"
)
RELEASE_REPOSITORIES = {
    ("godot-engine", GODOT_REPO): GODOT_BUILDS,
    ("nextcloud-desktop", "nextcloud/desktop"): "nextcloud-releases/desktop",
}
PREVIEW = re.compile(r"\b(?:alpha|beta|nightly|preview|pre[- ]?release|rc)\d*\b", re.I)
PREVIEW_TAG = re.compile(r"^((?:v|release-)?\d+(?:\.\d+)*)-(?:alpha|beta|nightly|preview|pre-release|prerelease|rc)\d*(?:[.-]\d+)*$", re.I)
# A command-line client, an MCP bridge or a standalone server shipped inside the same release
# is a companion download, not the file the card reports (#299). The word must be a whole token
# of the file name, so "vpnclient" or "AdGuardHome" never match, and it must not be a word of the
# repository name, so an app that is itself a server keeps its own packages.
# "seconv" is the command-line converter Subtitle Edit publishes beside its app (#377).
COMPANION_TOKENS = frozenset({"cli", "mcp", "server", "seconv"})
TOKEN_SPLIT = re.compile(r"[-_.]+")
WINDOWS_INSTALLER = re.compile(
    r"(?:^|[-_])(?:setup|installer)(?:[-_]v?\d+(?:\.\d+)*)?(?:[-_](?:x64|x86|arm64|amd64|aarch64))?\.exe$"
)
FEATURE = re.compile(
    r"^(?:feat(?:\([^)]*\))?!?:|add(?:s|ed)?\b|introduc(?:e|es|ed)\b|"
    r"supports?\b|new\b|remove(?:s|d)?\b|deprecat(?:e|es|ed)\b)", re.I
)
MAX_FLATHUB_BYTES = 4 * 1024 * 1024
MAX_PAGE_BYTES = 3 * 1024 * 1024
MIN_PAGE_TEXT = 200
EVIDENCE_STATES = {"supported", "partial", "unsupported", "unverified"}


class SameOriginRedirect(HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        dst = urlsplit(newurl)
        if dst.scheme != "https" or dst.netloc != urlsplit(req.full_url).netloc:
            raise ValueError("Redirect verso una fonte diversa")
        return super().redirect_request(req, fp, code, msg, headers, newurl)


def https_json(url, maximum_bytes):
    request = Request(url, headers={"Accept": "application/json", "User-Agent": "ShiftAnything-Catalog/1.0"})
    with build_opener(SameOriginRedirect()).open(request, timeout=20) as res:
        payload = res.read(maximum_bytes + 1)
        if len(payload) > maximum_bytes:
            raise ValueError(f"Risposta troppo grande: {url}")
        return json.loads(payload)


def flathub(path):
    return https_json(f"https://flathub.org/api/v2/{path}", MAX_FLATHUB_BYTES)


def github(repo, *, tag=None):
    release = f"tags/{tag}" if tag is not None else "latest"
    result = subprocess.run(
        ["gh", "api", "--hostname", "github.com", "-X", "GET", f"repos/{repo}/releases/{release}"],
        check=False, capture_output=True, text=True, timeout=30,
    )
    if result.returncode:
        if "(HTTP 404)" in result.stderr:
            return None
        raise ValueError(f"GitHub API non disponibile per {repo}: {result.stderr.strip()}")
    return json.loads(result.stdout)


def github_api(endpoint):
    result = subprocess.run(
        ["gh", "api", "--hostname", "github.com", "-X", "GET", endpoint],
        check=False, capture_output=True, text=True, timeout=30,
    )
    if result.returncode:
        raise ValueError(f"GitHub API non disponibile per {endpoint.split('?')[0]}")
    return json.loads(result.stdout)


def package_platform(name, repo=""):
    lower = name.lower()
    # Preserve the native formats recognized before archive/binary inference.
    if lower.endswith((".dmg", ".pkg")):
        return "macos"
    if lower.endswith((".msi", "installer.exe")) or WINDOWS_INSTALLER.search(lower):
        return "windows"
    if lower.endswith((".appimage", ".deb", ".rpm", ".flatpak", ".pkg.tar.zst")) or re.search(
        r"-artifact-appimage-(?:x86_64|aarch64)\.zip$", lower
    ):
        return "linux"
    # Apply auxiliary-file exclusions only to the newly inferred formats.
    # Debug symbols (`.pdb.zip`) and policy templates are not what a user installs (#378).
    if (re.search(r"(?:portable|symbols|dsym|policy[-_]?templates)", lower)
            or re.search(r"(?:^|[-_.])(?:src|sources?|pdb)(?:[-_.]|$)", lower)):
        return None
    if lower.endswith((".exe", ".msix", ".appx")):
        return "windows"
    # These two publishers omit the OS from their Mac archive names.
    if (repo.lower() == "lwouis/alt-tab-macos" and re.fullmatch(r"alttab-\d+(?:\.\d+)+\.zip", lower)
            or repo.lower() == "desktop/desktop" and re.fullmatch(r"github\.desktop-(?:arm64|x64)\.zip", lower)):
        return "macos"
    archive = lower.endswith((".zip", ".tgz", ".tar.gz", ".tar.xz", ".tar.zst"))
    binary = re.search(r"(?:[-_])(?:arm64|amd64|aarch64|x86_64|x64|x86|armv7|riscv64|loongarch64)"
                       r"(?:[-_](?:nocuda|oldpc|\d+(?:\.\d+)*))?$", lower)
    if archive or binary:
        marker = re.search(r"(?:^|[-_.])(macos|darwin|mac|linux|windows|win32|win64|win)(?:[-_.]|$)", lower)
        if marker:
            return {"macos": "macos", "darwin": "macos", "mac": "macos", "linux": "linux",
                    "windows": "windows", "win32": "windows", "win64": "windows", "win": "windows"}[marker[1]]
    return None


def companion_tool(name, repo=""):
    """True when a release file is a tool published next to the app, not the app itself (#299)."""
    own = {token for token in TOKEN_SPLIT.split(repo.rsplit("/", 1)[-1].lower()) if token}
    return any(token in COMPANION_TOKENS - own for token in TOKEN_SPLIT.split(name.lower()))


def version_key(value):
    if isinstance(value, str) and GODOT_TAG.fullmatch(value):
        value = value.removesuffix("-stable")
    match = VERSION.fullmatch(value) if isinstance(value, str) else None
    if not match:
        return None
    components = tuple(map(int, match[1].split(".")))
    while len(components) > 1 and components[-1] == 0:
        components = components[:-1]
    return components


def card_variants():
    """Install variants the cards weigh, from the receipts (`crates/core/card-variants.json`).

    Generated from `linux_lot`, `linux_receipts` and `mac_receipts` by
    `cargo run -q -p artcraft-launcher-core --example card_variants`; the launcher itself keeps
    installing only a file with a receipt. Missing or unreadable file: no card narrows (#324).
    """
    global _CARD_VARIANTS
    try:
        return _CARD_VARIANTS
    except NameError:
        pass
    variants = {}
    try:
        document = json.loads((ROOT / "crates/core/card-variants.json").read_text(encoding="utf-8"))
        if isinstance(document, dict) and document.get("schema") == 1 and isinstance(document.get("variants"), list):
            for entry in document["variants"]:
                if (isinstance(entry, dict) and isinstance(entry.get("id"), str) and isinstance(entry.get("platform"), str)
                        and isinstance(entry.get("prefix"), str) and isinstance(entry.get("suffix"), str)):
                    variants[(entry["id"], entry["platform"])] = (entry["prefix"], entry["suffix"])
    except (OSError, ValueError):
        variants = {}
    _CARD_VARIANTS = variants
    return variants


def card_exact():
    """Receipted files the cards weigh exactly, by app, platform and release tag.

    Same source as `card_variants`: `crates/core/card-variants.json`. Missing or unreadable
    file: no card narrows (#324).
    """
    global _CARD_EXACT
    try:
        return _CARD_EXACT
    except NameError:
        pass
    exact = {}
    try:
        document = json.loads((ROOT / "crates/core/card-variants.json").read_text(encoding="utf-8"))
        if isinstance(document, dict) and document.get("schema") == 1 and isinstance(document.get("exact"), list):
            for entry in document["exact"]:
                if (isinstance(entry, dict) and isinstance(entry.get("id"), str) and isinstance(entry.get("platform"), str)
                        and isinstance(entry.get("tag"), str) and isinstance(entry.get("name"), str)
                        and type(entry.get("size")) is int):
                    exact[(entry["id"], entry["platform"], entry["tag"])] = (entry["name"], entry["size"])
    except (OSError, ValueError):
        exact = {}
    _CARD_EXACT = exact
    return exact


def card_choice(app_id, platform, tag, items):
    """The weight the card shows for one platform: the receipted file when the release has one
    and carries it, else the single file of the install variant when exactly one of
    `[(name, size)]` matches, else every size, and the card keeps its interval.
    Same rule as `platform::card_asset` in `crates/core`, from the same receipt data (#324).
    """
    if app_id:
        exact = card_exact().get((app_id, platform, tag))
        if exact is not None and exact in items:
            return [exact[1]]
        variant = card_variants().get((app_id, platform))
        if variant is not None:
            prefix, suffix = variant
            matches = [size for name, size in items
                       if len(name) > len(prefix) + len(suffix) and name.startswith(prefix) and name.endswith(suffix)]
            if len(matches) == 1:
                return matches
    return [size for _, size in items]


def github_release(repo, data, app_id=None):
    if not data or data.get("draft") or data.get("prerelease"):
        return None
    version = data["tag_name"]
    if version_key(version) is None or PREVIEW.search(data.get("name") or ""):
        return None
    if repo == GODOT_BUILDS and not GODOT_TAG.fullmatch(version):
        return None
    if repo == OPENCODE_REPO and not OPENCODE_TAG.fullmatch(version):
        return None

    def release_path(kind, suffix):
        return f"/{repo}/releases/{kind}/{suffix}"

    def official(url, path):
        parsed = urlsplit(url)
        prefix = f"/{repo}"
        return (parsed.scheme == "https" and parsed.netloc == "github.com"
                and not parsed.query and not parsed.fragment
                and parsed.path[:len(prefix)].lower() == prefix.lower()
                and unquote(parsed.path[len(prefix):]) == path[len(prefix):])

    if not official(data["html_url"], release_path("tag", version)):
        raise ValueError("Il rilascio non appartiene al repository richiesto")
    packages = defaultdict(list)
    companions = defaultdict(list)
    for asset in data["assets"]:
        name, size = asset["name"], asset["size"]
        platform = package_platform(name, repo)
        if repo == GODOT_BUILDS and platform == "macos" and name.lower().endswith(".zip"):
            platform = "macos" if name == f"Godot_v{version}_macos.universal.zip" else None
        if repo.lower() == OPENREFINE_REPO and name.lower().endswith(".tar.gz"):
            platform = "linux" if name == f"openrefine-linux-{version}.tar.gz" else None
        if repo == OPENCODE_REPO:
            if not OPENCODE_PACKAGE.fullmatch(name):
                continue
            if name.endswith(".exe"):
                platform = "windows"
        expected = release_path("download", f"{version}/{name}")
        if platform and type(size) is int and size > 0 and official(asset["browser_download_url"], expected):
            # Companion tools widen the download interval of the real packages (#299), but they
            # still count for a platform the release cannot reach any other way, because some
            # catalog apps are themselves a server or a command-line program.
            (companions if companion_tool(name, repo) else packages)[platform].append((name, size))
    for platform, items in companions.items():
        if platform not in packages:
            packages[platform].extend(items)
    notes = list(markdown_lines(data.get("body") or "", repo))
    return {
        "version": version, "date": date.fromisoformat(data["published_at"][:10]).isoformat(),
        "source": data["html_url"],
        "packages": [
            # Where the launcher takes one file, the card weighs that file; elsewhere the
            # interval stays, from the same receipt data as `platform::card_asset` (#324).
            {"platform": platform, "size_min": min(sizes), "size_max": max(sizes)}
            for platform, sizes in sorted(
                (platform, card_choice(app_id, platform, version, items)) for platform, items in packages.items()
            )
        ],
    }, notes


def markdown_lines(body, repo):
    fence = None
    for raw in body.splitlines():
        line = raw.strip()
        marker = re.match(r"^(`{3,}|~{3,})", line)
        if marker:
            if fence is None:
                fence = marker[1]
            elif marker[1].startswith(fence):
                fence = None
            continue
        item = re.match(r"^(?:[-*+]|\d+[.)])\s+(.+)$", line)
        if not fence and item:
            clean = re.sub(rf" by @[\w-]+ in https://github\.com/{re.escape(repo)}/pull/\d+$", "", item[1],
                           flags=re.I)
            if clean:
                yield clean


class ChangelogItems(HTMLParser):
    def __init__(self):
        super().__init__()
        self.lines = []
        self.current = None
        self.container = None

    def handle_starttag(self, tag, attrs):
        if tag in {"li", "p"} and self.current is None:
            self.current = []
            self.container = tag

    def handle_data(self, data):
        if self.current is not None:
            self.current.append(data)

    def handle_endtag(self, tag):
        if tag == self.container:
            self.lines.append(" ".join("".join(self.current).split()))
            self.current = None
            self.container = None


def flatpak_release(app_id):
    stream = flathub(f"appstream/{app_id}")
    if stream.get("id") != app_id:
        raise ValueError(f"Identità Flathub errata per {app_id}")
    releases = [item for item in stream.get("releases", [])
                if item.get("type") == "stable" and version_key(item.get("version")) is not None]
    if not releases:
        return None

    def released_on(item):
        if item.get("date"):
            return date.fromisoformat(item["date"]).isoformat()
        return datetime.fromtimestamp(int(item["timestamp"]), UTC).date().isoformat()

    latest = max(releases, key=lambda item: (released_on(item), version_key(item["version"])))
    notes = ChangelogItems()
    notes.feed(latest.get("description") or "")
    notes.close()
    return {
        "version": latest["version"], "date": released_on(latest),
        "source": f"https://flathub.org/apps/{app_id}", "packages": [],
    }, notes.lines


def update_flatpak_size(app, app_id, as_of):
    channel = next((entry for entry in (app.get("distribution") or [])
                    if entry["manager"] == "flatpak" and entry["id"] == app_id), None)
    if channel is None:
        return
    path = f"summary/{app_id}"
    summary = flathub(path)
    if not isinstance(summary, dict):
        raise ValueError(f"Riepilogo Flathub non valido per {app_id}")
    size = summary.get("download_size")
    source = f"https://flathub.org/api/v2/{path}"
    if type(size) is int and size > 0 and (
        channel.get("download_size") != size
        or channel.get("download_size_source") != source
        or not channel.get("download_size_checked")
    ):
        channel.update(download_size=size, download_size_source=source, download_size_checked=as_of)


def opencode_release(app_id=None):
    manifest = https_json(OPENCODE_FEED, 32 * 1024)
    if not isinstance(manifest, dict) or manifest.get("active") is not True:
        return None
    if (manifest.get("channel"), manifest.get("distribution"), manifest.get("name")) != ("latest", "opencode", "desktop"):
        return None
    tag = f"v{manifest.get('version')}"
    if not OPENCODE_TAG.fullmatch(tag):
        return None
    release = github(OPENCODE_REPO, tag=tag)
    if not release or release.get("tag_name") != tag:
        return None
    return github_release(OPENCODE_REPO, release, app_id)


def release_for(app):
    source = (app.get("release") or {}).get("source") or ""
    if flatpak := FLATPAK.fullmatch(source):
        return flatpak_release(flatpak[1])
    repo = REPO.fullmatch(app.get("repo") or "")
    if repo and app.get("id") == "opencode" and repo[1].lower() == OPENCODE_REPO:
        return opencode_release(app.get("id"))
    if repo and (release_repo := RELEASE_REPOSITORIES.get((app.get("id"), repo[1].lower()))):
        return github_release(release_repo, github(release_repo), app.get("id"))
    if repo and (not source or source.lower().startswith(f"https://github.com/{repo[1]}/releases/".lower())):
        if published := github_release(repo[1], github(repo[1]), app.get("id")):
            return published
    for channel in app.get("distribution") or []:
        if channel.get("manager") == "flatpak" and (package := FLATPAK.fullmatch(channel.get("source") or "")):
            if package[1] == channel.get("id"):
                return flatpak_release(package[1])
    return None


def missing_tag(app):
    """(repo, tag) se la scheda indica una release GitHub che non esiste nel repo della sua fonte, altrimenti None.

    Il tag si cerca dove la fonte lo pubblica (`release.source`), non nel `repo` della scheda: invoke-community
    ha il codice in invoke-ai/InvokeAI e i pacchetti in invoke-ai/launcher (v1.8.5 esiste solo lì). Un 404 della
    release non basta: la pagina `/releases/tag/<tag>` esiste per ogni tag git, quindi si guarda anche il tag.
    Ogni altro errore di rete o di GitHub alza ValueError e non vale come assenza. Si guardano solo le fonti
    `https://github.com/<repo>/releases/tag/<tag>`: Flathub, GitLab e le pagine `/tree/...` restano fuori."""
    found = SOURCE_TAG.fullmatch((app.get("release") or {}).get("source") or "")
    if not found:
        return None
    repo, tag = found[1], unquote(found[2])
    if github(repo, tag=tag):
        return None
    refs = github_api(f"repos/{repo}/git/matching-refs/tags/{quote(tag, safe='/@+')}")
    if any(isinstance(ref, dict) and ref.get("ref") == f"refs/tags/{tag}" for ref in refs):
        return None
    return repo, tag


def notes_baseline(document):
    if not isinstance(document, dict) or document.get("schema") != 1 or not isinstance(document.get("apps"), dict):
        raise ValueError("Baseline dei changelog non valida")
    entries = document["apps"]
    for entry in entries.values():
        if (
            not isinstance(entry, dict)
            or version_key(entry.get("version")) is None
            or not isinstance(entry.get("source"), str)
            or not isinstance(entry.get("lines"), list)
            or not all(isinstance(line, str) for line in entry["lines"])
        ):
            raise ValueError("Riga della baseline dei changelog non valida")
    return entries


def apply_approved(shifter, approved, app_id, observed_version, release_source, lines):
    matched = set()
    updates = []
    for rule in approved.get((app_id, observed_version), []):
        if rule["release_source"] != release_source or rule["line"] not in lines:
            continue
        profile = next((item for item in shifter["profiles"] if item["id"] == rule["profile"]), None)
        feature = rule["feature"]
        if profile is None or feature not in {item["id"] for item in profile["features"]}:
            raise ValueError(f"Funzione SH*FTER sconosciuta: {rule['profile']}/{feature}")
        candidate = next((item for item in profile["candidates"] if item["app_id"] == app_id), None)
        if candidate is None:
            raise ValueError(f"App assente dal profilo {rule['profile']}: {app_id}")
        evidence = rule["evidence"]
        source = urlsplit(evidence["source"])
        note = evidence["note"]
        if (evidence["state"] not in EVIDENCE_STATES or source.scheme != "https" or not source.hostname
                or source.username is not None or source.password is not None or set(note) != {"it", "en"}
                or not all(isinstance(value, str) and value.strip() for value in note.values())):
            raise ValueError(f"Evidenza approvata non valida per {app_id}/{feature}")
        matched.add(rule["line"])
        if candidate["evidence"].get(feature) != evidence:
            candidate["evidence"][feature] = evidence
            updates.append({"id": app_id, "version": observed_version, "profile": profile["id"],
                            "feature": feature, "source": evidence["source"]})
    return matched, updates


def refresh(catalog, shifter, baseline, selected, as_of, rules=()):
    """Refresh release metadata and apply only explicitly approved comparison evidence."""
    notes = baseline.copy()
    profiles = defaultdict(list)
    for profile in shifter["profiles"]:
        for app in profile["candidates"]:
            profiles[app["app_id"]].append(profile["id"])
    approved = defaultdict(list)
    targets = set()
    for rule in rules:
        target = (rule["app_id"], rule["version"], rule["profile"], rule["feature"])
        if target in targets:
            raise ValueError(f"Regole approvate duplicate: {'/'.join(target)}")
        targets.add(target)
        approved[target[:2]].append(rule)
    report = {"checked": [], "changes": [], "unchanged": [], "skipped": [], "size_errors": [], "shifter_updates": [],
              "tag_inesistente": [], "tag_non_controllati": []}
    proposals = []

    def check_tag(app):
        """Una scheda la cui release non si è riletta in questo giro: il suo tag deve comunque esistere (#136)."""
        try:
            missing = missing_tag(app)
        except (OSError, ValueError, subprocess.TimeoutExpired):
            report["tag_non_controllati"].append(app["id"])
            return
        if missing:
            report["tag_inesistente"].append({"id": app["id"], "repo": missing[0], "tag": missing[1]})

    for app in catalog:
        app_id = app["id"]
        if selected and app_id not in selected:
            continue
        try:
            result = release_for(app)
        except (OSError, ValueError, KeyError, TypeError, subprocess.TimeoutExpired):
            report["skipped"].append({"id": app_id, "reason": "release_source_error"})
            continue
        if result is None:
            report["skipped"].append({"id": app_id, "reason": "no_stable_supported_source"})
            check_tag(app)
            continue
        before = app.get("release") or {}
        release, lines = result
        new_key = version_key(release["version"])
        old_version = before.get("version")
        old_key = version_key(old_version)
        previous_preview = PREVIEW_TAG.fullmatch(old_version) if old_key is None and isinstance(old_version, str) else None
        if previous_preview:
            old_key = version_key(previous_preview[1])
        if old_version and old_key is None:
            report["skipped"].append({"id": app_id, "reason": "incomparable_current_version"})
            check_tag(app)
            continue
        same_version = old_key == new_key and previous_preview is None
        if old_version and not same_version and (new_key < old_key or release["date"] < (before.get("date") or "")):
            report["skipped"].append({"id": app_id, "reason": "rollback", "current": old_version,
                                      "observed": release["version"], "source": release["source"]})
            check_tag(app)
            continue

        distribution_before = [channel.copy() for channel in (app.get("distribution") or [])]
        flatpak = FLATPAK.fullmatch(release["source"])
        observed_source = release["source"]
        curated_source = before.get("source")
        if flatpak and isinstance(curated_source, str) and curated_source and not FLATPAK.fullmatch(curated_source):
            # Flathub is a fallback to read version and date (#379): the link curated in the card stays.
            release["source"] = curated_source
        if flatpak:
            try:
                update_flatpak_size(app, flatpak[1], as_of)
            except (OSError, ValueError, subprocess.TimeoutExpired):
                report["size_errors"].append(app_id)
        observed_version = release["version"]
        if same_version:
            release["version"] = old_version
            release["date"] = before.get("date") or release["date"]
            previous_packages = before.get("packages", [])
            if release["packages"]:
                # Keep the curated list's platform order and preserve channels that
                # use filenames or mirrors this source does not recognize.
                packages = {entry["platform"]: entry for entry in previous_packages}
                packages.update((entry["platform"], entry) for entry in release["packages"])
                release["packages"] = list(packages.values())
            else:
                release["packages"] = previous_packages
        report["checked"].append(app_id)
        distribution_changed = distribution_before != (app.get("distribution") or [])
        if before != release or distribution_changed:
            report["changes"].append({"id": app_id, "kind": "metadata" if same_version else "release",
                                      "before": before or None, "release": release,
                                      "distribution_changed": distribution_changed})
        else:
            report["unchanged"].append(app_id)
        app["release"] = release

        source = f"https://flathub.org/api/v2/appstream/{flatpak[1]}" if flatpak else release["source"]
        lines = list(dict.fromkeys(line for line in lines if FEATURE.match(line)))
        matched, updates = apply_approved(shifter, approved, app_id, observed_version, observed_source, lines)
        if updates:
            report["shifter_updates"].extend(updates)
            shifter["checked_on"] = max(shifter.get("checked_on") or as_of, as_of)
        previous = baseline.get(app_id)
        if not same_version:
            changed_lines = lines
        elif previous and previous["source"] == source and version_key(previous["version"]) == new_key:
            old_lines = set(previous["lines"])
            changed_lines = [line for line in lines if line not in old_lines]
        else:
            changed_lines = []
        notes[app_id] = {"version": release["version"], "source": source, "lines": lines}
        proposals.extend({"id": app_id, "version": release["version"], "source": source, "quote": line,
                          "profiles": profiles[app_id], "status": "needs_review"}
                         for line in changed_lines if line not in matched)
    return report, proposals, {"schema": 1, "apps": notes}


class VisibleText(HTMLParser):
    """Text a reader sees in the page body, without scripts, styles, menus or banners."""

    SKIP = {"script", "style", "noscript", "template", "svg", "head", "nav", "header", "footer", "aside",
            "form", "iframe", "button", "select", "dialog"}
    VOID = {"area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track", "wbr"}
    MAIN = {"main", "article"}
    # HTML5 lets these omit the closing tag: a sibling of the same kind ends the previous one.
    SELF_CLOSING = {"p", "li", "td", "th", "tr", "option", "dt", "dd"}
    MAX_DEPTH = 500

    def __init__(self):
        super().__init__()
        self.stack = []
        self.open = Counter()
        self.skipped = 0
        self.main = 0
        self.main_text = []
        self.all_text = []

    def handle_starttag(self, tag, attrs):
        if tag in self.VOID:
            return
        if tag in self.SELF_CLOSING and self.stack and self.stack[-1] == tag:
            self.mark_closed(self.stack.pop())
        if len(self.stack) >= self.MAX_DEPTH:
            raise ValueError("Pagina con annidamento eccessivo")
        self.stack.append(tag)
        self.open[tag] += 1
        self.skipped += tag in self.SKIP
        self.main += tag in self.MAIN

    def handle_endtag(self, tag):
        # Close up to the matching tag, so a missing </p> inside a footer cannot hide the rest of the page.
        if self.open[tag] > 0:
            while (closed := self.stack.pop()) != tag:
                self.mark_closed(closed)
            self.mark_closed(tag)

    def mark_closed(self, tag):
        self.open[tag] -= 1
        self.skipped -= tag in self.SKIP
        self.main -= tag in self.MAIN

    def handle_data(self, data):
        if not self.skipped:
            self.all_text.append(data)
            if self.main:
                self.main_text.append(data)

    def text(self):
        everything = " ".join("".join(self.all_text).split())
        content = " ".join("".join(self.main_text).split())
        # A side <article> (related post) must not stand in for the whole page.
        return content if len(content) * 2 >= len(everything) else everything


def page_hash(payload, content_type):
    """SHA-256 of the visible text of an HTML page, or of the raw bytes of a plain-text or Markdown file."""
    kind = content_type.split(";")[0].strip().lower()
    if kind in {"text/html", "application/xhtml+xml"}:
        parser = VisibleText()
        parser.feed(payload.decode("utf-8", errors="replace"))
        parser.close()
        text = parser.text()
        if len(text) < MIN_PAGE_TEXT:
            raise ValueError("Pagina senza testo leggibile (forse costruita da JavaScript)")
        payload = text.encode("utf-8")
    elif not kind.startswith("text/"):
        raise ValueError(f"Tipo di pagina non ammesso: {kind or 'sconosciuto'}")
    return hashlib.sha256(payload).hexdigest()


def fetch_page(url):
    parts = urlsplit(url)
    host = parts.hostname or ""
    if parts.scheme != "https" or not host or host == "localhost" or ":" in host or re.fullmatch(r"[\d.]+", host):
        raise ValueError("Pagina non ammessa")
    request = Request(url, headers={"Accept": "text/html,text/plain,*/*;q=0.5", "User-Agent": "ShiftAnything-Catalog/1.0"})
    with build_opener(SameOriginRedirect()).open(request, timeout=20) as res:
        payload = res.read(MAX_PAGE_BYTES + 1)
        if len(payload) > MAX_PAGE_BYTES:
            raise ValueError(f"Pagina troppo grande: {url}")
        return page_hash(payload, res.headers.get("Content-Type") or "")


def github_page_hash(parts):
    """Git object id of a documentation file, folder or README: stable until its content changes."""
    segments = [unquote(part) for part in parts.path.strip("/").split("/")]
    if len(segments) < 2:
        raise ValueError("Pagina GitHub non valida")
    repo = "/".join(segments[:2])
    if len(segments) >= 5 and segments[2] in {"blob", "tree"}:
        endpoint = f"repos/{repo}/contents/{quote('/'.join(segments[4:]))}?ref={quote(segments[3], safe='')}"
    elif len(segments) == 2:
        endpoint = f"repos/{repo}/readme"
    else:
        raise ValueError("Pagina GitHub non supportata")
    data = github_api(endpoint)
    if isinstance(data, dict) and isinstance(data.get("sha"), str):
        return data["sha"]
    if isinstance(data, list):
        entries = sorted(f"{item['name']}:{item['sha']}" for item in data)
        return hashlib.sha256("\n".join(entries).encode("utf-8")).hexdigest()
    raise ValueError("Risposta GitHub non valida")


def doc_hash(url):
    parts = urlsplit(url)
    if parts.scheme == "https" and parts.netloc == "github.com":
        return github_page_hash(parts)
    return fetch_page(url)


def check_docs(catalog, baseline, selected):
    """Compare each agent documentation page with the committed hash; a new page or source is only recorded."""
    previous = baseline.get("apps") or {}
    known = {app["id"] for app in catalog}
    checked = set()
    pages, changes, skipped = {app_id: entry for app_id, entry in previous.items() if app_id in known}, [], []
    for app in catalog:
        app_id = app["id"]
        if selected and app_id not in selected:
            continue
        sources = [entry.get("source") for entry in app.get("agent") or [] if entry.get("source")]
        if not sources:
            continue
        url = sources[0]
        try:
            digest = doc_hash(url)
        except (OSError, http.client.HTTPException, ValueError, KeyError, TypeError, subprocess.TimeoutExpired):
            skipped.append({"id": app_id, "reason": "doc_source_error"})
            continue
        checked.add(app_id)
        pages[app_id] = {"source": url, "hash": digest}
        before = previous.get(app_id)
        if before and before.get("source") == url and before.get("hash") != digest:
            changes.append({"id": app_id, "source": url, "before": before["hash"], "after": digest})
    return {"doc_checked": sorted(checked), "doc_changes": changes, "doc_skipped": skipped}, {"schema": 1, "apps": pages}


def docs_baseline(document):
    if not isinstance(document, dict) or document.get("schema") != 1 or not isinstance(document.get("apps"), dict):
        raise ValueError("Baseline delle pagine non valida")
    for entry in document["apps"].values():
        if not isinstance(entry, dict) or not isinstance(entry.get("source"), str) or not isinstance(entry.get("hash"), str):
            raise ValueError("Riga della baseline delle pagine non valida")
    return document


def publish(output, files):
    if output.exists() or output.is_symlink():
        raise FileExistsError(f"Destinazione già presente: {output}")
    with TemporaryDirectory(dir=output.parent) as temporary:
        stage = Path(temporary) / "snapshot"
        stage.mkdir()
        for name, data in files.items():
            (stage / name).write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        output.mkdir(mode=0o700)
        # The report is written last and marks a complete snapshot.
        for name in files:
            (stage / name).rename(output / name)


def json_file(path):
    return json.loads(path.read_text(encoding="utf-8"))


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--catalog", type=Path, default=ROOT / "crates/core/curated.json")
    parser.add_argument("--shifter", type=Path, default=ROOT / "crates/core/shifter.json")
    parser.add_argument("--approved", type=Path, default=Path(__file__).with_name("release-evidence.json"),
                        help="Regole con versione, fonte e testo del changelog approvati")
    parser.add_argument("--baseline", type=Path, help="release-notes.json di un controllo precedente")
    parser.add_argument("--docs-baseline", type=Path,
                        help="doc-hashes.json con gli hash delle pagine di documentazione; attiva il controllo delle pagine")
    parser.add_argument("--ai-baseline", type=Path,
                        help="ai-baseline.json (data dell'ultima scoperta delle voci AI, #115); attiva il controllo della sezione AI")
    parser.add_argument("--app", action="append", default=[], help="Limita il controllo a un ID ripetibile")
    parser.add_argument("--as-of", type=date.fromisoformat, default=datetime.now(UTC).date(),
                        help="Data della verifica delle dimensioni Flathub (AAAA-MM-GG, predefinito UTC)")
    parser.add_argument("--output", type=Path, help="Nuova directory per lo snapshot; senza, stampa soltanto")
    args = parser.parse_args(argv)
    try:
        catalog, shifter = json_file(args.catalog), json_file(args.shifter)
        if unknown := set(args.app) - {app["id"] for app in catalog}:
            parser.error(f"ID app inesistenti: {', '.join(sorted(unknown))}")
        baseline = notes_baseline(json_file(args.baseline)) if args.baseline else {}
        rules = json_file(args.approved)
        if not isinstance(rules, list):
            raise ValueError("Le regole approvate devono essere un elenco")
        report, proposals, notes = refresh(catalog, shifter, baseline, set(args.app), args.as_of.isoformat(), rules)
        files = {"curated.json": catalog, "shifter.json": shifter, "shifter-proposals.json": proposals,
                 "release-notes.json": notes}
        if args.docs_baseline:
            docs_report, files["doc-hashes.json"] = check_docs(
                catalog, docs_baseline(json_file(args.docs_baseline)), set(args.app))
            report.update(docs_report)
        if args.ai_baseline and not args.app:
            import ai_catalogo
            try:
                changes, files["ai-baseline.json"] = ai_catalogo.cambi_sentinella(
                    json_file(ai_catalogo.AI), json_file(ai_catalogo.PROGRAMMI), json_file(ai_catalogo.CATEGORIE),
                    [(app["id"], app["repo"]) for app in catalog], json_file(ai_catalogo.TESTI), args.as_of, json_file(args.ai_baseline))
                report["ai_changes"] = changes
            except (OSError, ValueError, KeyError, TypeError, subprocess.TimeoutExpired) as error:
                # Le voci AI non fermano le release delle app: il motivo resta nel rapporto e nella riga di riepilogo.
                report["ai_skipped"] = f"{type(error).__name__}: {error}"[:200]
        if args.output:
            publish(args.output, {**files, "release-report.json": report})
    except (OSError, ValueError, KeyError, TypeError, subprocess.TimeoutExpired) as error:
        parser.exit(1, f"Snapshot interrotto: {error}\n")
    print(json.dumps({"catalog": report, "shifter_proposals": proposals}, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
