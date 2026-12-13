"""Il feed delle release firmato (#661): un solo file per tutti i repo che il launcher chiede all'API di GitHub.

Scrive `shift-releases-v1.json` (schema FISSO, deciso dal MAIN nel commento 7676465600 dell'issue #661). Il file si firma
con la stessa catena del catalogo e si pubblica nella release `catalogo`:

    python3 tools/feed_rilasci.py repos                                   # l'elenco dei repo e il `per_page` di ciascuno
    python3 tools/feed_rilasci.py build --out DIR/shift-releases-v1.json  # chiede l'API, scrive il file, stampa i numeri
    python3 tools/catalogo_remoto.py sign --in DIR/shift-releases-v1.json --out DIR/shift-releases-v1.signed
    python3 tools/feed_rilasci.py check --in DIR/shift-releases-v1.json
    GH_REPO=pampa-stack/shiftanything packaging/pubblica-release.sh catalogo DIR/shift-releases-v1.signed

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
import json
import os
import re
import subprocess
import sys
import time
import tomllib
import urllib.error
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
DEFAULT_TOKEN_ENV = "SHIFT_FEED_TOKEN"
# Quante release per repo entrano nel file. Con `per_page` pieno il file reale era di 84,9 MB (13 dic 2026, 1058 repo):
# con 5 per repo sta sotto il tetto (circa 18 MiB). Il valore è una proposta da confermare con il MAIN.
DEFAULT_MAX_RELEASES = 5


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


# --- L'API di GitHub ----------------------------------------------------------------------------------------------------


class NotFound(Exception):
    pass


class Api:
    """Un modo di chiedere `repos/<repo>/releases`: `gh api` o un token d'ambiente. Nessun segreto in argv o nei messaggi."""

    def __init__(self, token=None, gh="gh"):
        self.token, self.gh = token, gh

    def releases(self, repo, per_page):
        path = f"repos/{repo}/releases?per_page={per_page}"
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
            raise OSError(done.stderr.strip().splitlines()[-1][:200] if done.stderr.strip() else f"gh ha risposto {done.returncode}")
        try:
            return json.loads(done.stdout)
        except ValueError:
            raise OSError("risposta non JSON") from None


# --- Il file -------------------------------------------------------------------------------------------------------------


def trim_release(item, repo, stats):
    """I campi dello schema di una release, o `None` per una bozza o una forma che non si legge."""
    if not isinstance(item, dict) or item.get("draft") is True:
        stats["drafts"] += 1 if isinstance(item, dict) else 0
        return None
    tag = item.get("tag_name")
    if not isinstance(tag, str) or not tag:
        stats["unreadable_releases"] += 1
        return None
    prefix = f"https://github.com/{repo}/releases/download/"
    assets = []
    for asset in item.get("assets") or []:
        if not isinstance(asset, dict) or not isinstance(asset.get("name"), str):
            stats["dropped_assets"] += 1
            continue
        url = asset.get("browser_download_url")
        # Il core rifiuta il resto: un URL fuori dal repo non entra nel file.
        if not isinstance(url, str) or not url.startswith(prefix):
            stats["dropped_assets"] += 1
            continue
        digest = asset.get("digest")
        size = asset.get("size")
        assets.append(
            {
                "name": asset["name"],
                "browser_download_url": url,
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


def collect(plan, api, workers=6, max_releases=DEFAULT_MAX_RELEASES):
    """({repo: [release]}, errori, statistiche) interrogando l'API per ogni repo del piano."""
    stats = {"drafts": 0, "unreadable_releases": 0, "dropped_assets": 0}
    problems = {}

    def one(repo):
        try:
            return repo, api.releases(repo, plan[repo])
        except NotFound:
            return repo, "404: il repo non c'è o non è visibile"
        except OSError as error:
            return repo, str(error)

    releases = {}
    with ThreadPoolExecutor(max_workers=workers) as pool:
        for repo, answer in pool.map(one, sorted(plan)):
            if isinstance(answer, str):
                problems[repo] = answer
            elif not isinstance(answer, list):
                problems[repo] = "la risposta non è una lista"
            else:
                kept = [trim_release(item, repo, stats) for item in answer]
                releases[repo] = [release for release in kept if release][:max_releases]
    return releases, problems, stats


def timestamp(moment):
    return moment.strftime("%Y-%m-%dT%H:%M:%SZ")


def previous_sequence(source):
    """La sequenza del file già pubblicato: `source` è un percorso, un URL, o `None` per quello pubblicato; 404 vuol dire 0."""
    if source is None:
        source = PUBLISHED_URL
    if source.startswith("https://"):
        try:
            with urllib.request.urlopen(urllib.request.Request(source, headers={"User-Agent": "shift-feed-rilasci"}), timeout=120) as response:
                data = response.read(MAX_BYTES + 4096)
        except urllib.error.HTTPError as error:
            if error.code == 404:
                return 0
            raise Refused(f"non riesco a leggere il feed già pubblicato (HTTP {error.code}): senza la sequenza precedente non si riparte") from None
        except (urllib.error.URLError, TimeoutError) as error:
            raise Refused(f"non riesco a leggere il feed già pubblicato ({type(error).__name__}): senza la sequenza precedente non si riparte") from None
    else:
        data = Path(source).read_bytes()
    # Il file firmato ha la riga della firma (base64, senza `{`) e poi il JSON.
    start = data.find(b"{")
    try:
        document = json.loads(data[start:]) if start >= 0 else None
    except ValueError:
        document = None
    if not isinstance(document, dict):
        raise Refused("il feed precedente non si legge")
    sequence = document.get("sequence")
    if document.get("schema") != SCHEMA or not isinstance(sequence, int) or sequence < 1:
        raise Refused("il feed precedente non ha lo schema o la sequenza attesi")
    return sequence


def render(releases, sequence, now):
    document = {
        "schema": SCHEMA,
        "sequence": sequence,
        "generated": timestamp(now),
        "expires": timestamp(now + timedelta(days=VALID_DAYS)),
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
    if set(document) != {"schema", "sequence", "generated", "expires", "releases"}:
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
    for repo, items in repos.items():
        if not REPO_RULE.fullmatch(repo) or not isinstance(items, list) or len(items) > MAX_RELEASES_PER_REPO:
            raise Refused(f"{repo}: nome o elenco di release non validi")
        prefix = f"https://github.com/{repo}/releases/download/"
        for release in items:
            if not isinstance(release, dict) or set(release) != set(RELEASE_KEYS):
                raise Refused(f"{repo}: una release non ha i campi dello schema")
            if not isinstance(release["tag_name"], str) or not release["tag_name"] or release["draft"] is not False:
                raise Refused(f"{repo}: tag mancante o bozza")
            if not isinstance(release["prerelease"], bool) or not isinstance(release["assets"], list):
                raise Refused(f"{repo} {release['tag_name']}: `prerelease` o `assets` non validi")
            for asset in release["assets"]:
                if not isinstance(asset, dict) or set(asset) != set(ASSET_KEYS):
                    raise Refused(f"{repo} {release['tag_name']}: un asset non ha i campi dello schema")
                url = asset["browser_download_url"]
                if not isinstance(asset["name"], str) or not isinstance(url, str) or not url.startswith(prefix):
                    raise Refused(f"{repo} {release['tag_name']}: un asset ha un URL fuori da {prefix}")
                if not isinstance(asset["size"], int) or isinstance(asset["size"], bool) or asset["size"] < 0:
                    raise Refused(f"{repo} {release['tag_name']}: `size` non valida")
                digest = asset["digest"]
                if digest is not None and not (isinstance(digest, str) and DIGEST_RULE.fullmatch(digest)):
                    raise Refused(f"{repo} {release['tag_name']}: `digest` non è `sha256:<64 esadecimali>` né null")
    return document


# --- Riga di comando -----------------------------------------------------------------------------------------------------


def build(out, api, previous=None, now=None, plan=None, say=print, max_releases=DEFAULT_MAX_RELEASES):
    now = (now or datetime.now(timezone.utc)).replace(microsecond=0)
    plan = plan if plan is not None else repo_plan()
    releases, problems, stats = collect(plan, api, max_releases=max_releases)
    for repo, why in sorted(problems.items()):
        say(f"ATTENZIONE {repo}: {why} (resta fuori dal file, il launcher lo chiede all'API)", file=sys.stderr)
    sequence = previous_sequence(previous) + 1
    data = render(releases, sequence, now)
    check_document(data)
    Path(out).write_bytes(data)
    report = numbers(releases, len(data))
    report.update(repo_senza_risposta=len(problems), bozze_scartate=stats["drafts"], asset_scartati=stats["dropped_assets"], sequenza=sequence)
    say(
        "repo {repo}, release {release}, asset {asset}, asset senza digest {asset_senza_digest}, byte {byte} "
        "(sequenza {sequenza}; repo senza risposta {repo_senza_risposta}, bozze scartate {bozze_scartate}, asset scartati {asset_scartati})".format(**report)
    )
    return report


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("repos", help="stampa i repo e il per_page")
    build_cmd = commands.add_parser("build")
    build_cmd.add_argument("--out", required=True)
    build_cmd.add_argument("--previous", help="il feed precedente (file o URL) per la sequenza; predefinito: quello pubblicato")
    build_cmd.add_argument("--max-releases", type=int, default=DEFAULT_MAX_RELEASES, help="le release più nuove di ogni repo che entrano nel file (predefinito %(default)s)")
    build_cmd.add_argument("--token-env", help=f"legge il token da questa variabile d'ambiente (predefinito {DEFAULT_TOKEN_ENV}); senza, usa `gh api`")
    check_cmd = commands.add_parser("check")
    check_cmd.add_argument("--in", dest="source", required=True)
    args = parser.parse_args(argv)
    try:
        if args.command == "repos":
            for repo, per_page in repo_plan().items():
                print(f"{repo} {per_page}")
        elif args.command == "build":
            env_name = args.token_env or DEFAULT_TOKEN_ENV
            api = Api(token=os.environ.get(env_name) or None)
            build(args.out, api, previous=args.previous, max_releases=args.max_releases)
        else:
            check_document(Path(args.source).read_bytes())
            print("feed valido")
    except (Refused, Unreliable) as why:
        print(f"RIFIUTATO: {why}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
