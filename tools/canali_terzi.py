"""Canali terzi con hash: winget e Homebrew cask (#mandato canali-terzi-hash).

Riusa `tools/standard_installabile.py`, non lo copia: stelle, stabilita della
release, componente della scheda e forma del pacchetto restano i suoi. Qui c'e'
solo la fonte in piu': il file indicato dal manifest winget
(`microsoft/winget-pkgs`, manifest YAML, solo i dati) o dal cask Homebrew
(`Homebrew/homebrew-cask`, `formulae.brew.sh/api/cask/<nome>.json`, solo i dati)
vale SOLO se l'indirizzo sta dentro il repository o il dominio dell'autore
della scheda e se c'e' lo SHA-256. Il launcher poi scarica quel file e ne
controlla lo SHA-256 prima di installare, come per i pacchetti dell'autore.

Formati gia' installabili oggi, gli stessi del tasto: su Windows x64 solo
`.exe` (NSIS/Inno, riconosciuti dal contenuto) e `.zip` portatile; su macOS
arm64 solo `.dmg` e `.zip`. `.msi`, `.msix` e `.pkg` restano fuori (li fa un
altro lavoro) e Flathub non ha hash di file, quindi non si costruisce. Le voci
"per nome" (senza indirizzo ne' hash) non si contano.
"""

import json
import re
from urllib.parse import unquote, urlparse

import standard_installabile as standard

# Solo i formati che il launcher installa gia' oggi, senza niente scritto apposta.
THIRD_SUFFIXES = {
    "windows/x64": (".exe", ".zip"),
    "macos/arm64": (".dmg", ".zip"),
}
THIRD_KINDS = {".exe": "SetupExe", ".zip-windows": "PortableZip", ".dmg": "Dmg", ".zip-mac": "MacZip"}
SOURCES = {"winget": "windows/x64", "homebrew": "macos/arm64"}
SHA256_RULE = re.compile(r"[0-9a-f]{64}")


def author_hosts(card):
    """Host e repository dell'autore: github.com/<repo> e l'host del sito della scheda."""
    hosts = set()
    repo = (card.get("repo") or "").rstrip("/").lower()
    found = standard.GITHUB_REPO.fullmatch(card.get("repo") or "")
    if found:
        hosts.add("github.com")
    site = (card.get("website") or card.get("site") or "").strip()
    if site:
        try:
            host = urlparse(site if "://" in site else f"https://{site}").hostname
        except ValueError:
            host = None
        if host:
            hosts.add(host.lower())
    return hosts, found[1].lower() if found else None


# Host condivisi tra progetti diversi: un sottodominio non prova niente (lo studio esclude «GitHub e simili»).
SHARED_HOSTS = frozenset({"github.io", "gitlab.io", "sourceforge.net", "sourceforge.io", "gitlab.com", "github.com"})


def url_inside_author(url, card):
    """Solo https, senza query che cambia il file, dentro il repo o il dominio dell'autore.

    Vale il repository della scheda (github.com/<repo>/releases/download/…) o l'host
    del sito della scheda con i suoi sottodomini (cdn, download, distfiles…), mai un
    host condiviso e mai un servizio di impacchettamento di terzi.
    """
    try:
        parsed = urlparse(url)
    except ValueError:
        return False
    if parsed.scheme != "https" or not parsed.hostname:
        return False
    if parsed.fragment or "\\" in url:
        return False
    host = parsed.hostname.lower()
    hosts, repo = author_hosts(card)
    if host == "github.com" and repo:
        return parsed.path.lower().startswith(f"/{repo}/releases/download/")
    for site in hosts - {"github.com"}:
        parent = site.removeprefix("www.")
        if parent in SHARED_HOSTS:
            if host == site:
                return True
        elif host == parent or host.endswith(f".{parent}"):
            return True
    return False


def clean_sha(value):
    text = str(value or "").strip().lower()
    return text if SHA256_RULE.fullmatch(text) else None


def file_record(source, url, sha256, size=0, kind=None, version=None):
    """Un file indicato da winget o Homebrew: indirizzo, hash, lunghezza, tipo di installer, versione."""
    return {"source": source, "url": url, "sha256": sha256, "size": size, "kind": kind, "version": version}


# Tipi di installer winget che il launcher non installa: il contenuto non è un setup per utente.
INSTALLER_OUT = frozenset({"msi", "msix", "msixbundle", "appx", "wix", "burn"})


def winget_installers(manifest_text):
    """Gli installer di un manifest winget, con solo la libreria standard.

    Legge le righe `InstallerUrl:`, `InstallerSha256:`, `Architecture:` e
    `InstallerType:` senza dipendenze esterne; le voci "per nome" (senza
    indirizzo) non escono da qui.
    """
    found, current = [], {}
    for line in str(manifest_text or "").splitlines():
        stripped = line.strip()
        if stripped.startswith("- ") and current:
            found.append(current)
            current = {}
            stripped = stripped[2:].strip()
        if ":" not in stripped:
            continue
        key, _, value = stripped.partition(":")
        key = key.strip().lower()
        value = value.strip().strip("'\"")
        if key in ("installerurl", "installerate", "url"):
            current["url"] = value
        elif key in ("installersha256", "sha256", "hash"):
            current["sha256"] = value
        elif key in ("architecture", "arch"):
            current["arch"] = value
        elif key in ("installertype", "type"):
            current["kind"] = value
    if current:
        found.append(current)
    return [row for row in found if row.get("url")]


def homebrew_files(cask_text):
    """I file di un cask Homebrew (`formulae.brew.sh/api/cask/<nome>.json`)."""
    try:
        data = json.loads(cask_text) if isinstance(cask_text, str) else cask_text
    except (ValueError, TypeError):
        return []
    if isinstance(data, list):
        return [row for item in data for row in homebrew_files(item)]
    urls = data.get("url") if isinstance(data, dict) else None
    if isinstance(urls, str):
        urls = [urls]
    if not isinstance(urls, list):
        return []
    sha = clean_sha((data.get("sha256") if isinstance(data, dict) else None))
    return [{"url": url, "sha256": sha} for url in urls if isinstance(url, str) and url]


def pick(files, source):
    """Il primo file col suo hash, come lo legge il launcher: niente hash, niente voce."""
    for row in files or []:
        sha = clean_sha(row.get("sha256"))
        if row.get("url") and sha:
            return file_record(source, row["url"], sha, row.get("size") or 0)
    return None


def evaluate(card, stars, release, system, today, third, preferred=None, former=()):
    """Lo standard per un file di winget/Homebrew: come `standard.evaluate`.

    `third` e' `file_record(source, url, sha256)`. Rifiuta l'indirizzo fuori
    dall'autore, l'hash mancante o diverso, i formati fuori elenco e le voci
    "per nome". Il resto (stelle, release stabile e recente, componente per
    sistema e chip) e' quello dello standard, riusato.
    """
    def no(why, **extra):
        return {"passes": False, "why": why, **extra}

    sha = clean_sha((third or {}).get("sha256")) if third else None
    if not third or not third.get("url") or not sha:
        return no("hash mancante per il file del canale terzo")
    if SOURCES.get(third.get("source")) != system:
        return no("canale terzo di un altro sistema")
    if str(third.get("kind") or "").strip().lower() in INSTALLER_OUT:
        return no("il launcher non installa questo tipo di installer da canale terzo")
    if not url_inside_author(third["url"], card):
        return no("indirizzo fuori dal repository o dal dominio dell'autore")
    raw = third["url"].rsplit("/", 1)[-1].split("?", 1)[0].split("#", 1)[0]
    name = unquote(raw)
    if "%" in name or not name or "/" in name:
        return no("nome del file illeggibile o con sequenze di escape")
    suffix = standard.suffix_of(name, system)
    if suffix not in (THIRD_SUFFIXES.get(system) or ()):
        return no(f"il launcher non installa un pacchetto {suffix or 'sconosciuto'} da canale terzo")
    if type(stars) is not int:
        return no("stelle sconosciute")
    if stars <= standard.MIN_STARS:
        return no("stelle non oltre 1000")
    if not release or release.get("missing"):
        return no("nessuna release")
    if not standard.stable_release(release):
        return no("ultima release non stabile")
    age = standard.age_days(release, today)
    if age is None or age > standard.RELEASE_MAX_DAYS:
        return no(f"release più vecchia di {standard.RELEASE_MAX_DAYS} giorni")
    names = standard.aliases(card, former)
    if standard.platform_fit(name, system) is None or not standard.same_component(name, names):
        picked = preferred or ""
        if not picked or standard.suffix_of(picked, system) != suffix or not standard.same_component(picked, names):
            return no("solo pacchetti di un altro componente")
        name = picked
    if not third.get("size"):
        return no("lunghezza del file sconosciuta")
    tag = release.get("tag_name")
    if tag is None:
        return no("nessuna release")
    # Il launcher legge la versione solo da un tag in chiaro (`version::parse`): un tag che non si
    # legge non installa mai («la versione scelta non è ancora disponibile»), quindi non prende il tasto.
    if not re.fullmatch(r"[vV]?\d+\.\d+(?:\.\d+)?", str(tag)):
        return no("tag che il launcher non legge come versione")
    # Il file del canale terzo deve essere della stessa versione della release legata: tag e
    # file viaggiano insieme come nel digest, o l'esito descriverebbe un pacchetto di un'altra versione.
    if third.get("version"):
        wanted = re.search(r"(\d+\.\d+(?:\.\d+)?)", str(third["version"]).replace("_", "."))
        tagged = re.search(r"(\d+\.\d+(?:\.\d+)?)", str(tag).replace("_", "."))
        if not wanted or not tagged or wanted.group(1) != tagged.group(1):
            return no("il file del canale terzo non è della versione della release")
    kind = THIRD_KINDS[".zip-windows" if suffix == ".zip" and system == "windows/x64"
                       else ".zip-mac" if suffix == ".zip" else suffix]
    return {"passes": True, "why": "", "tag": tag, "asset": name, "suffix": suffix, "sha256": sha,
            "bytes": third.get("size") or 0, "url": third["url"], "source": third["source"],
            "release_date": (release.get("published_at") or "")[:10]}
