"""Fonti pubbliche del giro candidati di app_nuove_trending."""
import hashlib
import html
import io
import json
import re
import sys
import time
from tempfile import NamedTemporaryFile
import zipfile
from datetime import date, datetime, timedelta, timezone
from pathlib import Path
from urllib.error import HTTPError
from urllib.parse import quote, urlencode, urlsplit, urlunsplit
from urllib.request import HTTPRedirectHandler, Request, build_opener, urlopen
from urllib.robotparser import RobotFileParser
from xml.etree import ElementTree

import canali_terzi
import studio_installa_su_tutte as studio
from agente_schema import write_atomic

ECOS = "https://{}.ecosyste.ms/api/v1/"
SNAP = "https://api.snapcraft.io/v2/snaps/"
SEARCH = "https://api.github.com/search/repositories?"
GITTREND = "https://gittrend.io"
GITTREND_ROBOTS = GITTREND + "/robots.txt"
GITTREND_ELENCO = GITTREND + "/llms.txt"
GITHUB_TRENDING = "https://github.com/trending/"
REGISTRI = {"homebrew": "formulae.brew.sh", "snap": "snapcraft.io", "flathub": "flathub.org", "winget": "winget",
            "nixpkgs": "nixpkgs-unstable", "scoop": "scoop", "chocolatey": "chocolatey"}
# Liste awesome di app desktop (awesome.ecosyste.ms). Non si cercano per tema: i temi macos, linux e
# windows includono anche librerie, guide e strumenti per la sicurezza. Il rapporto dice quali liste
# la fonte non espone piu.
LISTE_AWESOME = (
    "jaywcjlove/awesome-mac", "serhii-londar/open-source-mac-os-apps",
    "correia-jpv/fucking-open-source-mac-os-apps", "correia-jpv/fucking-awesome-mac",
    "jaywcjlove/awesome-swift-macos-apps", "phmullins/awesome-macos", "abordage/awesome-mac",
    "Awesome-Windows/Awesome", "thechampagne/awesome-windows", "0pandadev/awesome-windows",
    "axorax/awesome-free-apps", "Correia-jpv/fucking-Awesome-Linux-Software",
    "sindresorhus/awesome-electron", "correia-jpv/fucking-awesome-electron",
)
LINGUE = ("c", "c++", "c#", "dart", "go", "java", "javascript", "kotlin", "lua", "python",
          "ruby", "rust", "shell", "swift", "typescript")
TELEGRAM = ("githubtrending", "r_coolgithubprojects", "githubfeedx")
PRIORITA = ("homebrew", "winget", "flathub", "snap", "ecosyste-repos", "ecosyste-awesome",
            *("ecosyste-" + nome for nome in REGISTRI), "github-search", "github-trending",
            "gittrend", "openalternative", *("telegram-" + nome.lower() for nome in TELEGRAM))


def url_web(valore):
    if not isinstance(valore, str) or re.search(r'[\s<>]', valore):
        return None
    try:
        p = urlsplit(valore)
        if p.scheme in ("http", "https") and p.hostname and not p.username and not p.password:
            return valore
    except ValueError:
        pass
    return None


def repo_github(valore):
    if not url_web(valore):
        return None
    p = urlsplit(valore)
    if p.netloc.lower() != "github.com":
        return None
    trovato = re.match(r"^/([A-Za-z0-9][A-Za-z0-9-]*)/([\w.-]+)(?:/|$)", p.path, re.ASCII)
    if trovato and trovato[1].lower() not in {
        "about", "apps", "collections", "features", "login", "marketplace", "orgs",
        "pricing", "search", "settings", "sponsors", "topics", "trending",
    }:
        nome = trovato[2].removesuffix(".git")
        if nome.strip("."):
            return f"https://github.com/{trovato[1]}/{nome}"
    return None


def licenza(valore):
    # Le fonti devono fornire SPDX. Le etichette generiche non provano che sia freeware.
    if not isinstance(valore, str) or valore.upper() in {"NONE", "NOASSERTION", "UNKNOWN", "UNLICENSED"}:
        return None
    if re.fullmatch(r"[A-Za-z0-9.+()\- ]{1,160}", valore) and (
        valore in {"MIT", "ISC", "Unlicense", "0BSD", "Zlib", "Artistic-2.0", "freeware"}
        or any(c in valore for c in ".-+")
    ):
        return valore
    return None


def candidato(fonte, id_fonte, nome=None, *, repo=None, homepage=None, lic=None,
              stelle=None, tag=None, data=None, pacchetti=(), testo="", metadati=None):
    repo = repo_github(repo) or repo_github(homepage)
    return {
        "fonte": fonte,
        "id_fonte": str(id_fonte),
        "repo": repo,
        "homepage": url_web(homepage),
        "nome": nome or (repo.rsplit("/", 1)[-1] if repo else str(id_fonte)),
        "licenza": licenza(lic),
        "stelle": stelle if type(stelle) is int and stelle >= 0 else None,
        "ultima_release": {"tag": tag, "data": data} if tag else None,
        "pacchetti": list(pacchetti),
        "testo_fonte": testo if metadati in {"CC0-1.0", "MIT", "BSD-2-Clause"} else "",
        "licenza_metadati": metadati,
    }


def pacchetto(sistema, canale, url, sha=None, arch=None, scope=None):
    if url_web(url):
        return {"sistema": sistema, "canale": canale, "url": url,
                "sha256": canali_terzi.clean_sha(sha), "arch": arch, "scope": scope}


def pacchetti_validi(righe):
    return [riga for riga in righe if riga]


class SenzaRedirect(HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


def scarica(url, limite, headers):
    apri = build_opener(SenzaRedirect()).open if url in (GITTREND_ROBOTS, GITTREND_ELENCO) else urlopen
    with apri(Request(url, headers=headers), timeout=45) as risposta:
        corpo = risposta.read(limite + 1)
        if len(corpo) > limite:
            raise ValueError("risposta oltre il limite")
        return corpo


class Cache:
    """Una risposta completa per file, riprendibile anche dopo un arresto forzato."""

    def __init__(self, radice, user_agent, fetch=scarica):
        self.radice = radice
        radice.mkdir(parents=True, exist_ok=True)
        self.user_agent = user_agent
        self.fetch = fetch
        self.richieste = self.riusi = self.assenti = 0

    def bytes(self, url, limite=32 * 1024**2, *, prepara=None):
        percorso = self.radice / hashlib.sha256(url.encode()).hexdigest()
        if percorso.is_file():
            self.riusi += 1
            return percorso.read_bytes()
        if self.fetch is scarica:
            time.sleep(6.1 if url.startswith(SEARCH) else 0.3)
        headers = {"User-Agent": self.user_agent, "Accept-Language": "en"}
        if url.startswith(SNAP):
            headers["Snap-Device-Series"] = "16"
        self.richieste += 1
        corpo = self.fetch(url, limite, headers)
        if prepara is not None:
            corpo = prepara(corpo)
        with NamedTemporaryFile(dir=self.radice, prefix=".risposta-", delete=False) as file:
            temporaneo = Path(file.name)
            try:
                file.write(corpo)
                file.close()
                temporaneo.replace(percorso)
            finally:
                temporaneo.unlink(missing_ok=True)
        return corpo

    def testo(self, url):
        return self.bytes(url).decode("utf-8", "replace")

    def opzionale(self, leggi, url):
        try:
            return leggi(url)
        except HTTPError as errore:
            if errore.code != 404:
                raise
            self.assenti += 1
            return None

    def json(self, url, limite=32 * 1024**2, prepara=None):
        try:
            return json.loads(self.bytes(url, limite, prepara=prepara).decode("utf-8", "replace"))
        except json.JSONDecodeError:
            self.scarta(url)
            raise

    def scarta(self, url):
        (self.radice / hashlib.sha256(url.encode()).hexdigest()).unlink(missing_ok=True)


class FonteAssente(ValueError):
    """Una fonte opzionale non pubblica l'indice richiesto."""


def pagine(cache, url, limite, limite_byte=32 * 1024**2, prepara=None):
    for numero in range(1, limite + 1 if limite else 10001):
        try:
            righe = cache.json(f"{url}{'&' if '?' in url else '?'}per_page=100&page={numero}", limite_byte, prepara)
        except HTTPError as errore:
            # packages.ecosyste.ms rifiuta le pagine oltre la 100: si legge il resto dall'altro capo.
            if errore.code == 400 and numero == 101:
                return
            raise
        if not isinstance(righe, list):
            raise ValueError("elenco API atteso")
        yield from righe
        if len(righe) < 100:
            return
    if not limite:
        raise ValueError("limite di paginazione raggiunto")


def da_repo(fonte, r):
    dati = r.get("repository") or r
    repo = repo_github(dati.get("html_url") or r.get("url"))
    if repo and not dati.get("archived"):
        lic = dati.get("license")
        if isinstance(lic, dict):
            lic = lic.get("spdx_id")
        return candidato(fonte, dati.get("full_name") or repo, dati.get("name"),
                         repo=repo, homepage=dati.get("homepage"), lic=lic,
                         stelle=dati.get("stargazers_count"),
                         metadati="CC-BY-SA-4.0" if fonte.startswith("ecosyste-") else None)


def ecos_repos(cache, fonte, limite, _oggi):
    url = ECOS.format("repos") + "hosts/GitHub/repositories?sort=stargazers_count&order=desc"
    for riga in pagine(cache, url, limite or 100):
        if app := da_repo(fonte, riga):
            yield app


def ecos_awesome(cache, fonte, limite, _oggi):
    """I progetti delle liste awesome di app desktop che ecosyste.ms collega a un repository GitHub."""
    base = ECOS.format("awesome") + "lists/"
    trovate = 0
    for nome in LISTE_AWESOME:
        url = f"{base}{quote(nome, safe='')}/projects"
        try:
            righe = list(pagine(cache, url, limite))
        except HTTPError as errore:
            if errore.code != 404:
                raise
            cache.assenti += 1
            continue
        trovate += 1
        for riga in righe:
            if riga.get("repository") and (app := da_repo(fonte, riga["repository"])):
                yield app
    if not trovate:
        raise FonteAssente("nessuna lista awesome esposta da awesome.ecosyste.ms")


def registro_packages(cache, ecosistema):
    """Il registro piu recente di un ecosistema (nixpkgs ha un registro per ogni canale)."""
    base = ECOS.format("packages")
    registri = []
    for numero in range(1, 6):
        pagina = cache.json(f"{base}registries?per_page=100&page={numero}")
        registri.extend(r for r in pagina if r.get("ecosystem") == ecosistema)
        if len(pagina) < 100:
            break
    if not registri:
        return None
    return max(registri, key=lambda r: (r["name"].endswith("-unstable"), r.get("packages_count") or 0))["name"]


def campi_pacchetti(corpo):
    """Tiene i campi usati: una pagina di nixpkgs puo superare 60 MB per i metadati delle estensioni."""
    righe = json.loads(corpo)
    if not isinstance(righe, list):
        return corpo
    tenuti = ("name", "homepage", "repository_url", "license_expression", "latest_release_number",
              "latest_release_published_at")
    ridotte = [{**{k: r.get(k) for k in tenuti}, "metadata": {"title": (r.get("metadata") or {}).get("title")},
                "repo_metadata": {k: (r.get("repo_metadata") or {}).get(k) for k in ("html_url", "stargazers_count")}}
               for r in righe]
    return json.dumps(ridotte, ensure_ascii=False).encode()


def ecos_packages(cache, fonte, limite, _oggi):
    base = ECOS.format("packages")
    nome = registro_packages(cache, fonte.removeprefix("ecosyste-"))
    if not nome:
        raise FonteAssente("registro non esposto da packages.ecosyste.ms")
    elenco = f"{base}registries/{quote(nome, safe='')}/packages?sort=created_at"
    visti = set()
    # L'API arriva a 10.000 righe per ordinamento: i due versi coprono i registri fino a 20.000 pacchetti.
    for r in (riga for verso in ("asc", "desc") for riga in pagine(cache, f"{elenco}&order={verso}", limite, 160 * 1024**2, campi_pacchetti)):
        if r["name"] in visti:
            continue
        visti.add(r["name"])
        # Gli attributi annidati di nixpkgs (python3Packages.x, emacsPackages.y) sono librerie.
        if "." in r["name"] and fonte == "ecosyste-nixpkgs":
            continue
        repo = r.get("repo_metadata") or {}
        yield candidato(fonte, r["name"], (r.get("metadata") or {}).get("title") or r["name"],
                         repo=r.get("repository_url") or repo.get("html_url"), homepage=r.get("homepage"),
                         lic=r.get("license_expression"), stelle=repo.get("stargazers_count"),
                         tag=r.get("latest_release_number"), data=r.get("latest_release_published_at"),
                         metadati="CC-BY-SA-4.0")


def homebrew(cache, fonte, limite, _oggi):
    righe = cache.json(studio.URL_CASK)
    for r in righe[:limite * 10 if limite else None]:
        file = canali_terzi.homebrew_files({**r, "variations": {}})
        # Una variazione eredita l'URL o l'hash del cask quando ne cambia solo uno.
        for chiave, variante in (r.get("variations") or {}).items():
            f = {**r, **variante, "variations": {}}
            for p in canali_terzi.homebrew_files(f):
                p["arch"] = "arm64" if chiave.startswith("arm64_") else "x64"
                file.append(p)
        yield candidato(fonte, r["token"], (r.get("name") or [r["token"]])[0],
                         repo=r.get("url"), homepage=r.get("homepage"), tag=r.get("version"),
                         pacchetti=pacchetti_validi(pacchetto("macos", fonte, p["url"], p["sha256"],
                                                             p.get("arch")) for p in file),
                         testo=r.get("desc") or "", metadati="BSD-2-Clause")


def flathub(cache, fonte, limite, _oggi):
    ids = cache.json(studio.URL_FLATHUB)
    for id_ in ids[:limite * 10 if limite else None]:
        r = cache.opzionale(cache.json, f"{studio.URL_FLATHUB}/{quote(id_, safe='')}") or {}
        if r.get("is_eol"):
            continue
        urls = r.get("urls") or {}
        release = next((v for v in r.get("releases", []) if v.get("type") in (None, "stable")), {})
        timestamp = release.get("timestamp")
        data = datetime.fromtimestamp(int(timestamp), timezone.utc).date().isoformat() if timestamp else None
        ref = (r.get("bundle") or {}).get("value", "").split("/")
        arch = {"x86_64": "x64", "aarch64": "arm64"}.get(ref[2], ref[2]) if len(ref) == 4 else None
        p = pacchetto("linux", fonte, f"https://dl.flathub.org/repo/appstream/{quote(id_, safe='')}.flatpakref",
                      arch=arch, scope="user")
        metadati = r.get("metadata_license")
        yield candidato(fonte, id_, r.get("name"), repo=urls.get("vcs_browser"), homepage=urls.get("homepage"),
                         lic=r.get("project_license"), tag=release.get("version"), data=data, pacchetti=[p],
                         testo=r.get("summary") or "", metadati=metadati)


def campo_manifest(testo, campo):
    m = re.search(rf"^{campo}: *([^\r\n]+)", testo, re.M)
    valore = m[1].strip().strip("\x22\x27") if m else ""
    return valore if valore and valore[0] not in "|>" else None


def winget(cache, fonte, limite, _oggi):
    indice = cache.radice / "winget-index.db"
    if not indice.is_file():
        with zipfile.ZipFile(io.BytesIO(cache.bytes(studio.URL_WINGET, 64 * 1024**2))) as msix:
            info = msix.getinfo("Public/index.db")
            if info.file_size > 160 * 1024**2:
                raise ValueError("indice winget oltre il limite")
            tmp = indice.with_suffix(".part")
            tmp.write_bytes(msix.read(info))
            tmp.replace(indice)
    righe = studio.indice_winget(indice)
    for id_, nome, versione, cartella in righe[:limite * 10 if limite else None]:
        base = f"{studio.RAW_WINGET}{quote(cartella)}/{quote(id_, safe='')}"
        manifest = cache.opzionale(cache.testo, base + ".installer.yaml")
        versione_manifest = cache.opzionale(cache.testo, base + ".yaml") or ""
        if manifest is None:
            # I manifest singleton contengono i metadati insieme agli installer.
            manifest = locale = versione_manifest
        else:
            lingua = campo_manifest(versione_manifest, "DefaultLocale") or "en-US"
            locale = cache.opzionale(cache.testo, f"{base}.locale.{quote(lingua, safe='')}.yaml") or ""
        file = canali_terzi.winget_installers(manifest)
        homepage = campo_manifest(locale, "PackageUrl")
        repo = repo_github(homepage) or next((p["url"] for p in file if repo_github(p["url"])), None)
        yield candidato(fonte, id_, nome, repo=repo, homepage=homepage, lic=campo_manifest(locale, "License"),
                         tag=versione, data=campo_manifest(manifest, "ReleaseDate"),
                         pacchetti=pacchetti_validi(pacchetto("windows", fonte, p["url"], p.get("sha256"),
                                                             p.get("arch"), p.get("scope")) for p in file),
                         testo=campo_manifest(locale, "ShortDescription") or "", metadati="MIT")


def snap(cache, fonte, limite, _oggi):
    nomi = {}
    for categoria in cache.json(SNAP + "categories")["categories"]:
        for r in cache.json(SNAP + "find?" + urlencode({"category": categoria["name"]}))["results"]:
            nomi[r["name"]] = r["snap-id"]
    # L'indice ecosyste.ms completa la ricerca per categorie quando disponibile.
    for nome in list(nomi)[:limite * 10 if limite else None]:
        url = f"{SNAP}info/{quote(nome, safe='')}?fields=title,license,website,download,version"
        dati = cache.opzionale(cache.json, url) or {}
        info = dati.get("snap", {})
        stabili = [r for r in dati.get("channel-map", []) if r["channel"]["risk"] == "stable"
                   and r["channel"]["track"] == (dati.get("default-track") or "latest")]
        release = max(stabili, key=lambda r: r["channel"].get("released-at") or "", default={})
        yield candidato(fonte, nomi[nome], info.get("title") or nome, homepage=info.get("website"),
                         lic=info.get("license"), tag=release.get("version"),
                         data=release.get("channel", {}).get("released-at"),
                         pacchetti=pacchetti_validi(
                             pacchetto("linux", fonte, (r.get("download") or {}).get("url"),
                                       arch={"amd64": "x64"}.get(r["channel"]["architecture"], r["channel"]["architecture"]))
                             for r in stabili))


def github_search(cache, fonte, limite, oggi):
    try:
        dal = oggi.replace(year=oggi.year - 2)
    except ValueError:  # 29 febbraio
        dal = oggi.replace(year=oggi.year - 2, day=28)
    pagine_lette = 0

    def cerca(inizio, fine):
        nonlocal pagine_lette
        query = {"q": f"stars:>1000 pushed:>={dal} archived:false created:{inizio}..{fine}",
                 "per_page": 100, "sort": "stars", "order": "desc"}
        url = SEARCH + urlencode(query)
        prima = cache.json(url)
        if prima.get("incomplete_results"):
            cache.scarta(url)
            raise ValueError("ricerca GitHub incompleta")
        if prima["total_count"] > 1000 and not limite:
            if inizio == fine:
                raise ValueError("oltre mille risultati GitHub nello stesso giorno")
            mezzo = inizio + (fine - inizio) // 2
            yield from cerca(mezzo + timedelta(days=1), fine)
            yield from cerca(inizio, mezzo)
            return
        for n in range(1, (min(prima["total_count"], 1000) + 99) // 100 + 1):
            if limite and pagine_lette >= limite:
                return
            pagina = prima if n == 1 else cache.json(f"{url}&page={n}")
            if pagina.get("incomplete_results"):
                cache.scarta(f"{url}&page={n}")
                raise ValueError("ricerca GitHub incompleta")
            pagine_lette += 1
            for r in pagina["items"]:
                if app := da_repo(fonte, r):
                    yield app

    yield from cerca(date(2007, 1, 1), oggi)


def github_trending(cache, fonte, _limite, _oggi, interpreta):
    for lingua in ("", *LINGUE):
        for periodo in ("daily", "weekly", "monthly"):
            url = f"{GITHUB_TRENDING}{quote(lingua, safe='')}?since={periodo}"
            for repo, stelle in interpreta(cache.testo(url)):
                yield candidato(fonte, repo, repo=f"https://github.com/{repo}", stelle=stelle)


def repo_unici(nomi):
    visti = set()
    for nome in nomi:
        if repo := repo_github(f"https://github.com/{nome}"):
            if repo.lower() not in visti:
                visti.add(repo.lower())
                yield repo.removeprefix("https://github.com/")


def da_gittrend(corpo):
    sezioni = re.split(r"^##[ \t]+", corpo.decode("utf-8", "replace"), flags=re.M)
    for sezione in sezioni[1:]:
        if re.match(r"Top trending repositories \(as of \d{4}-\d{2}-\d{2}\)[ \t]*\r?\n", sezione):
            nomi = re.findall(r"^- \[[^\]\r\n]+\]\(https://gittrend\.io/repo/"
                              r"([A-Za-z0-9][A-Za-z0-9-]*/[A-Za-z0-9_.-]+)\)", sezione, re.M)
            primi = list(repo_unici(nomi))[:10]
            if primi:
                return "\n".join(primi).encode("ascii")
            break
    raise ValueError("Top GitTrend assente o illeggibile")


def gittrend(cache, fonte, _limite, _oggi, interpreta):
    try:
        robots = RobotFileParser()
        robots.parse(cache.testo(GITTREND_ROBOTS).splitlines())
        if not robots.can_fetch(cache.user_agent, GITTREND_ELENCO):
            raise ValueError("llms.txt non consentito da robots.txt")
        nomi = cache.bytes(GITTREND_ELENCO, 1024**2, prepara=da_gittrend).decode("ascii").splitlines()
    except (OSError, ValueError) as errore:
        motivo = f"HTTP {errore.code}" if isinstance(errore, HTTPError) else str(errore)
        print(f"{fonte}: ripiego su GitHub Trending giornaliero ({motivo})", file=sys.stderr)
        pagina = cache.testo(GITHUB_TRENDING + "?since=daily")
        nomi = list(repo_unici(repo for repo, _ in interpreta(pagina)))[:10]
        if not nomi:
            raise ValueError("pagina GitHub Trending giornaliera senza repository")
    for nome in nomi:
        yield candidato(fonte, nome, repo=f"https://github.com/{nome}")


def openalternative(cache, fonte, limite, _oggi):
    base = "https://openalternative.co/"
    elenco = ElementTree.fromstring(cache.testo(base + "sitemap/tools.xml"))
    pagine_tools = [loc.text for loc in elenco.findall(".//{*}loc")
                    if loc.text and re.fullmatch(r"https://openalternative\.co/[A-Za-z0-9-]+", loc.text)]
    for url in pagine_tools[:limite * 10 if limite else None]:
        testo = cache.opzionale(cache.testo, url) or ""
        # Il campo Repository della scheda, senza link di navigazione e annunci.
        m = re.search(r">Repository</span></p><hr[^>]*><a href=\"([^\"]+)\"", testo)
        if m and (repo := repo_github(html.unescape(m[1]))):
            yield candidato(fonte, url, repo=repo)


def telegram(cache, fonte, limite, _oggi, interpreta):
    canale = next(c for c in TELEGRAM if fonte == "telegram-" + c.lower())
    base = f"https://t.me/s/{canale}"
    url = base
    letti = set()
    for _ in range(limite or 10000):
        testo = cache.testo(url)
        if "tgme_widget_message" not in testo:
            raise ValueError("nessun messaggio pubblico Telegram nella pagina")
        for repo in interpreta(testo):
            yield candidato(fonte, repo, repo=f"https://github.com/{repo}")
        prima = re.search(r'href="[^"]*\?before=(\d+)"', testo)
        if not prima or prima[1] in letti:
            return
        letti.add(prima[1])
        url = f"{base}?before={prima[1]}"
    if not limite:
        raise ValueError("limite di paginazione Telegram raggiunto")


def chiavi(repo, homepage):
    if r := repo_github(repo):
        yield ("repo", r.lower())
    if u := url_web(homepage):
        if r := repo_github(u):
            yield ("repo", r.lower())
        else:
            p = urlsplit(u)
            host = p.netloc.lower().removeprefix("www.")
            # Siti di negozi e forge non identificano un'app con il solo dominio.
            if p.path.rstrip("/") or host not in {"github.com", "gitlab.com", "snapcraft.io", "flathub.org",
                                                 "apps.apple.com", "microsoft.com", "sourceforge.net", "brew.sh"}:
                yield ("homepage", urlunsplit(("", host, p.path.rstrip("/"), "", "")))


def unisci(righe, catalogo):
    """Unione transitiva via repo/homepage, prima di escludere le schede esistenti."""
    gruppi = []
    indice = {}
    genitori = []

    def radice(i):
        while genitori[i] != i:
            genitori[i] = genitori[genitori[i]]
            i = genitori[i]
        return i

    def aggiungi(keys, riga):
        i = len(gruppi)
        gruppi.append(riga)
        genitori.append(i)
        for k in keys:
            precedente = indice.setdefault(k, i)
            a, b = sorted((radice(i), radice(precedente)))
            genitori[b] = a

    for scheda in catalogo:
        aggiungi([k for url in (scheda.get("repo"), scheda.get("releases"), scheda.get("website"))
                  for k in chiavi(url, url)], None)
    for riga in righe:
        aggiungi([("fonte", riga["fonte"], riga["id_fonte"]), *chiavi(riga["repo"], riga["homepage"])], riga)

    risultati, pacchi = {}, {}
    for i, r in enumerate(gruppi):
        if r is None or gruppi[radice(i)] is None:
            continue
        idx = radice(i)
        if idx not in risultati:
            risultati[idx] = {**r, "pacchetti": []}
            pacchi[idx] = set()
        out = risultati[idx]
        for campo in ("repo", "homepage", "licenza", "stelle", "ultima_release"):
            if out[campo] is None:
                out[campo] = r[campo]
        for p in r["pacchetti"]:
            key = tuple(p.items())
            if key not in pacchi[idx]:
                out["pacchetti"].append(p)
                pacchi[idx].add(key)
    return list(risultati.values())


def giro(cache, cartella, catalogo, oggi, limite, sorgenti, *, salva_parziale=False):
    righe, esito = [], {}
    for fonte, leggi in sorgenti.items():
        inizio, assenti = len(righe), cache.assenti
        try:
            righe.extend(leggi(cache, fonte, limite, oggi))
        except FonteAssente as errore:
            esito[fonte] = {"indisponibile": str(errore)}
        except (OSError, ValueError, KeyError, TypeError, AttributeError, OverflowError, zipfile.BadZipFile,
                ElementTree.ParseError) as errore:
            esito[fonte] = {"errore": f"HTTP {errore.code}" if isinstance(errore, HTTPError) else str(errore)}
        esito.setdefault(fonte, {})["letti"] = len(righe) - inizio
        if cache.assenti > assenti:
            esito[fonte]["dettagli_404"] = cache.assenti - assenti
        print(f"{fonte}: {esito[fonte]}", flush=True)
    if not salva_parziale and any("errore" in risultato for risultato in esito.values()):
        return esito
    cartella.mkdir(parents=True, exist_ok=True)
    per_fonte = {fonte: [] for fonte in sorgenti}
    for riga in unisci(righe, catalogo):
        per_fonte[riga["fonte"]].append(json.dumps(riga, ensure_ascii=False))
    for fonte, righe_json in per_fonte.items():
        esito[fonte]["scritti"] = len(righe_json)
        write_atomic(cartella / f"{fonte}.jsonl", "".join(r + "\n" for r in righe_json))
    return esito
