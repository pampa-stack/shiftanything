"""Canali terzi con hash: winget e Homebrew cask (#mandato canali-terzi-hash).

Riusa `tools/standard_installabile.py`, non lo copia: stelle, stabilita della
release, componente della scheda e forma del pacchetto restano i suoi. Qui c'e'
solo la fonte in piu': il file indicato dal manifest winget
(`microsoft/winget-pkgs`, manifest YAML, solo i dati) o dal cask Homebrew
(`Homebrew/homebrew-cask`, `formulae.brew.sh/api/cask/<nome>.json`, solo i dati)
vale SOLO se l'indirizzo sta dentro il repository o il dominio ESATTO
dell'autore della scheda e se c'e' lo SHA-256. Il launcher poi scarica quel
file, ricontrolla l'host finale dopo i redirect e ne controlla lo SHA-256
prima di installare, come per i pacchetti dell'autore.

Formati gia' installabili oggi, gli stessi del tasto: su Windows x64 solo
`.exe` (NSIS/Inno, riconosciuti dal contenuto) e `.zip` portatile; su macOS
arm64 solo `.dmg` e `.zip`. `.msi`, `.msix` e `.pkg` restano fuori (li fa un
altro lavoro) e Flathub non ha hash di file, quindi non si costruisce. Le voci
"per nome" (senza indirizzo ne' hash) non si contano.
"""

import json
import re
from urllib.error import HTTPError
from urllib.parse import unquote, urlparse
from urllib.request import Request, build_opener, HTTPRedirectHandler

import standard_installabile as standard

# Solo i formati che il launcher installa gia' oggi, senza niente scritto apposta.
THIRD_SUFFIXES = {
    "windows/x64": (".exe", ".zip"),
    "macos/arm64": (".dmg", ".zip"),
}
THIRD_KINDS = {".exe": "SetupExe", ".zip-windows": "PortableZip", ".dmg": "Dmg", ".zip-mac": "MacZip"}
SOURCES = {"winget": "windows/x64", "homebrew": "macos/arm64"}
SHA256_RULE = re.compile(r"[0-9a-f]{64}")
NUMERIC_CORE = re.compile(r"[vV]?(\d+(?:\.\d+)+)")

# L'architettura che il tasto serve, per sistema: solo quella, senza guest.
THIRD_ARCH = {"windows/x64": "x64", "macos/arm64": "arm64"}


def _site_parts(card):
    """(host, percorso normalizzato) del sito della scheda, o (None, None)."""
    site = (card.get("website") or card.get("site") or "").strip()
    if not site:
        return None, None
    try:
        parsed = urlparse(site if "://" in site else f"https://{site}")
    except ValueError:
        return None, None
    if not parsed.hostname:
        return None, None
    return parsed.hostname.lower(), normalized_path(parsed.path or "/")


# Host condivisi tra progetti diversi, sito o suoi sottodomini: qui conta anche
# il percorso del progetto (il sito della scheda), mai il solo host.
SHARED_HOSTS = frozenset({"github.io", "gitlab.io", "sourceforge.net", "sourceforge.io", "gitlab.com", "github.com"})


def _is_shared(site):
    site = _strip_www(site)
    return any(site == shared or site.endswith(f".{shared}") for shared in SHARED_HOSTS)


def _strip_www(host):
    return host[4:] if host.startswith("www.") else host


def normalized_path(raw_path):
    """Il percorso decodificato, o None se gioca con escape o punti.

    Rifiuta i separatori codificati (`%2f`, `%5c`), gli escape rimasti e i
    segmenti `.`/`..` dopo la decodifica: `/%2e%2e/` non risale da nessuna
    parte.
    """
    if re.search(r"%(2f|5c)", raw_path, re.IGNORECASE):
        return None
    try:
        path = unquote(raw_path)
    except ValueError:
        return None
    if "%" in path or "\\" in path:
        return None
    segments = [seg for seg in path.split("/") if seg not in ("", ".")]
    if any(seg == ".." for seg in segments):
        return None
    return "/" + "/".join(segments)


def url_inside_author(url, card):
    """Solo https, indirizzo normalizzato, dentro il repo o il dominio ESATTO dell'autore.

    Vale `github.com/<repo>/releases/download/…`, il percorso del progetto su
    un host condiviso (`gitlab.com/<gruppo>/<app>/…`,
    `sourceforge.net/projects/<app>/…`) o l'host del sito della scheda
    (senza sottodomini qualsiasi: solo l'uguale, a meno del `www.` iniziale).
    Niente query, frammenti, spazi né backslash: l'indirizzo che finisce
    nell'esito e' quello giudicato qui.
    """
    try:
        parsed = urlparse(url)
    except ValueError:
        return False
    if parsed.scheme != "https" or not parsed.hostname:
        return False
    if parsed.query or parsed.fragment or " " in url or "\\" in url:
        return False
    host = parsed.hostname.lower()
    if "%" in host:
        return False
    path = normalized_path(parsed.path)
    if path is None or not path.startswith("/"):
        return False
    found = standard.GITHUB_REPO.fullmatch(card.get("repo") or "")
    repo = found[1].lower() if found else None
    if found and host == "github.com":
        # `owner/repo` non distingue maiuscole su GitHub; il resto del percorso sì.
        return path.lower().startswith(f"/{repo}/releases/download/")
    site, site_path = _site_parts(card)
    if site and host != "github.com":
        if _is_shared(site):
            if site_path is not None and site_path != "/":
                return host == site and (path == site_path or path.startswith(site_path + "/"))
        # Uguaglianza esatta a meno del `www.` iniziale da entrambi i lati:
        # niente sottodomini qualsiasi — `attacker.element.io` non è
        # `element.io`, mentre `www.` è solo l'alias convenzionale dello stesso sito.
        elif _strip_www(host) == _strip_www(site):
            return True
    return False


def clean_sha(value):
    text = str(value or "").strip().lower()
    return text if SHA256_RULE.fullmatch(text) else None


class _NoRedirect(HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


GITHUB_CDN = frozenset({"release-assets.githubusercontent.com", "objects.githubusercontent.com"})


def _version_tuple(text):
    """La versione come numeri confrontabili, o None se non si legge."""
    try:
        return tuple(int(part) for part in str(text or "").split("."))
    except ValueError:
        return None


def _is_behind(wanted, tagged):
    """La versione del manifest e' piu' vecchia di quella della release.

    Solo indietro: una versione piu' nuova della release non e' ancora
    uscita dall'autore, e senza numeri non si confronta niente.
    """
    old, new = _version_tuple(wanted), _version_tuple(tagged)
    if old is None or new is None:
        return False
    size = max(len(old), len(new))
    old = old + (0,) * (size - len(old))
    new = new + (0,) * (size - len(new))
    return old < new


def _hop_ok(url, card, initial_host):
    """Il salto rispetta la regola dell'autore, o e' la CDN di GitHub dopo github.com."""
    if not url.startswith("https://"):
        return False
    if url_inside_author(url, card):
        return True
    try:
        host = urlparse(url).hostname or ""
    except ValueError:
        return False
    return initial_host == "github.com" and host.lower() in GITHUB_CDN


def resolve_chain(url, card, limit=6, opener=None):
    """La catena dei redirect senza scaricare, salto per salto.

    Ritorna `(finale, byte_totali_o_None, errore_o_None)`. Ogni salto deve
    restare https e dentro l'autore (stessa regola dell'indirizzo iniziale);
    l'unica eccezione e' la CDN di GitHub dopo un indirizzo github.com (e'
    l'infrastruttura di GitHub stessa). Il finale deve rispondere 2xx. Il nome
    del file resta quello dell'indirizzo del manifest. `opener` finto solo per
    i test (registra gli indirizzi chiesti).
    """
    opener = opener or build_opener(_NoRedirect)
    try:
        initial_host = (urlparse(url).hostname or "").lower()
    except ValueError:
        return url, None, "indirizzo non valido"
    current = url
    for _ in range(limit + 1):
        if not _hop_ok(current, card, initial_host):
            return current, None, "un salto esce dal repository o dal dominio esatto dell'autore"
        try:
            req = Request(current, headers={"User-Agent": "ArtCraft-Launcher", "Range": "bytes=0-0"})
            with opener.open(req, timeout=30) as response:
                status = response.status
                headers = response.headers
        except HTTPError as error:
            status, headers = error.code, error.headers or {}
            if status not in (301, 302, 303, 307, 308):
                return current, None, f"il file non si raggiunge (HTTP {status})"
        except Exception as error:
            return current, None, f"il file non si raggiunge ({error})"
        if status in (301, 302, 303, 307, 308):
            try:
                location = headers.get("Location")
            except Exception:
                location = None
            if not location:
                return current, None, "redirect senza destinazione"
            from urllib.parse import urljoin
            current = urljoin(current, location)
            continue
        if status in (200, 206):
            total = None
            try:
                if status == 206:
                    ranged = headers.get("Content-Range", "")
                    found = re.search(r"/(\d+)", ranged)
                    total = int(found.group(1)) if found else None
                else:
                    lengt = headers.get("Content-Length")
                    total = int(lengt) if lengt and lengt.isdigit() else None
            except Exception:
                total = None
            return current, total, None
        return current, None, f"il file non si scarica (HTTP {status})"
    return current, None, "troppi redirect"


def file_record(source, url, sha256, size=0, kind=None, version=None, arch=None, scope=None):
    """Un file indicato da winget o Homebrew: indirizzo, hash, lunghezza, tipo, versione, arch, ambito."""
    return {"source": source, "url": url, "sha256": sha256, "size": size,
            "kind": kind, "version": version, "arch": arch, "scope": scope}


# Tipi di installer winget che il launcher non installa: il contenuto non è un setup per utente.
INSTALLER_OUT = frozenset({"msi", "msix", "msixbundle", "appx", "wix", "burn"})


def _manifest_defaults(manifest_text):
    """Versione, tipo e ambito del manifest (righe fuori dagli installer)."""
    version, kind, scope = None, None, None
    for line in str(manifest_text or "").splitlines():
        stripped = line.strip()
        if stripped.startswith(("- ", "#")) or ":" not in stripped:
            continue
        key, _, value = stripped.partition(":")
        key = key.strip().lower()
        value = value.strip().strip("'\"")
        if key == "packageversion" and not version:
            version = value
        elif key == "installertype" and not kind:
            kind = value
        elif key == "scope" and not scope:
            scope = value
    return version, kind, scope


def winget_installers(manifest_text):
    """Gli installer di un manifest winget, con solo la libreria standard.

    Per installer: indirizzo, SHA-256, architettura, tipo e ambito (con i
    valori del manifest quando mancano); in più la versione del pacchetto del
    manifest. Le voci "per nome" (senza indirizzo) non escono da qui.
    """
    version, default_kind, default_scope = _manifest_defaults(manifest_text)
    found, current = [], {}
    for line in str(manifest_text or "").splitlines():
        stripped = line.strip()
        if stripped.startswith("- "):
            if current:
                found.append(current)
                current = {}
            stripped = stripped[2:].strip()
        if ":" not in stripped:
            continue
        key, _, value = stripped.partition(":")
        key = key.strip().lower()
        value = value.strip().strip("'\"")
        if key in ("installerurl", "url"):
            current["url"] = value
        elif key in ("installersha256", "sha256", "hash"):
            current["sha256"] = value
        elif key in ("architecture", "arch"):
            current["arch"] = value
        elif key in ("installertype", "type"):
            current["kind"] = value
        elif key in ("scope",):
            current["scope"] = value
    if current:
        found.append(current)
    rows = []
    for row in found:
        if not row.get("url"):
            continue
        row.setdefault("kind", default_kind)
        row.setdefault("scope", default_scope)
        if version is not None:
            row["version"] = version
        rows.append(row)
    return rows


def homebrew_files(cask_text, _depth=0):
    """I file di un cask Homebrew (`formulae.brew.sh/api/cask/<nome>.json`).

    La versione del cask viaggia con ogni file; le `variations` escono come
    file a parte. Oltre una piccola profondità ci si ferma: un JSON fatto di
    liste annidate non abortisce il controllo.
    """
    if _depth > 4:
        return []
    try:
        data = json.loads(cask_text) if isinstance(cask_text, str) else cask_text
    except (ValueError, TypeError, RecursionError):
        return []
    if isinstance(data, list):
        if _depth > 2:
            return []
        return [row for item in data for row in homebrew_files(item, _depth + 1)]
    if not isinstance(data, dict):
        return []
    version = data.get("version")
    rows = []
    if isinstance(data.get("url"), str) and data.get("url"):
        rows.append({"url": data["url"], "sha256": data.get("sha256"), "version": version})
    variants = data.get("variations")
    if isinstance(variants, dict):
        for variant in variants.values():
            if isinstance(variant, dict) and isinstance(variant.get("url"), str) and variant.get("url"):
                rows.append({"url": variant["url"], "sha256": variant.get("sha256"), "version": variant.get("version", version)})
    return rows


def _arch_match(arch, system):
    return str(arch or "").strip().lower() == THIRD_ARCH[system]


def pick(files, source, system):
    """Il file del canale terzo per questo sistema, o None.

    Su Windows solo l'installer x64 di un tipo installabile, anche con ambito
    da macchina (il launcher lo dice prima e chiede il permesso a Windows);
    burn/wix/msi restano fuori. Su Mac il file arm64, o l'unico file quando il
    cask ne offre uno solo (universale). L'hash e la versione restano quelli
    letti dal manifest: niente sostituzioni.
    """
    if SOURCES.get(source) != system:
        return None
    candidates = []
    for row in files or []:
        sha = clean_sha(row.get("sha256"))
        if not row.get("url") or not sha:
            continue
        kind = str(row.get("kind") or "").strip().lower()
        if kind in INSTALLER_OUT:
            continue
        scope = str(row.get("scope") or "").strip().lower() or None
        record = file_record(source, row["url"], sha, row.get("size") or 0,
                             kind=row.get("kind"), version=row.get("version"),
                             arch=row.get("arch"), scope=scope)
        candidates.append(record)
    if system == "windows/x64":
        for record in candidates:
            if _arch_match(record["arch"], system):
                return record
        return None
    if len(candidates) == 1:
        return candidates[0]
    for record in candidates:
        name = record["url"].rsplit("/", 1)[-1].split("?", 1)[0]
        try:
            name = unquote(name)
        except ValueError:
            continue
        if standard.platform_fit(name, system) == 0:
            return record
    return None


def _numeric_core(text):
    """Il cuore numerico iniziale (`1.2.3.4`) di un tag o di una versione, o None."""
    found = NUMERIC_CORE.match(str(text or "").replace("_", ".").split(",")[0].strip())
    return found.group(1) if found else None


URL_VERSION = re.compile(r"[vV]?(\d+(?:\.\d+)+)")
FILE_VERSION = re.compile(r"\d+(?:\.\d+)+")
FILE_EXTENSION = re.compile(r"[A-Za-z]{1,10}")
PRE_RELEASE = re.compile(r"(?<![a-z])(?:alpha|beta|preview|pre|canary|nightly|snapshot|dev|rc)(?![a-z])\d*", re.IGNORECASE)


def _file_version_matches(url, version):
    """Ogni versione scritta nel nome del file deve essere quella del file.

    Dal nome (senza estensione) si prendono TUTTE le sequenze `numero.numero...`:
    se una qualsiasi è diversa dalla versione, niente Installa — `x64` e
    `64bits` non sono versioni perché senza punto. Un nome senza versioni
    scritte passa comunque qui.
    """
    try:
        name = unquote(urlparse(url).path).rsplit("/", 1)[-1]
    except ValueError:
        return False
    wanted = _numeric_core(version)
    if not wanted:
        return False
    stem = name
    while "." in stem:
        head, _, tail = stem.rpartition(".")
        if not (head and FILE_EXTENSION.fullmatch(tail)):
            break
        stem = head
    for found in FILE_VERSION.finditer(stem):
        if found.group(0) != wanted:
            return False
    return True


def _url_version_matches(url, version):
    """Ogni versione scritta nell'indirizzo deve essere quella del file.

    Da ogni pezzo del percorso si prendono tutte le sequenze
    `numero.numero...`, come nel nome del file: se una qualsiasi e' diversa
    dalla versione, niente Installa (`64bits` o `win-x64` non sono versioni
    perche' senza punto; `release-1.2.3` invece ne porta una). Un indirizzo
    senza versioni scritte passa comunque qui (la versione del file resta
    legata alla release).
    """
    try:
        segments = unquote(urlparse(url).path).split("/")
    except ValueError:
        return False
    wanted = _numeric_core(version)
    if not wanted:
        return False
    for segment in segments:
        for found in FILE_VERSION.finditer(segment):
            if found.group(0) != wanted:
                return False
    return True


def _release_digest(release, name):
    """L'hash che la release pubblica per il file `name`, o None.

    Il digest e' quello che l'API di GitHub calcola sul file salvato
    (`sha256:...`): quando la release lo pubblica, il manifest deve dire
    lo stesso, come il launcher chiede a ogni installazione.
    """
    for asset in release.get("assets") or []:
        if not isinstance(asset, dict) or asset.get("name") != name:
            continue
        digest = str(asset.get("digest") or "")
        if digest.startswith("sha256:"):
            digest = digest[len("sha256:"):]
        if clean_sha(digest):
            return digest.strip().lower()
    return None


def evaluate(card, stars, release, system, today, third, former=(), *, store_policy=False):
    """Lo standard per un file di winget/Homebrew: come `standard.evaluate`.

    `third` e' `file_record(source, url, sha256)` con versione dal manifest.
    La politica del lotto C (#577) richiede licenza, asset della release
    corrente e scope utente su Windows, a prescindere dalle stelle.
    Rifiuta l'indirizzo fuori dall'autore, l'hash mancante, i formati e i tipi
    fuori elenco, il file di un'altra versione o architettura e le voci "per
    nome". Un manifest indietro rispetto alla release passa con la sua
    versione, il suo hash e il suo indirizzo; uno avanti (una versione che
    l'autore non ha ancora pubblicato) no. L'ambito da macchina passa ma resta
    scritto nell'esito: il launcher lo dice prima e chiede il permesso a
    Windows. Il nome del file deve dire da solo l'architettura giusta ed essere
    del componente della scheda (niente rinomina da fuori) e ogni versione
    scritta nell'indirizzo deve essere quella del file. Il resto e' dello
    standard, riusato.
    """
    def no(why, **extra):
        return {"passes": False, "why": why, **extra}

    if not third or not third.get("url") or not clean_sha(third.get("sha256")):
        return no("hash mancante per il file del canale terzo")
    if SOURCES.get(third.get("source")) != system:
        return no("canale terzo di un altro sistema")
    if str(third.get("kind") or "").strip().lower() in INSTALLER_OUT:
        return no("il launcher non installa questo tipo di installer da canale terzo")
    scope = str(third.get("scope") or "").strip().lower() or None
    if store_policy:
        if not str(card.get("license") or "").strip():
            return no("licenza della scheda mancante")
        if not any(asset.get("browser_download_url") == third["url"] for asset in (release or {}).get("assets", [])):
            return no("il file non è pubblicato nella release corrente del repository")
    if not url_inside_author(third["url"], card):
        return no("indirizzo fuori dal repository o dal dominio esatto dell'autore")
    if system == "windows/x64" and not _arch_match(third.get("arch"), system):
        return no("installer di un'altra architettura")
    if not third.get("version"):
        return no("il manifest non dice la versione del file")
    if PRE_RELEASE.search(str(third["version"])):
        return no("il file del canale terzo è una versione di prova, non quella stabile della release")
    tag = release.get("tag_name")
    if tag is None:
        return no("nessuna release")
    # Il launcher legge la versione solo da un tag in chiaro (`version::parse`): un tag che non si
    # legge non installa mai («la versione scelta non è ancora disponibile»), quindi niente tasto.
    if not re.fullmatch(r"[vV]?\d+(?:\.\d+){1,3}", str(tag)):
        return no("tag che il launcher non legge come versione")
    wanted, tagged = _numeric_core(third["version"]), _numeric_core(tag)
    if not wanted or not tagged or (wanted != tagged and (store_policy or not _is_behind(wanted, tagged))):
        return no("il file del canale terzo non è della versione della release")
    if not _file_version_matches(third["url"], third["version"]):
        return no("il nome del file nomina un'altra versione")
    if not _url_version_matches(third["url"], third["version"]):
        return no("il tag nell'indirizzo non è della versione del file")
    raw = third["url"].rsplit("/", 1)[-1].split("?", 1)[0].split("#", 1)[0]
    try:
        name = unquote(raw)
    except ValueError:
        return no("nome del file illeggibile")
    if "%" in name or not name or "/" in name:
        return no("nome del file illeggibile o con sequenze di escape")
    published = _release_digest(release, name)
    if published is not None and published != clean_sha(third["sha256"]):
        return no("l'hash del canale terzo non coincide con quello pubblicato per questo file")
    suffix = standard.suffix_of(name, system)
    if suffix not in (THIRD_SUFFIXES.get(system) or ()):
        return no(f"il launcher non installa un pacchetto {suffix or 'sconosciuto'} da canale terzo")
    if not store_policy:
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
        return no("release più vecchia di 1095 giorni")
    names = standard.aliases(card, former)
    if standard.platform_fit(name, system) is None or not standard.same_component(name, names):
        return no("il nome del file non dice l'architettura giusta o è di un altro componente")
    if not third.get("size"):
        return no("lunghezza del file sconosciuta")
    if store_policy and system == "windows/x64" and scope != "user":
        return no("il manifest non dichiara scope utente", scope=scope)
    row = {"passes": True, "why": "", "tag": tag, "asset": name, "suffix": suffix, "sha256": clean_sha(third["sha256"]),
           "bytes": third.get("size") or 0, "url": third["url"], "source": third["source"],
           "file_version": str(third["version"]).strip(),
           "release_date": (release.get("published_at") or "")[:10]}
    if scope is not None:
        row["scope"] = scope
    return row
