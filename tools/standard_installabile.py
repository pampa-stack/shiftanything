"""Lo standard per offrire «Installa» senza aprire l'app (#208, decisione dell'8 dic 2026).

Una scheda non provata su un sistema passa lo standard se:
1. l'ultima release è stabile e pubblicata da non più di `RELEASE_MAX_DAYS` giorni;
2. quella release ha un pacchetto per quel sistema e quel chip, del componente della scheda (#447);
3. GitHub pubblica il digest SHA-256 di quel file e il file si scarica.

`RELEASE_MAX_DAYS` è 1.095 (tre anni), decisione di Pampa del 9 dicembre 2026: molti programmi
finiti e usati escono di rado. È l'unico posto dove la soglia è scritta.

Qui si sceglie il pacchetto e si scrive l'esito per scheda. Cosa il launcher può installare davvero
lo decide `controllo_automatico.py`. Le release si leggono una volta per repository e restano in
cache su disco.
"""

import json
import re
import tempfile
from datetime import date, datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

MIN_STARS = 1000
RELEASE_MAX_DAYS = 3 * 365
SYSTEMS = ("macos/arm64", "linux/x64", "windows/x64")
GITHUB_REPO = re.compile(r"https://github\.com/([\w.-]+/[\w.-]+?)/?")

# Formats per system, in the order the launcher would rather take them.
SUFFIXES = {
    "macos/arm64": (".dmg", ".zip", ".pkg", ".tar.gz", ".tar.xz", ".tar.bz2", ".tgz"),
    "linux/x64": (".appimage", ".deb", ".rpm", ".flatpak", ".pkg.tar.zst", ".tar.gz", ".tar.xz", ".tar.zst", ".tgz", ".zip"),
    "windows/x64": (".msi", ".exe", ".msix", ".msixbundle", ".zip", ".7z"),
}
KINDS = {".dmg": "Dmg", ".zip": "MacZip", ".pkg": "MacPkg", ".tar.gz": "MacTarGz", ".tgz": "MacTarGz",
         ".tar.xz": "MacTarXz", ".appimage": "AppImage", ".flatpak": "Flatpak"}
# Flathub verificati: solo questi id Linux possono offrire «Installa» con la firma
# OSTree/GPG di Flathub al posto dello hash del file. Lo studio ne dà 6 certi più 3
# «per nome» da confermare a mano una per una; finché la conferma non è scritta in
# tools/flathub_verificati.json, il cancello resta chiuso e niente cambia nei conteggi.
FLATHUB_ALLOWLIST = "tools/flathub_verificati.json"
FLATHUB_APPS = "https://flathub.org/apps/"
OS_MARKS = {
    "macos/arm64": r"mac(?:os|osx)?|darwin|osx|apple",
    "linux/x64": r"linux|ubuntu|debian|fedora",
    "windows/x64": r"windows|win32|win64|win",
}
# The system a suffix already says, when the name does not.
OWN_SUFFIXES = {"macos/arm64": (".dmg", ".pkg"), "linux/x64": (".appimage", ".deb", ".rpm", ".flatpak", ".pkg.tar.zst"),
                "windows/x64": (".msi", ".exe", ".msix", ".msixbundle")}
ARM = r"arm64|aarch64|armv7l?|armhf|armel|arm"
X64 = r"x86[-_]64|x86[-_]x64|x64|amd64|win64"
OTHER_ARCH = r"x86|i386|i486|i586|i686|ia32|win32|riscv64|ppc64(?:le)?|s390x|loongarch64|mips\w*"
MAC_ARM = r"arm64|aarch64|apple[-_. ]?silicon|universal2?"
NOISE = re.compile(
    r"(?:^|[-_. ])(?:symbols?|dsym|debug(?:info)?|pdb|sources?|src|checksums?|sha256sums?|sig|blockmap|delta|patch|"
    r"updater?|policy[-_]?templates|sdk|headers|docs?|examples?|plugins?|addons?|extension)(?:$|[-_. ])", re.I)
UNSTABLE = re.compile(r"(?:^|[-_. ])(?:alpha|beta|nightly|preview|rc\d*|canary|snapshot|dev|experimental)(?:$|[-_. ])", re.I)
# Words that may sit beside the app's own name in a file name without making it another program.
NEUTRAL = frozenset(
    "app desktop gui qt gtk cef electron tauri studio community ce oss free open full lite standard setup installer install "
    "portable bin binary release stable official latest build signed notarized unsigned only version ver v for the "
    "mac macos macosx osx darwin apple silicon universal universal2 intel linux ubuntu debian fedora appimage glibc gnu musl "
    "windows win win32 win64 msvc x86 x64 x8664 amd64 arm arm64 aarch64 64 32 bit bits 64bits 32bits dmg zip pkg exe msi deb rpm "
    "monterey ventura sonoma sequoia tahoe catalina bigsur noble jammy focal bookworm trixie plucky "
    "vulkan cpu avx avx2 nsis msix pc package with java jre jdk fixed webview webview2 user system all applesilicon archlinux redhat text".split())
# Short or vendor-prefixed names a publisher uses in its own file names, read in its release page.
OWN_FILE_NAMES = {
    "clash-verge-rev": ("clash verge",),
    "game-save-manager": ("rgsm",),
    "money-manager-ex": ("mmex",),
    "mandelbulber": ("mandelbulber2",),
    "parabolic": ("nickvision parabolic",),
    "raspberry-pi-imager": ("imager",),
    "hydrus": ("hydrus network",),
}
# Version numbers, build numbers, hashes and system versions: no component name in them.
VERSION_WORD = r"v?\d+[a-z]?|(?=[a-f]*\d)[0-9a-f]{5,40}|[a-z]{0,2}\d+[a-z]{0,2}|(?:ubuntu|macos|osx|win|qt|glibc|fc|el|xcode|mac)\d+\w*"


def flathub_verificati(root=None):
    """Gli id Flathub verificati con il repo dell'autore che devono pubblicare.

    Solo dati già confermati a mano in tools/flathub_verificati.json («verificati»,
    id -> repo); «da_confermare» ed «escluse» non aprono mai il cancello.
    Senza file o senza voci, nessuno passa.
    """
    import json as _json
    from pathlib import Path as _Path
    base = _Path(root) if root else ROOT
    path = base / FLATHUB_ALLOWLIST if not str(FLATHUB_ALLOWLIST).startswith("/") else _Path(FLATHUB_ALLOWLIST)
    try:
        data = _json.loads(path.read_text(encoding="utf-8"))
    except OSError:
        return {}
    verificati = data.get("verificati") or {}
    return dict(verificati) if isinstance(verificati, dict) else {i: "" for i in verificati}


def flathub_verified_ids(root=None):
    """I soli id di `flathub_verificati` (senza il repo: per i controlli di riga)."""
    return frozenset(flathub_verificati(root))


def flathub_id_of(card):
    """L'id Flathub della scheda su Linux, o None se non ne dichiara uno ufficiale.

    Solo il canale `distribution` con platform linux, manager flatpak e source
    `https://flathub.org/apps/<id>`; un remote diverso da quello ufficiale non vale.
    """
    for channel in card.get("distribution") or []:
        if channel.get("platform") == "linux" and channel.get("manager") == "flatpak":
            source = str(channel.get("source") or "")
            flatpak_id = str(channel.get("id") or "")
            if flatpak_id and source == FLATHUB_APPS + flatpak_id:
                return flatpak_id
    return None


def flathub_gate(card, system, verified_ids=None):
    """True solo per linux/x64 quando la scheda dichiara un id Flathub ufficiale e verificato
    che pubblica il repo della scheda stessa.

    Non basta l'id: la scheda deve avere come repo quello registrato per l'id
    in tools/flathub_verificati.json, altrimenti un'altra scheda potrebbe
    intestarsi un id verificato. Lo hash del file non serve: al suo posto vale la
    firma OSTree/GPG di Flathub, verificata dal launcher sul remote ufficiale
    prima di ogni operazione.
    """
    if system != "linux/x64":
        return False
    flatpak_id = flathub_id_of(card)
    if not flatpak_id:
        return False
    if isinstance(verified_ids, dict):
        allowed = verified_ids
    elif verified_ids is not None:
        allowed = {i: "" for i in verified_ids}
    else:
        allowed = flathub_verificati()
    if flatpak_id not in allowed:
        return False
    want = (allowed[flatpak_id] or "").rstrip("/")
    return not want or str(card.get("repo") or "").rstrip("/") == want


def flathub_commit(flatpak_id, reader=None):
    """Il commit OSTree corrente del ref stabile su Flathub, o None.

    E la firma Flathub al posto dello hash: 64 hex letti dal ref ufficiale
    `https://dl.flathub.org/repo/refs/heads/app/<id>/x86_64/stable`. Il launcher
    lo rilegge dal remote ufficiale prima di ogni operazione e installa solo un
    commit con firma GPG valida.
    """
    import re as _re
    from urllib.request import Request as _Request, urlopen as _urlopen
    if reader is None:
        def reader(url):
            with _urlopen(_Request(url, headers={"User-Agent": "ShiftAnything-Catalog/1.0"}), timeout=30) as response:
                return response.read(100).decode("ascii", "replace")
    try:
        commit = reader(f"https://dl.flathub.org/repo/refs/heads/app/{flatpak_id}/x86_64/stable").strip()
    except (OSError, ValueError):
        return None
    return commit if _re.fullmatch(r"[0-9a-f]{64}", commit) else None


def flathub_bytes(card, flatpak_id):
    """La dimensione dichiarata dal canale flatpak della scheda, o None."""
    for channel in card.get("distribution") or []:
        if channel.get("platform") == "linux" and channel.get("manager") == "flatpak" \
                and channel.get("id") == flatpak_id and channel.get("source") == FLATHUB_APPS + flatpak_id:
            size = channel.get("download_size")
            return size if type(size) is int and size > 0 else None
    return None


def evaluate_flathub(card, stars, release, system, today, verified_ids=None, commit=None, *, store_policy=False):
    """Lo standard per una scheda con id Flathub verificato: come `evaluate`,
    ma la firma OSTree/GPG di Flathub vale al posto dello hash del file.

    La release stabile e fresca resta obbligatoria; il pacchetto e lo hash
    del file no: al loro posto ci sono l'id verificato e il commit del ref stabile.
    """
    def no(why, **extra):
        return {"passes": False, "why": why, **extra}

    if store_policy and not str(card.get("license") or "").strip():
        return no("licenza della scheda mancante")
    if not release or release.get("unavailable"):
        return no("release non verificata")
    if release.get("missing"):
        return no("nessuna release")
    if not stable_release(release):
        return no("ultima release non stabile")
    age = age_days(release, today)
    if age is None or age > RELEASE_MAX_DAYS:
        return no(f"release più vecchia di {RELEASE_MAX_DAYS} giorni")
    flatpak_id = flathub_id_of(card)
    if not flathub_gate(card, system, verified_ids):
        return no("nessun id Flathub verificato per questo sistema")
    if commit is None or not re.fullmatch(r"[0-9a-f]{64}", commit):
        return no("Flathub non ha restituito il commit per questa app")
    size = flathub_bytes(card, flatpak_id)
    if size is None:
        return no("dimensione Flathub sconosciuta per questa app")
    tag = release.get("tag_name")
    return {"passes": True, "why": "", "tag": tag, "asset": flatpak_id, "suffix": ".flatpak",
            "sha256": commit, "bytes": size, "url": FLATHUB_APPS + flatpak_id,
            "release_date": release["published_at"][:10], "source": "flathub"}


def squash(text):
    return re.sub(r"[^a-z0-9]", "", str(text).lower())


def aliases(card, former=()):
    """The names the card's own program may carry in a file name."""
    repo = card.get("repo", "").rstrip("/").rsplit("/", 1)[-1]
    found = set()
    for value in (card.get("id"), card.get("name"), repo, *former, *OWN_FILE_NAMES.get(card.get("id"), ())):
        if not value:
            continue
        found.add(squash(value))
        # "OpenShot Video Editor", "desktop-app", "ghost-downloader-3": without the neutral words and the numbers.
        words = [w for w in re.split(r"[^A-Za-z0-9]+", str(value).lower()) if w]
        kept = [w for w in words if w not in NEUTRAL and not w.isdigit()]
        if kept:
            found.add("".join(kept))
            if len(kept[0]) >= 4:
                found.add(kept[0])
    return {alias for alias in found if len(alias) >= 2}


def only_neutral(text):
    """True when `text` is neutral words written together (`usersetup`, `desktopx64`)."""
    if not text or text.isdigit() or text in NEUTRAL:
        return True
    return any(text.startswith(word) and only_neutral(text[len(word):]) for word in NEUTRAL if len(word) > 1)


def same_component(name, names):
    """True when the file name is the card's program and not another one shipped beside it (#447).

    Every word of the file name must be the card's name, neutral (system, chip, format, `desktop`,
    `setup`) or a version: `veans-1.0-darwin…` is not Vikunja, `vikunja-cli` neither, while
    `vikunja-desktop-1.0…` and a nameless `windows-x86_64-installer.zip` are.
    """
    # CodexBar Desktop is the separate Qt frontend published beside the Mac menu bar app.
    if "codexbar" in names and "codexbardesktop" not in names and re.match(r"codexbar[-_. ]*desktop(?:[-_. ]|$)", name, re.I):
        return False

    stem = name.lower()
    for suffix in sorted({s for group in SUFFIXES.values() for s in group}, key=len, reverse=True):
        if stem.endswith(suffix):
            stem = stem[:-len(suffix)]
            break
    stem = re.sub(r"(?<![a-z0-9])x86[-_]64(?![a-z0-9])", "x64", stem)
    words = [w for w in re.split(r"[^a-z0-9]+", stem) if w]
    # Runs of words that spell the card's name ("open", "webui" → openwebui), longest first.
    for size in range(len(words), 0, -1):
        start = 0
        while start + size <= len(words):
            if "".join(words[start:start + size]) in names:
                words = words[:start] + words[start + size:]
            else:
                start += 1

    def fine(word):
        if word in NEUTRAL or re.fullmatch(VERSION_WORD, word):
            return True
        return any(len(alias) >= 3 and word.startswith(alias) and only_neutral(word[len(alias):]) for alias in names)

    return all(fine(word) for word in words)


def suffix_of(name, system):
    lower = name.lower()
    return next((s for s in sorted(SUFFIXES[system], key=len, reverse=True) if lower.endswith(s)), None)


def has(pattern, text):
    return re.search(rf"(?<![a-z0-9])(?:{pattern})(?![a-z0-9])", text) is not None


def platform_fit(name, system):
    """How well a file name fits `system`: None when it does not, else a rank (0 is best)."""
    suffix = suffix_of(name, system)
    if suffix is None:
        return None
    lower = name.lower()[:-len(suffix)]
    if NOISE.search(lower) or UNSTABLE.search(lower):
        return None
    others = [mark for other, mark in OS_MARKS.items() if other != system]
    marked = has(OS_MARKS[system], lower)
    if any(has(mark, lower) for mark in others) or has(r"android|ios|freebsd|openbsd|wasm|web", lower):
        return None
    if not marked and suffix not in OWN_SUFFIXES[system]:
        return None
    if system == "macos/arm64":
        if has(MAC_ARM, lower):
            return 0
        # No mark: the Mac reading decides. An Intel-only mark is a no.
        return None if has(rf"{X64}|{OTHER_ARCH}|intel", lower) else 1
    if has(ARM, lower):
        return None
    if has(X64, lower):
        return 0
    return None if has(OTHER_ARCH, lower) else 1


def candidates(release, system, names):
    """The release files of the card's own component for `system`, best first: [(asset, suffix)]."""
    found, others = [], []
    for asset in release.get("assets") or []:
        name = asset.get("name") or ""
        rank = platform_fit(name, system)
        if rank is None or not asset.get("size"):
            continue
        suffix = suffix_of(name, system)
        order = (SUFFIXES[system].index(suffix), rank, bool(has("portable", name.lower())), len(name), name)
        (found if same_component(name, names) else others).append((order, asset, suffix))
    return [(a, s) for _, a, s in sorted(found, key=lambda row: row[0])], sorted(a["name"] for _, a, _ in others)


def stable_release(release):
    tag = release.get("tag_name") or ""
    return bool(release) and release.get("draft") is False and release.get("prerelease") is False and not UNSTABLE.search(tag)


def age_days(release, today):
    published = release.get("published_at") or ""
    try:
        return (today - date.fromisoformat(published[:10])).days
    except ValueError:
        return None


def digest_of(asset):
    digest = str(asset.get("digest") or "")
    value = digest.removeprefix("sha256:").lower()
    return value if digest.startswith("sha256:") and re.fullmatch(r"[0-9a-f]{64}", value) else None


def official_url(asset, repo, tag):
    url = asset.get("browser_download_url") or ""
    return url.lower().startswith(f"https://github.com/{repo}/releases/download/".lower()) and tag is not None


def evaluate(card, stars, release, system, today, preferred=None, former=()):
    """The standard for one card on one system: `{passes, why, …package}`. No network.

    `preferred` is the file the launcher's own recipe takes (`select_asset`), tried first: it too
    must be of the card's component and have a published hash.
    """
    def no(why, **extra):
        return {"passes": False, "why": why, **extra}

    if not release or release.get("unavailable"):
        return no("release non verificata")
    if release.get("missing"):
        return no("nessuna release")
    if not stable_release(release):
        return no("ultima release non stabile")
    age = age_days(release, today)
    if age is None or age > RELEASE_MAX_DAYS:
        return no(f"release più vecchia di {RELEASE_MAX_DAYS} giorni")
    names = aliases(card, former)
    found, others = candidates(release, system, names)
    if preferred:
        chosen = [(a, s) for a in release.get("assets") or [] if a.get("name") == preferred
                  for s in [suffix_of(preferred, system)] if s and same_component(preferred, names)]
        found = chosen + [row for row in found if row[0].get("name") != preferred]
    if not found:
        if others:
            return no("solo pacchetti di un altro componente", others=others[:6])
        return no("nessun pacchetto per questo sistema e chip")
    repo = card["repo"].removeprefix("https://github.com/").rstrip("/")
    tag = release.get("tag_name")
    for asset, suffix in found:
        digest = digest_of(asset)
        if digest and official_url(asset, repo, tag):
            return {"passes": True, "why": "", "tag": tag, "asset": asset["name"], "suffix": suffix, "sha256": digest,
                    "bytes": asset["size"], "url": asset["browser_download_url"], "release_date": release["published_at"][:10]}
    return no("nessun hash pubblicato per il pacchetto")


def write_json(path, value):
    """Sostituisce un JSON completo anche se più processi usano la stessa cache."""
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(mode="w", encoding="utf-8", dir=path.parent, delete=False) as handle:
        temporary = Path(handle.name)
        try:
            json.dump(value, handle, ensure_ascii=False, indent=2, sort_keys=True)
            handle.write("\n")
            handle.flush()
            temporary.replace(path)
        finally:
            temporary.unlink(missing_ok=True)


def reduce_release(data):
    """What the cache keeps of GitHub's answer: no description, no author."""
    if not data:
        return {"missing": True}
    fields = ("tag_name", "name", "draft", "prerelease", "html_url", "published_at")
    return {**{k: data.get(k) for k in fields},
            "assets": [{k: a.get(k) for k in ("name", "size", "digest", "browser_download_url")} for a in data.get("assets") or []]}


class Cache:
    """One release per repository for discovery, in the existing on-disk format."""

    def __init__(self, directory, reader):
        self.directory = directory
        self.reader = reader
        self.calls = 0

    def release(self, repo):
        path = self.directory / (re.sub(r"[^A-Za-z0-9._-]", "__", repo.lower()) + ".json")
        if path.is_file():
            return json.loads(path.read_text(encoding="utf-8"))
        self.calls += 1
        value = reduce_release(self.reader(repo))
        write_json(path, value)
        return value


class BatchReleaseCache:
    """Una release datata per repository, con ripresa fra richieste."""

    def __init__(self, directory, today=None):
        self.directory = directory
        self.today = today or datetime.now(timezone.utc).date()

    def path(self, repo):
        owner, name = repo.lower().split("/")
        return self.directory / f"repo-{owner}" / f"{name}.json"

    def get(self, repo):
        try:
            row = json.loads(self.path(repo).read_text(encoding="utf-8"))
            age = (self.today - date.fromisoformat(row["date"])).days
            if 0 <= age <= 1 and row.get("format") == 2 and isinstance(row["release"], dict):
                return row["release"]
        except (FileNotFoundError, KeyError, TypeError, ValueError):
            return None

    def save(self, repo, release):
        write_json(self.path(repo), {"format": 2, "date": self.today.isoformat(), "release": release})

    def batch(self, repos, read):
        found, pending = {}, []
        for repo in dict.fromkeys(repo.lower() for repo in repos):
            cached = self.get(repo)
            if cached is None:
                pending.append(repo)
            else:
                found[repo] = cached

        def save(repo, value):
            self.save(repo, value)
            found[repo] = value

        errors = {}
        for start in range(0, len(pending), 100):
            errors.update(read(pending[start:start + 100], save))
        return found, errors
