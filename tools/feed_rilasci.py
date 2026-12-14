"""Il feed delle release firmato (#661): un solo file per tutti i repo che il launcher chiede all'API di GitHub.

Scrive `shift-releases-v1.json` (schema FISSO, deciso dal MAIN nel commento 7676465600 dell'issue #661). Il file si firma
con la stessa catena del catalogo e si pubblica nella release `catalogo`:

    python3 tools/feed_rilasci.py repos                                   # l'elenco dei repo e il `per_page` di ciascuno
    python3 tools/feed_rilasci.py ricevute                                # i tag che le ricevute del core citano
    python3 tools/feed_rilasci.py build --out DIR/shift-releases-v1.json  # chiede l'API, scrive il file, stampa i numeri
    python3 tools/feed_rilasci.py check --in DIR/shift-releases-v1.json
    python3 tools/feed_rilasci.py pubblica --out-dir DIR                  # build + firma + ricontrollo + pubblicazione, sotto un solo lock

Il precedente si legge dal feed già pubblicato (o da `--previous`) e se ne verifica la FIRMA con la chiave pubblica del catalogo:
la sequenza nuova è precedente + 1 (e deve restare sotto 2^40). Un 404 sul precedente è un errore; solo la prima pubblicazione, con
`--prima`, parte da 1. `build` e `pubblica` prendono un `flock` (`--lock`, predefinito `feed.lock` nella cartella dei dati del
generatore, `$XDG_DATA_HOME/shift-feed-rilasci/`, non in /tmp): generare, firmare e pubblicare non si sovrappongono. Prima di caricare,
`pubblica` rilegge la sequenza online e si ferma se non è più quella da cui è partita. Il programma che carica (`pubblica-release.sh`)
parte senza la chiave di firma, senza il token del feed e senza ogni altra variabile il cui nome dice «segreto» (solo `GH_TOKEN` e
`GITHUB_TOKEN`, che `gh` usa per caricare, restano).
Le release sono 0, o le richieste fallite sono più del 2%: nessun file scritto, nessuna firma, il file precedente resta com'è.
Ogni errore di sistema (file, lock, programma che non parte) è un `RIFIUTATO`, mai un'eccezione.

Cosa entra per ogni repo: `latest` (il tag che risponde `releases/latest`, quella release sta sempre nella lista), le release dalla più
nuova fino alla quarta release «ordinaria» compresa, più la `latest` se è fuori, al massimo 20, e SEMPRE anche le release che le ricevute
del core citano (decisione del MAIN, #661: sennò il launcher perde la versione più vecchia con ricevuta, #105). I tag delle ricevute si
leggono dalle tabelle vere con `cargo run -p artcraft-launcher-core --example ricevute_tag` (o da `--ricevute FILE`, lo stesso JSON
`{"owner/repo": ["tag", ...]}`); quelli che la pagina dell'API non ha si chiedono con `releases/tags/<tag>` e la lista resta ordinata per
data. Un tag che non esiste più (404) si conta e si scrive nel rapporto; i tag delle ricevute non entrano nel tetto di 20.
«Ordinaria» è la regola del core (`ordinary_release_allowed`): non bozza, non prerelease, non una nightly di canale separato; lo script ne
controlla il testo nel codice e, se è cambiato, scrive le prime 20 release invece di indovinare.

Login: `gh api` (predefinito) oppure un token letto SOLO dalla variabile d'ambiente `SHIFT_FEED_TOKEN` (`--token-env`
cambia il nome): va nell'intestazione HTTP, mai in argv e mai in un messaggio o in un log.

L'elenco dei repo viene dagli stessi dati del launcher, senza una seconda copia della regola:
- le app di `crates/core/catalog.toml` (la SUITE), le ricette `COMMUNITY_RECIPES` di `crates/core/src/curated.rs`
  (con le costanti degli altri file di `crates/core/src`) e le schede di `curated.json` che
  `apps/shiftanything-tauri-proof/auto-checked-platforms.json` trasforma in ricetta (`standard.rs`);
- il repo da interrogare è `release_repository()` (godot-builds, nextcloud-releases) e, se vuoto, il `former_repo`;
- fuori: le costanti che `crates/native/src/source.rs` importa da `curated` (Blender, Firefox... e anche Termix,
  Magpie, OpenCode ed Ente Auth, che hanno regole proprie sul pacchetto), e ogni repo che non sia `owner/nome` di GitHub.
Se un pezzo non si legge (una costante senza `repo`, un elenco che non torna) lo script si ferma: non inventa una regola.
"""

import argparse
import contextlib
import fcntl
import gzip
import hashlib
import json
import os
import re
import subprocess
import sys
import tempfile
import time
import tomllib
import urllib.error
import urllib.parse
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime, timedelta, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CORE = ROOT / "crates" / "core"
CATALOG_TOML = CORE / "catalog.toml"
CORE_SRC = CORE / "src"
CURATED_CARDS = CORE / "curated.json"
SOURCE_RS = ROOT / "crates" / "native" / "src" / "source.rs"
AUTO_CHECKED = ROOT / "apps" / "shiftanything-tauri-proof" / "auto-checked-platforms.json"

SCHEMA = "shift-releases-v1"
PUBLISHED_URL = "https://github.com/pampa-stack/shiftanything/releases/download/catalogo/shift-releases-v1.signed"
# `LIST_PAGE` e `VERSIONS_PAGE` di `crates/native/src/source.rs`: 30 la ricerca ordinaria, 100 per le app con il canale Nightly a parte.
LIST_PAGE = 30
VERSIONS_PAGE = 100
VALID_DAYS = 7
# Il tetto che il core dà a questo file (proposta del MAIN): sopra, si dice subito.
MAX_BYTES = 24 << 20
MAX_REPOS = 2000
MAX_RELEASES_PER_REPO = 100
# Tetto di sequenza: un numero enorme non deve poter bloccare i feed futuri (stessa idea del v2 del catalogo).
MAX_SEQUENCE = 1 << 40
REPO_RULE = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]*/[A-Za-z0-9][A-Za-z0-9._-]*")
DIGEST_RULE = re.compile(r"sha256:[0-9a-f]{64}")
TIME_RULE = re.compile(r"\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z")
RELEASE_KEYS = ("tag_name", "name", "draft", "prerelease", "published_at", "assets")
ASSET_KEYS = ("name", "browser_download_url", "size", "digest")
# Gli asset che il core non sceglie mai e non legge (#671, strada 1): restano fuori dal file, che deve stare sotto i 24 MiB che la 0.29
# ha scritto nel codice. Dentro restano i checksum (`SHA256SUMS*`, `checksums.txt`, `.sha256`) e le firme `.asc` che il core legge.
# NON si copia a mano: `crates/core/src/shift_releases.rs` (test `the_assets_the_feed_drops_are_never_picked_or_read`) legge questa riga
# e prova contro il core che nessun suffisso qui sotto sia un pacchetto, un checksum, una firma `.asc` o un nome rivisto.
DROPPED_SUFFIXES = (".sig", ".blockmap", ".yml", ".yaml", ".zsync", ".delta", ".minisig")
DEFAULT_TOKEN_ENV = "SHIFT_FEED_TOKEN"
# Quali release di ogni repo entrano nel file (aggiunta del MAIN al #661, 13 dic 18:40 UTC, e finestra di 4 ordinarie e tetto 20 dalla
# decisione sulle ricevute): dalla più nuova fino alla quarta release «ordinaria» compresa, più la `latest` se è fuori, al massimo
# DEFAULT_MAX_RELEASES, più le release che le ricevute citano. Con `per_page` pieno il file reale era di 84,9 MB.
ORDINARY_KEPT = 4
DEFAULT_MAX_RELEASES = 20
# Sopra questa quota di richieste fallite (e con 0 release) il file non si scrive e non si firma.
MAX_FAILED_SHARE = 0.02
FEED_NAME = "shift-releases-v1"
INDEX_SCHEMA = "shift-releases-indice-v1"
# Le variabili che il programma di pubblicazione non vede: il nome dice «segreto». `gh` ha bisogno del suo token per caricare.
SECRET_NAME = re.compile(r"KEY|TOKEN|SECRET|PASSW|CREDENTIAL|AUTH|PRIVATE|CHIAV|SEGRET|PAROLA|CREDENZ|PRIVAT", re.I)
KEPT_FOR_GH = ("GH_TOKEN", "GITHUB_TOKEN")
DEFAULT_KEY_ENV = "SHIFT_CATALOG_SIGNING_KEY"


def data_dir():
    """La cartella dei dati del generatore (lock): sotto la home dell'utente, non in una cartella temporanea condivisa."""
    base = os.environ.get("XDG_DATA_HOME") or str(Path.home() / ".local" / "share")
    return Path(base) / "shift-feed-rilasci"


def default_lock():
    return data_dir() / "feed.lock"


class Unreliable(Exception):
    """L'elenco dei repo non si ricava in modo affidabile dai dati: non si indovina."""


class Refused(Exception):
    """Un controllo non torna: non si scrive e non si firma."""


# --- L'elenco dei repo -------------------------------------------------------------------------------------------------


def _const_blocks():
    """Ogni `const NOME: ...CraftApp = ...` dei sorgenti del core, col testo fino al `};` che la chiude."""
    blocks = {}
    for path in sorted(CORE_SRC.glob("*.rs")):
        text = path.read_text(encoding="utf-8")
        for match in re.finditer(r"^pub(?:\(crate\))? const ([A-Z][A-Z0-9_]*): (?:crate::)?CraftApp = ", text, re.M):
            end = text.find("\n};", match.end())
            end = len(text) if end < 0 else end
            blocks.setdefault(match.group(1), text[match.end():end])
    return blocks


def _string_consts():
    found = {}
    for path in sorted(CORE_SRC.glob("*.rs")):
        for name, value in re.findall(r'^pub const ([A-Z][A-Z0-9_]*): &str = "([^"]+)";', path.read_text(encoding="utf-8"), re.M):
            found[name] = value
    return found


def _field(block, name):
    match = re.search(rf'^\s*{name}: (None|Some\("([^"]+)"\)|"([^"]+)"),', block, re.M)
    if not match:
        return None
    return match.group(2) or match.group(3)


def _list_names(text, start_marker):
    start = text.find(start_marker)
    if start < 0:
        raise Unreliable(f"non trovo `{start_marker}` in curated.rs")
    end = text.find("\n];", start)
    if end < 0:
        raise Unreliable(f"l'elenco `{start_marker}` non finisce")
    names = []
    for line in text[start:end].splitlines()[1:]:
        line = line.split("//", 1)[0].strip()
        if not line:
            continue
        match = re.fullmatch(r"(?:crate::[a-z_]+::)?([A-Z][A-Z0-9_]*),", line)
        if not match:
            raise Unreliable(f"voce di COMMUNITY_RECIPES che non so leggere: {line!r}")
        names.append(match.group(1))
    return names


def _release_repository_arms(strings):
    """I casi di `CraftApp::release_repository` in catalog.rs: (id, repo) -> repo da interrogare."""
    text = (CORE_SRC / "catalog.rs").read_text(encoding="utf-8")
    start = text.find("pub fn release_repository")
    end = text.find("\n    }\n", start)
    if start < 0 or end < 0:
        raise Unreliable("non trovo `release_repository` in catalog.rs")
    arms = {}
    for app_id, repo, constant in re.findall(r'\("([^"]+)", "([^"]+)"\) => crate::curated::([A-Z][A-Z0-9_]*),', text[start:end]):
        if constant not in strings:
            raise Unreliable(f"release_repository: la costante {constant} non si legge")
        arms[(app_id, repo)] = strings[constant]
    return arms


def _separate_nightly_repos():
    text = (CORE_SRC / "catalog.rs").read_text(encoding="utf-8")
    start = text.find("const SEPARATE_NIGHTLY_CHANNELS")
    end = text.find("];", start)
    if start < 0 or end < 0:
        raise Unreliable("non trovo SEPARATE_NIGHTLY_CHANNELS in catalog.rs")
    found = set(re.findall(r'\("[a-z0-9-]+", "([^"]+)"\)', text[start:end]))
    if not found:
        raise Unreliable("SEPARATE_NIGHTLY_CHANNELS è vuoto")
    return found


def _own_source_repos(blocks):
    """I repo delle costanti che `source.rs` importa da `curated`: hanno un percorso o regole proprie."""
    text = SOURCE_RS.read_text(encoding="utf-8")
    match = re.search(r"use artcraft_launcher_core::curated::\{([^}]*)\};", text)
    if not match:
        raise Unreliable("non trovo l'import di `curated` in source.rs")
    repos = set()
    for name in re.findall(r"[A-Z][A-Z0-9_]*", match.group(1)):
        if name not in blocks:
            raise Unreliable(f"source.rs importa {name}, che non è una costante CraftApp del core")
        repo = _field(blocks[name], "repo")
        if not repo:
            raise Unreliable(f"la costante {name} non ha `repo`")
        repos.add(repo)
    return repos


def _github_repo(text):
    """`owner/nome` da `owner/nome` o da `https://github.com/owner/nome`; `None` per ogni altro host o forma."""
    if text is None:
        return None
    text = text.removeprefix("https://github.com/").rstrip("/")
    return text if REPO_RULE.fullmatch(text) else None


def _auto_checked_ids():
    data = json.loads(AUTO_CHECKED.read_text(encoding="utf-8"))
    ids = set()
    for architectures in data.values():
        for entries in architectures.values():
            ids.update(entries)
    return ids


def repo_plan():
    """{repo: per_page} per tutti i repo che il launcher chiede con `GitHubSource`, senza quelli con fonte propria."""
    blocks, strings = _const_blocks(), _string_consts()
    recipes_text = (CORE_SRC / "curated.rs").read_text(encoding="utf-8")
    apps = []  # (id, repo, former_repo)
    suite = tomllib.loads(CATALOG_TOML.read_text(encoding="utf-8")).get("apps")
    if not suite:
        raise Unreliable("catalog.toml non ha app")
    for app in suite:
        apps.append((app["id"], app["repo"], app.get("former_repo")))
    for name in _list_names(recipes_text, "COMMUNITY_RECIPES: "):
        if name not in blocks:
            raise Unreliable(f"COMMUNITY_RECIPES nomina {name}, che non trovo tra le costanti del core")
        block = blocks[name]
        app_id, repo = _field(block, "id"), _field(block, "repo")
        if not app_id or not repo:
            raise Unreliable(f"la costante {name} non ha `id` o `repo` leggibili")
        apps.append((app_id, repo, _field(block, "former_repo")))
    cards = json.loads(CURATED_CARDS.read_text(encoding="utf-8"))
    by_id = {card["id"]: card for card in cards}
    for app_id in sorted(_auto_checked_ids()):
        card = by_id.get(app_id)
        if card is None:
            raise Unreliable(f"auto-checked-platforms.json nomina {app_id}, che non è una scheda di curated.json")
        # `standard::has_card`: scheda incorporata, su GitHub, senza origine remota.
        repo = _github_repo(card.get("repo"))
        if repo and not card.get("remote"):
            apps.append((app_id, repo, None))
    arms = _release_repository_arms(strings)
    excluded = _own_source_repos(blocks)
    separate = _separate_nightly_repos()
    plan = {}
    for app_id, repo, former in apps:
        for asked in (arms.get((app_id, repo), repo), former):
            github = _github_repo(asked)
            if github is None or asked in excluded or repo in excluded:
                continue
            per_page = VERSIONS_PAGE if repo in separate else LIST_PAGE
            plan[github] = max(plan.get(github, 0), per_page)
    if not plan:
        raise Unreliable("l'elenco dei repo è vuoto")
    return dict(sorted(plan.items()))


# --- I tag delle ricevute ------------------------------------------------------------------------------------------------


def receipt_tags(source=None):
    """{repo: [tag]} dai tag che le tabelle di ricevute del core citano: dal file JSON `source` o dall'`example` del core (senza rete)."""
    if source:
        try:
            text = Path(source).read_text(encoding="utf-8")
        except OSError as error:
            raise Refused(f"non leggo le ricevute {source} ({type(error).__name__})") from None
    else:
        try:
            done = subprocess.run(
                ["cargo", "run", "--quiet", "-p", "artcraft-launcher-core", "--example", "ricevute_tag"],
                cwd=ROOT, env=child_env(), capture_output=True, text=True, timeout=1800,
            )
        except (OSError, subprocess.SubprocessError) as error:
            raise Refused(f"non riesco a far girare l'example delle ricevute ({type(error).__name__})") from None
        if done.returncode != 0:
            raise Refused(f"l'example delle ricevute ha risposto {done.returncode}")
        text = done.stdout
    try:
        found = json.loads(text)
    except ValueError:
        raise Refused("le ricevute non sono un JSON") from None
    if not isinstance(found, dict) or not found or not all(
        isinstance(repo, str) and isinstance(tags, list) and all(isinstance(tag, str) for tag in tags) for repo, tags in found.items()
    ):
        raise Refused("le ricevute non hanno la forma {repo: [tag]}")
    return {repo: sorted(set(tags)) for repo, tags in found.items()}


# --- L'API di GitHub ----------------------------------------------------------------------------------------------------


class NotFound(Exception):
    pass


class Api:
    """Un modo di chiedere `repos/<repo>/releases`: `gh api` o un token d'ambiente. Nessun segreto in argv o nei messaggi."""

    def __init__(self, token=None, gh="gh"):
        self.token, self.gh = token, gh

    def releases(self, repo, per_page):
        return self._retry(repo, f"repos/{repo}/releases?per_page={per_page}")

    def by_tag(self, repo, tag):
        """La release di un tag (`releases/tags/<tag>`); `NotFound` se il tag non c'è più."""
        return self._retry(repo, f"repos/{repo}/releases/tags/{urllib.parse.quote(tag, safe='')}")

    def latest(self, repo):
        """La release che GitHub marca «latest» (`releases/latest`), o `None` se il repo non ne ha (404)."""
        try:
            return self._retry(repo, f"repos/{repo}/releases/latest")
        except NotFound:
            return None

    def _retry(self, repo, path):
        last = "nessuna risposta"
        for attempt in range(3):
            try:
                return self._get(path)
            except NotFound:
                raise
            except OSError as error:
                last = self._clean(str(error))
            if attempt < 2:
                time.sleep(2 * (attempt + 1))
        raise OSError(f"{repo}: {last}")

    def _clean(self, text):
        return text.replace(self.token, "***") if self.token else text

    def _get(self, path):
        if self.token:
            request = urllib.request.Request(
                f"https://api.github.com/{path}",
                headers={"Authorization": f"Bearer {self.token}", "Accept": "application/vnd.github+json", "User-Agent": "shift-feed-rilasci"},
            )
            try:
                with urllib.request.urlopen(request, timeout=60) as response:
                    return json.loads(response.read())
            except urllib.error.HTTPError as error:
                if error.code == 404:
                    raise NotFound(path) from None
                raise OSError(f"HTTP {error.code}") from None
            except (urllib.error.URLError, ValueError, TimeoutError) as error:
                raise OSError(type(error).__name__) from None
        done = subprocess.run([self.gh, "api", path], capture_output=True, text=True, timeout=120)
        if done.returncode != 0:
            if "404" in done.stderr or "Not Found" in done.stderr:
                raise NotFound(path)
            # Solo l'esito e il codice: lo stderr di `gh` non entra nei log.
            raise OSError(f"gh ha risposto {done.returncode}")
        try:
            return json.loads(done.stdout)
        except ValueError:
            raise OSError("risposta non JSON") from None


# --- Il file -------------------------------------------------------------------------------------------------------------


_PLAIN_NAME = re.compile(r"[A-Za-z0-9._+-]+")
_ENCODED_SEPARATOR = re.compile(r"%(?:2f|5c)", re.I)
_DEVICE = re.compile(r"(?:CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])", re.I)


def valid_tag(tag):
    """`release::valid_tag`: al più 64 caratteri, non comincia con un punto, solo `[A-Za-z0-9._+-]`."""
    return len(tag) <= 64 and not tag.startswith(".") and _PLAIN_NAME.fullmatch(tag) is not None


def valid_file_name(name):
    """`release::valid_file_name`: fino a 200 caratteri, solo `[A-Za-z0-9._+ -]`, né punto, trattino o spazio all'inizio, né punto o spazio alla fine, né `..`, né nome di dispositivo di Windows."""
    return (
        0 < len(name) <= 200
        and not name.startswith((".", "-", " "))
        and not name.endswith((".", " "))
        and ".." not in name
        and re.fullmatch(r"[A-Za-z0-9._+ -]+", name) is not None
        and _DEVICE.fullmatch(name.split(".")[0]) is None
    )


def canonical_download_url(url, repo, tag, name):
    """La forma che il core accetta (`release_from_value` + `download_url_under`): `https://github.com/<repo>/releases/download/<tag>/<nome>`,
    con `%20` al posto degli spazi del nome, e niente `?`, `#`, `\\`, `..` né `%2f`/`%5c`."""
    prefix = f"https://github.com/{repo}/releases/download/"
    if not isinstance(url, str) or not url.startswith(prefix):
        return False
    rest = url[len(prefix):]
    if any(char in rest for char in "?#\\") or _ENCODED_SEPARATOR.search(rest):
        return False
    parts = rest.split("/")
    if len(parts) != 2 or not valid_tag(parts[0]) or not valid_file_name(parts[1].replace("%20", " ")):
        return False
    return url in (f"{prefix}{tag}/{name}", f"{prefix}{tag}/{name.replace(' ', '%20')}")


def trim_release(item, repo, stats):
    """I campi dello schema di una release, o `None` per una bozza o una forma che il core non legge (tag non valido)."""
    if not isinstance(item, dict) or item.get("draft") is True:
        stats["drafts"] += 1 if isinstance(item, dict) else 0
        return None
    tag = item.get("tag_name")
    if not isinstance(tag, str) or not valid_tag(tag):
        stats["unreadable_releases"] += 1
        return None
    assets = []
    for asset in item.get("assets") or []:
        if not isinstance(asset, dict) or not isinstance(asset.get("name"), str):
            stats["dropped_assets"] += 1
            continue
        # Il core rifiuta il resto: un URL che non è esattamente `<prefisso><tag>/<nome>` non entra nel file.
        if not valid_file_name(asset["name"]) or not canonical_download_url(asset.get("browser_download_url"), repo, tag, asset["name"]):
            stats["dropped_assets"] += 1
            continue
        digest = asset.get("digest")
        size = asset.get("size")
        assets.append(
            {
                "name": asset["name"],
                "browser_download_url": asset["browser_download_url"],
                "size": size if isinstance(size, int) and not isinstance(size, bool) and size >= 0 else 0,
                "digest": digest if isinstance(digest, str) and DIGEST_RULE.fullmatch(digest) else None,
            }
        )
    name, published = item.get("name"), item.get("published_at")
    return {
        "tag_name": tag,
        "name": name if isinstance(name, str) else None,
        "draft": False,
        "prerelease": item.get("prerelease") is True,
        "published_at": published if isinstance(published, str) else None,
        "assets": assets,
    }


# --- La regola «ordinaria» del core, letta dal codice -----------------------------------------------------------------------

# Il testo delle quattro funzioni di `crates/core/src/release.rs` che la definiscono. Se cambia, la porta Python qui sotto non vale più.
_RULE_FUNCTIONS = {
    "pub fn ordinary_release_allowed(release: &Release) -> bool": "!separate_channel_nightly(release)",
    "pub fn separate_channel_nightly(release: &Release) -> bool": "is_nightly(release) || release.version.as_ref().is_some_and(nightly_version)",
    "pub fn is_nightly(release: &Release) -> bool": 'release.prerelease && release.version.as_ref().is_some_and(|v| v.pre.as_str().split(\'.\').any(|part| part.eq_ignore_ascii_case("nightly")))',
    "fn nightly_version(version: &Version) -> bool": 'version.pre.as_str().split(\'.\').any(|part| part.eq_ignore_ascii_case("nightly"))',
}
_SEMVER = re.compile(
    r"(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)"
    r"(?:-(?P<pre>(?:0|[1-9]\d*|\d*[A-Za-z-][0-9A-Za-z-]*)(?:\.(?:0|[1-9]\d*|\d*[A-Za-z-][0-9A-Za-z-]*))*))?"
    r"(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?"
)


def ordinary_rule_is_unchanged():
    """Vero se le funzioni della regola in release.rs hanno ancora il testo che questa porta riproduce."""
    try:
        text = (CORE_SRC / "release.rs").read_text(encoding="utf-8")
    except OSError:
        return False
    for signature, body in _RULE_FUNCTIONS.items():
        start = text.find(signature + " {")
        if start < 0:
            return False
        end = text.find("\n}", start)
        if end < 0 or " ".join(text[start + len(signature) + 2:end].split()) != body:
            return False
    return True


def tag_prerelease(tag):
    """La parte prerelease della versione che `version::parse` ricava dal tag (stringa vuota se stabile), o `None` se non è una versione."""
    text = tag.strip().removeprefix("artcraft-v")
    if text[:1] in ("v", "V"):
        text = text[1:]
    if not text or len(text) > 64:
        return None
    if "~" in text:
        text = text.split("-", 1)[0].replace("~", "-")
    found = _SEMVER.fullmatch(text)
    if not found:
        core, rest = re.fullmatch(r"(\d+\.\d+)([-+].*)?", text).groups() if re.fullmatch(r"\d+\.\d+(?:[-+].*)?", text) else (None, None)
        found = _SEMVER.fullmatch(f"{core}.0{rest or ''}") if core else None
    return None if not found else found.group("pre") or ""


def is_ordinary(release):
    """`release::ordinary_release_allowed` e non prerelease: una stabile del canale ordinario (le bozze non arrivano fin qui)."""
    if release["prerelease"]:
        return False
    pre = tag_prerelease(release["tag_name"])
    return pre is None or not any(part.lower() == "nightly" for part in pre.split("."))


def select_releases(releases, latest_tag=None, max_releases=DEFAULT_MAX_RELEASES, ordinary=ORDINARY_KEPT, rule_ok=None):
    """Le release (già senza bozze, dalla più nuova) fino alla `ordinary`-esima ordinaria compresa, più la `latest` se è fuori, al massimo `max_releases`.

    Se la regola del core non si legge più come prima (`rule_ok` falso) si tengono le prime `max_releases`: non si inventa una regola.
    """
    rule_ok = ordinary_rule_is_unchanged() if rule_ok is None else rule_ok
    indexes, seen = [], 0
    for index, release in enumerate(releases):
        indexes.append(index)
        if rule_ok and is_ordinary(release):
            seen += 1
            if seen >= ordinary:
                break
        if not rule_ok and len(indexes) >= max_releases:
            break
    latest_index = next((i for i, release in enumerate(releases) if release["tag_name"] == latest_tag), None)
    kept = indexes[:max_releases]
    if latest_index is not None and latest_index not in kept:
        kept = [i for i in indexes if i != latest_index][: max_releases - 1] + [latest_index]
    return [releases[i] for i in sorted(kept)]


def by_date(releases):
    """Le release dalla più nuova alla più vecchia per `published_at`; senza data in fondo; a parità resta l'ordine di prima."""
    return sorted(releases, key=lambda release: release["published_at"] or "", reverse=True)


def collect(plan, api, workers=6, max_releases=DEFAULT_MAX_RELEASES, receipts=None):
    """({repo: [release]}, {repo: tag latest}, errori, statistiche) interrogando l'API per ogni repo del piano.

    `receipts` è {repo: [tag]}: ogni tag di un repo del piano va nella lista, preso dalla pagina se c'è, sennò da `releases/tags/<tag>`.
    """
    stats = {"drafts": 0, "unreadable_releases": 0, "dropped_assets": 0, "receipt_tags": 0, "receipt_added": 0, "receipt_404": [], "receipt_unusable": [], "receipt_other_repos": 0}
    problems = {}
    receipts = receipts or {}
    stats["receipt_other_repos"] = sum(1 for repo in receipts if repo not in plan)

    def one(repo):
        try:
            listed, latest_answer = api.releases(repo, plan[repo]), api.latest(repo)
            wanted = [tag for tag in receipts.get(repo, []) if valid_tag(tag)]
            if isinstance(listed, list):
                present = {item.get("tag_name") for item in listed if isinstance(item, dict)}
                fetched = {}
                for tag in wanted:
                    if tag in present:
                        continue
                    try:
                        fetched[tag] = api.by_tag(repo, tag)
                    except NotFound:
                        fetched[tag] = None
                return repo, listed, latest_answer, fetched
            return repo, listed, latest_answer, {}
        except NotFound:
            return repo, "404: il repo non c'è o non è visibile", None, {}
        except OSError as error:
            return repo, str(error), None, {}

    releases, latest = {}, {}
    with ThreadPoolExecutor(max_workers=workers) as pool:
        for repo, answer, latest_answer, fetched in pool.map(one, sorted(plan)):
            if isinstance(answer, str):
                problems[repo] = answer
            elif not isinstance(answer, list):
                problems[repo] = "la risposta non è una lista"
            else:
                kept = [release for release in (trim_release(item, repo, stats) for item in answer) if release]
                tag = None
                if isinstance(latest_answer, dict):
                    latest_release = trim_release(latest_answer, repo, {"drafts": 0, "unreadable_releases": 0, "dropped_assets": 0})  # già contata nella lista
                    if latest_release:
                        tag = latest_release["tag_name"]
                        if all(release["tag_name"] != tag for release in kept):
                            kept.append(latest_release)  # fuori dalla pagina chiesta: la release `latest` sta comunque nella lista
                chosen = select_releases(kept, tag, max_releases)
                have = {release["tag_name"] for release in chosen}
                stats["receipt_tags"] += len([t for t in receipts.get(repo, []) if valid_tag(t)])
                extra = []
                for wanted_tag in sorted(set(receipts.get(repo, []))):
                    if wanted_tag in have:
                        continue
                    release = next((r for r in kept if r["tag_name"] == wanted_tag), None)
                    if release is None and wanted_tag in fetched:
                        release = trim_release(fetched[wanted_tag], repo, stats) if fetched[wanted_tag] else None
                        if fetched[wanted_tag] is None:
                            stats["receipt_404"].append(f"{repo}@{wanted_tag}")
                        elif release is None:
                            stats["receipt_unusable"].append(f"{repo}@{wanted_tag}")  # bozza o forma che il core non legge
                    if release is not None:
                        extra.append(release)
                        have.add(wanted_tag)
                        stats["receipt_added"] += 1
                releases[repo] = by_date(chosen + extra) if extra else chosen
                if tag:
                    latest[repo] = tag
    return releases, latest, problems, stats


def timestamp(moment):
    return moment.strftime("%Y-%m-%dT%H:%M:%SZ")


def _fetch_previous(source):
    """I byte del feed firmato già pubblicato, o `None` se non c'è (404, o un percorso locale che non esiste)."""
    if source is None:
        source = PUBLISHED_URL
    if not source.startswith("https://"):
        try:
            return Path(source).read_bytes()
        except FileNotFoundError:
            return None
    try:
        with urllib.request.urlopen(urllib.request.Request(source, headers={"User-Agent": "shift-feed-rilasci"}), timeout=120) as response:
            return response.read(MAX_BYTES + 4096)
    except urllib.error.HTTPError as error:
        if error.code == 404:
            return None
        raise Refused(f"non riesco a leggere il feed già pubblicato (HTTP {error.code}): senza la sequenza precedente non si riparte") from None
    except (urllib.error.URLError, TimeoutError) as error:
        raise Refused(f"non riesco a leggere il feed già pubblicato ({type(error).__name__}): senza la sequenza precedente non si riparte") from None


def public_key_bytes():
    import catalogo_remoto

    return catalogo_remoto.PUBLIC_KEY.read_bytes()


def previous_sequence(source, public_pem, first=False):
    """La sequenza del feed già pubblicato, dopo aver verificato la sua firma con la chiave pubblica del catalogo.

    `source`: un percorso, un URL, o `None` per quello pubblicato. Se non c'è (404) è un errore, tranne con `first=True`
    (la prima pubblicazione, `--prima`), che dà 0; con `first=True` un feed che esiste già è invece un errore.
    """
    import catalogo_remoto

    data = _fetch_previous(source)
    if data is None:
        if first:
            return 0
        raise Refused("il feed precedente non c'è (404): se è la prima pubblicazione dillo con `--prima`, altrimenti non si riparte da 1")
    if first:
        raise Refused("`--prima` ma un feed è già pubblicato: ripartire da 1 farebbe scartare il nuovo ai client che hanno visto una sequenza più alta")
    try:
        catalogo_remoto.verify(data, public_pem)
        document = json.loads(data.partition(b"\n")[2].decode("utf-8"))
    except Exception:  # firma, base64, JSON o schema: per chi chiama è tutto "non verificato"
        raise Refused("il feed precedente non ha una firma valida con la chiave pubblica del catalogo") from None
    if not isinstance(document, dict):
        raise Refused("il feed precedente non si legge")
    sequence = document.get("sequence")
    if document.get("schema") != SCHEMA or not isinstance(sequence, int) or isinstance(sequence, bool) or not 1 <= sequence < MAX_SEQUENCE:
        raise Refused(f"il feed precedente non ha lo schema o una sequenza tra 1 e 2^40 - 1 (la nuova sarebbe fuori dal limite)")
    return sequence


@contextlib.contextmanager
def locked(path=None):
    """Un `flock` esclusivo: chi arriva dopo aspetta. Serve a non far sovrapporre generazione, firma e pubblicazione.

    Il file sta nella cartella dei dati del generatore (0700), non in /tmp, dove un altro utente potrebbe averlo messo prima o averlo sostituito.
    """
    path = Path(path) if path else default_lock()
    path.parent.mkdir(parents=True, exist_ok=True, mode=0o700)
    descriptor = os.open(path, os.O_RDWR | os.O_CREAT | os.O_NOFOLLOW, 0o600)
    try:
        fcntl.flock(descriptor, fcntl.LOCK_EX)
        yield
    finally:
        os.close(descriptor)  # chiudere il descrittore libera anche il lock


def is_inert(name):
    """Un asset che il core non sceglie e non legge: il suo nome finisce per uno dei `DROPPED_SUFFIXES` (maiuscole comprese)."""
    return name.lower().endswith(DROPPED_SUFFIXES)


def drop_inert(releases):
    """Copia di `releases` senza gli asset inerti, e quanti ne ha tolti. Non tocca l'originale."""
    kept, dropped = {}, 0
    for repo, items in releases.items():
        kept[repo] = []
        for item in items:
            assets = [asset for asset in item["assets"] if not is_inert(asset["name"])]
            dropped += len(item["assets"]) - len(assets)
            kept[repo].append({**item, "assets": assets})
    return kept, dropped


def render(releases, sequence, now, latest=None):
    document = {
        "schema": SCHEMA,
        "sequence": sequence,
        "generated": timestamp(now),
        "expires": timestamp(now + timedelta(days=VALID_DAYS)),
        "latest": dict(sorted((latest or {}).items())),
        "releases": dict(sorted(releases.items())),
    }
    return json.dumps(document, ensure_ascii=False, separators=(",", ":")).encode("utf-8")


def numbers(releases, size):
    assets = [asset for items in releases.values() for release in items for asset in release["assets"]]
    return {
        "repo": len(releases),
        "release": sum(len(items) for items in releases.values()),
        "asset": len(assets),
        "asset_senza_digest": sum(1 for asset in assets if asset["digest"] is None),
        "byte": size,
    }


def check_document(data):
    """Le regole dello schema: le stesse prima di firmare e dopo aver letto un file. Alza `Refused`."""
    if len(data) > MAX_BYTES:
        raise Refused(f"il feed è di {len(data)} byte: supera il tetto di {MAX_BYTES}")
    try:
        document = json.loads(data.decode("utf-8"), object_pairs_hook=_no_duplicates)
    except (UnicodeDecodeError, ValueError) as error:
        raise Refused(f"il feed non è JSON valido: {error}") from None
    return check_parsed(document)


def _no_duplicates(pairs):
    keys = [key for key, _ in pairs]
    if len(set(keys)) != len(keys):
        raise ValueError("chiave doppia in un oggetto JSON")
    return dict(pairs)


def _moment(value, what):
    if not isinstance(value, str) or not TIME_RULE.fullmatch(value):
        raise Refused(f"{what} non è una data `AAAA-MM-GGTHH:MM:SSZ`")
    try:
        return datetime.strptime(value, "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=timezone.utc)
    except ValueError:
        raise Refused(f"{what} non è una data valida") from None


def check_parsed(document):
    if not isinstance(document, dict) or document.get("schema") != SCHEMA:
        raise Refused(f"manca `schema: {SCHEMA}`")
    if set(document) != {"schema", "sequence", "generated", "expires", "latest", "releases"}:
        raise Refused("le chiavi del documento non sono quelle dello schema")
    sequence = document["sequence"]
    if not isinstance(sequence, int) or isinstance(sequence, bool) or not 1 <= sequence <= MAX_SEQUENCE:
        raise Refused("`sequence` non è un intero tra 1 e 2^40")
    generated, expires = _moment(document["generated"], "`generated`"), _moment(document["expires"], "`expires`")
    if not generated < expires <= generated + timedelta(days=VALID_DAYS):
        raise Refused(f"`expires` deve essere dopo `generated` e al più {VALID_DAYS} giorni")
    repos = document["releases"]
    if not isinstance(repos, dict) or len(repos) > MAX_REPOS:
        raise Refused("`releases` non è un oggetto di repo (o ne ha troppi)")
    latest = document["latest"]
    if not isinstance(latest, dict):
        raise Refused("`latest` non è un oggetto repo → tag")
    for repo, tag in latest.items():
        listed = repos.get(repo)
        if not isinstance(tag, str) or not isinstance(listed, list) or not any(isinstance(r, dict) and r.get("tag_name") == tag for r in listed):
            raise Refused(f"latest: {repo} non punta a una release della sua lista")
    for repo, items in repos.items():
        if not REPO_RULE.fullmatch(repo) or not isinstance(items, list) or len(items) > MAX_RELEASES_PER_REPO:
            raise Refused(f"{repo}: nome o elenco di release non validi")
        prefix = f"https://github.com/{repo}/releases/download/"
        for release in items:
            if not isinstance(release, dict) or set(release) != set(RELEASE_KEYS):
                raise Refused(f"{repo}: una release non ha i campi dello schema")
            if not isinstance(release["tag_name"], str) or not valid_tag(release["tag_name"]) or release["draft"] is not False:
                raise Refused(f"{repo}: tag mancante o bozza")
            if release["name"] is not None and not isinstance(release["name"], str):
                raise Refused(f"{repo} {release['tag_name']}: `name` non è una stringa né null")
            if release["published_at"] is not None and not isinstance(release["published_at"], str):
                raise Refused(f"{repo} {release['tag_name']}: `published_at` non è una stringa né null")
            if not isinstance(release["prerelease"], bool) or not isinstance(release["assets"], list):
                raise Refused(f"{repo} {release['tag_name']}: `prerelease` o `assets` non validi")
            for asset in release["assets"]:
                if not isinstance(asset, dict) or set(asset) != set(ASSET_KEYS):
                    raise Refused(f"{repo} {release['tag_name']}: un asset non ha i campi dello schema")
                if not isinstance(asset["name"], str) or not canonical_download_url(asset["browser_download_url"], repo, release["tag_name"], asset["name"]):
                    raise Refused(f"{repo} {release['tag_name']}: un asset ha un URL che non è `{prefix}<tag>/<nome>` nella forma che il core accetta")
                if not isinstance(asset["size"], int) or isinstance(asset["size"], bool) or asset["size"] < 0:
                    raise Refused(f"{repo} {release['tag_name']}: `size` non valida")
                digest = asset["digest"]
                if digest is not None and not (isinstance(digest, str) and DIGEST_RULE.fullmatch(digest)):
                    raise Refused(f"{repo} {release['tag_name']}: `digest` non è `sha256:<64 esadecimali>` né null")
    return document


# --- Riga di comando -----------------------------------------------------------------------------------------------------


def _check_collected(releases, problems, requested):
    """Il file vuoto, o con troppe richieste fallite, non si scrive e non si firma."""
    total = sum(len(items) for items in releases.values())
    if total == 0:
        raise Refused("le release sono 0: non scrivo né firmo un feed vuoto (il file precedente resta)")
    if len(problems) > MAX_FAILED_SHARE * requested:
        raise Refused(
            f"{len(problems)} richieste fallite su {requested} (più del {MAX_FAILED_SHARE:.0%}): non scrivo né firmo (il file precedente resta)"
        )


def _generate(out, api, previous, public_pem, first, now, plan, say, max_releases, receipts=None):
    now = (now or datetime.now(timezone.utc)).replace(microsecond=0)
    plan = plan if plan is not None else repo_plan()
    # Il precedente prima delle richieste all'API: senza una sequenza verificata non serve chiedere niente.
    base = previous_sequence(previous, public_pem, first)
    releases, latest, problems, stats = collect(plan, api, max_releases=max_releases, receipts=receipts)
    for repo, why in sorted(problems.items()):
        say(f"ATTENZIONE {repo}: {why} (resta fuori dal file, il launcher lo chiede all'API)", file=sys.stderr)
    _check_collected(releases, problems, len(plan))
    sequence = base + 1
    bytes_before = len(render(releases, sequence, now, latest))
    releases, inert = drop_inert(releases)
    data = render(releases, sequence, now, latest)
    say(f"asset inerti tolti {inert}: byte prima {bytes_before}, dopo {len(data)} (tetto {MAX_BYTES})")
    check_document(data)
    out = Path(out)
    temporary = out.with_name(out.name + ".tmp")
    temporary.write_bytes(data)
    os.replace(temporary, out)
    report = numbers(releases, len(data))
    report["latest"] = len(latest)
    report.update(byte_prima=bytes_before, asset_inerti=inert)
    report.update(repo_senza_risposta=len(problems), bozze_scartate=stats["drafts"], asset_scartati=stats["dropped_assets"], sequenza=sequence)
    report.update(
        tag_ricevute=stats["receipt_tags"], tag_ricevute_aggiunti=stats["receipt_added"], tag_404=len(stats["receipt_404"]),
        tag_inutilizzabili=len(stats["receipt_unusable"]), ricevute_fuori_piano=stats["receipt_other_repos"],
    )
    say(
        "repo {repo}, con latest {latest}, release {release}, asset {asset}, asset senza digest {asset_senza_digest}, byte {byte} "
        "(sequenza {sequenza}; repo senza risposta {repo_senza_risposta}, bozze scartate {bozze_scartate}, asset scartati {asset_scartati})".format(**report)
    )
    say(
        "ricevute: tag nei repo del piano {tag_ricevute}, aggiunti oltre la finestra {tag_ricevute_aggiunti}, 404 {tag_404}, "
        "non utilizzabili {tag_inutilizzabili}, repo delle ricevute fuori dal piano {ricevute_fuori_piano}".format(**report)
    )
    for item in stats["receipt_404"]:
        say(f"RICEVUTA 404 {item}: il tag non esiste più, resta fuori dal file", file=sys.stderr)
    for item in stats["receipt_unusable"]:
        say(f"RICEVUTA non utilizzabile {item}: bozza o tag che il core non legge", file=sys.stderr)
    return report, base


def build(out, api, previous=None, now=None, plan=None, say=print, max_releases=DEFAULT_MAX_RELEASES, first=False, public_pem=None, lock=None, receipts=None):
    """Scrive il feed (non firmato) sotto il lock. Rifiuta, senza toccare `out`, se il precedente non torna o il risultato è vuoto."""
    public_pem = public_pem if public_pem is not None else public_key_bytes()
    with locked(lock):
        report, _ = _generate(out, api, previous, public_pem, first, now, plan, say, max_releases, receipts)
    return report


def write_light_files(signed_path, sequence):
    """Accanto al `.signed`: il suo gzip (byte esatti, senza data, così lo stesso file dà lo stesso gzip) e l'indice piccolo che il lettore
    scarica ogni 6 ore. L'indice non è firmato: è un suggerimento, la fiducia resta la firma del `.signed`."""
    signed_path = Path(signed_path)
    data = signed_path.read_bytes()
    gz_path, index_path = signed_path.with_name(signed_path.name + ".gz"), signed_path.with_name(f"{FEED_NAME}.indice.json")
    gz_path.write_bytes(gzip.compress(data, compresslevel=9, mtime=0))
    index = {"schema": INDEX_SCHEMA, "sequence": sequence, "sha256": hashlib.sha256(data).hexdigest(), "bytes": len(data)}
    index_path.write_text(json.dumps(index, separators=(",", ":")) + "\n", encoding="utf-8")
    return gz_path, index_path


def publish(out_dir, api, key, publisher, previous=None, now=None, plan=None, say=print, max_releases=DEFAULT_MAX_RELEASES, first=False, public_pem=None, lock=None, receipts=None):
    """Genera, firma e pubblica sotto lo stesso lock; prima di caricare rilegge la sequenza online e deve essere ancora quella letta."""
    import catalogo_remoto

    public_pem = public_pem if public_pem is not None else public_key_bytes()
    out_dir = Path(out_dir)
    with locked(lock):
        out_dir.mkdir(parents=True, exist_ok=True)
        source, signed_path = out_dir / f"{FEED_NAME}.json", out_dir / f"{FEED_NAME}.signed"
        report, base = _generate(source, api, previous, public_pem, first, now, plan, say, max_releases, receipts)
        signed_path.write_bytes(catalogo_remoto.sign(source.read_bytes(), key, public_pem))
        write_light_files(signed_path, report["sequenza"])
        online = previous_sequence(previous, public_pem, first)
        if online != base:
            raise Refused(f"la sequenza online è passata da {base} a {online} mentre generavo: non pubblico, riparti da capo")
        publisher(signed_path)
    say(f"pubblicata la sequenza {report['sequenza']}")
    return report


def child_env(hidden=()):
    """L'ambiente del programma che carica: senza i nomi in `hidden` (la chiave di firma, il token del feed) e senza ogni variabile il cui
    nome dice «chiave», «token», «segreto», «password»... Restano `GH_TOKEN` e `GITHUB_TOKEN`: `gh` ne ha bisogno per caricare."""
    return {name: value for name, value in os.environ.items() if name not in hidden and (name in KEPT_FOR_GH or not SECRET_NAME.search(name))}


def publish_with_script(signed_path, hidden=()):
    env = child_env(hidden)
    env.setdefault("GH_REPO", "pampa-stack/shiftanything")
    signed_path = Path(signed_path)
    files = [signed_path, signed_path.with_name(signed_path.name + ".gz"), signed_path.with_name(f"{FEED_NAME}.indice.json")]
    done = subprocess.run([str(ROOT / "packaging" / "pubblica-release.sh"), "catalogo", *map(str, files)], env=env)
    if done.returncode != 0:
        raise Refused(f"pubblica-release.sh ha risposto {done.returncode}")


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("repos", help="stampa i repo e il per_page")
    commands.add_parser("ricevute", help="stampa i tag delle ricevute del core (JSON)")
    build_cmd = commands.add_parser("build")
    build_cmd.add_argument("--out", required=True)
    publish_cmd = commands.add_parser("pubblica", help="build, firma, ricontrollo della sequenza e pubblicazione sotto un solo lock")
    publish_cmd.add_argument("--out-dir", required=True)
    publish_cmd.add_argument("--key-env", default="SHIFT_CATALOG_SIGNING_KEY")
    for command in (build_cmd, publish_cmd):
        command.add_argument("--previous", help="il feed precedente (file o URL) per la sequenza; predefinito: quello pubblicato")
        command.add_argument("--prima", action="store_true", help="la prima pubblicazione: senza un precedente la sequenza parte da 1 (altrimenti un 404 è un errore)")
        command.add_argument("--lock", help="il file del flock (predefinito feed.lock nella cartella dei dati del generatore, $XDG_DATA_HOME/shift-feed-rilasci/)")
        command.add_argument("--max-releases", type=int, default=DEFAULT_MAX_RELEASES, help="il tetto di release per repo, `latest` compresa (predefinito %(default)s)")
        command.add_argument("--ricevute", help="il JSON {repo: [tag]} dei tag delle ricevute; predefinito: l'example `ricevute_tag` del core (cargo, senza rete)")
        command.add_argument("--token-env", help=f"legge il token da questa variabile d'ambiente (predefinito {DEFAULT_TOKEN_ENV}); senza, usa `gh api`")
    check_cmd = commands.add_parser("check")
    check_cmd.add_argument("--in", dest="source", required=True)
    args = parser.parse_args(argv)
    import catalogo_remoto

    try:
        if args.command == "repos":
            for repo, per_page in repo_plan().items():
                print(f"{repo} {per_page}")
        elif args.command == "ricevute":
            print(json.dumps(receipt_tags(), indent=2, sort_keys=True))
        elif args.command in ("build", "pubblica"):
            env_name = args.token_env or DEFAULT_TOKEN_ENV
            api = Api(token=os.environ.get(env_name) or None)
            common = dict(previous=args.previous, max_releases=args.max_releases, first=args.prima, lock=args.lock, receipts=receipt_tags(args.ricevute))
            if args.command == "build":
                build(args.out, api, **common)
            else:
                key = catalogo_remoto.private_key(args.key_env)
                hidden = (args.key_env, DEFAULT_KEY_ENV, env_name, DEFAULT_TOKEN_ENV)
                publish(args.out_dir, api, key, lambda path: publish_with_script(path, hidden), **common)
        else:
            check_document(Path(args.source).read_bytes())
            print("feed valido")
    except (Refused, Unreliable, catalogo_remoto.Refused) as why:
        print(f"RIFIUTATO: {why}", file=sys.stderr)
        return 1
    except OSError as error:  # file, lock, programma che non parte: un rifiuto, non un'eccezione
        print(f"RIFIUTATO: errore di sistema ({type(error).__name__}, errno {error.errno})", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
