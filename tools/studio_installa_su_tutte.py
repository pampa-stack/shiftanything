#!/usr/bin/env python3
"""Studio a numeri: quante app oggi senza pacchetto dell'autore sbloccherebbero Homebrew cask, Flathub e winget (#208, 9 dic 2026).

Nessun codice di prodotto: misura e scrive `docs/proposte/installa-su-tutte.md` (e `.json`, i dati). Parte dalle app che lo
standard (`docs/verification/standard-installabile/esiti.json`) ferma con «nessun pacchetto per questo sistema e chip» e le
cerca in tre fonti pubbliche:
- Homebrew cask: l'API `formulae.brew.sh/api/cask.json` (url e sha256 per cask; Mac);
- Flathub: l'API `flathub.org/api/v2/appstream` (elenco delle app e, per le candidate, l'indirizzo del progetto; Linux);
- winget: l'indice pubblico `cdn.winget.microsoft.com/cache/source.msix` (nomi e versioni) e, per le candidate, il file
  `*.installer.yaml` di `microsoft/winget-pkgs` letto dalla pagina grezza (url, `InstallerSha256`, tipo; Windows x64).
Misura anche, senza rete, quante app passano già lo standard con un formato che il launcher non installa ancora (pkg, tar Mac,
deb/rpm, msix) leggendo `esiti.json`.

    python3 tools/studio_installa_su_tutte.py --cache CARTELLA [--out docs/proposte/installa-su-tutte.md] [--max-richieste 1500]

Come si decide. «Certo» guarda l'indirizzo del FILE (mai la homepage): una fonte copre un'app quando il file del suo pacchetto sta
- dentro `github.com/<autore>/<repo>` della scheda (host github.com e i primi due segmenti del percorso), oppure
- sul sito dell'autore dichiarato nella scheda (`website`): lo stesso host o un suo sottodominio, E con lo stesso nome (un dominio da
  solo non basta: apache.org, frappe.io, grafana.com hanno molti prodotti). Mai un dominio accorciato: `mio.gitlab.io` e `altro.gitlab.io`
  sono due autori, e github.io, gitlab.io, sourceforge.net, pages.dev e simili non valgono come sito dell'autore.
Lo stesso nome senza un file dell'autore è «per nome»: da confermare a mano, non si conta.
L'app **passa lo standard** su una fonte (stelle e release fresca sono già verificate dallo standard) se la copertura è certa e il pacchetto
è per il sistema giusto (Mac: non «solo Intel», letto come parole intere; winget: solo l'installer x64 o neutro, mai arm64) e ha un SHA-256
di file pubblicato dalla fonte. Il formato è un'altra domanda: «installabile oggi» = passa e il formato è uno che il launcher installa
(Mac dmg/zip, Windows exe NSIS/Inno e zip). Flathub non ha l'hash di un file (l'installazione è un commit OSTree firmato): lì si conta
solo la copertura, certa se l'id è verificato da Flathub E l'indirizzo letto nella sua scheda è nel repository (o sul sito dell'autore);
l'id `io.github.<autore>.<repo>` da solo non basta. Una richiesta che fallisce (429, rete, tetto `--max-richieste`) non abbassa un numero
in silenzio: la riga è «non misurata» e il totale delle non misurate è nel rapporto. Gli indirizzi dei pacchetti restano dei loro editori:
qui si legge e non si scarica nessun pacchetto.
"""

import argparse
import json
import re
import shutil
import sqlite3
import sys
import tempfile
import time
import zipfile
from datetime import datetime, timezone
from http.client import HTTPException
from io import BytesIO
from pathlib import Path
from urllib.error import HTTPError
from urllib.parse import quote
from urllib.request import Request, urlopen

sys.path.insert(0, str(Path(__file__).resolve().parent))
import standard_installabile as standard

ROOT = Path(__file__).resolve().parents[1]
CARDS = ROOT / "crates" / "core" / "curated.json"
ESITI = ROOT / "docs" / "verification" / "standard-installabile" / "esiti.json"
USCITA = ROOT / "docs" / "proposte" / "installa-su-tutte.md"
USER_AGENT = "ShiftAnything-studio/1.0 (+https://github.com/pampa-stack/shiftanything)"
BLOCCO = "nessun pacchetto per questo sistema e chip"
SISTEMI = ("macos/arm64", "linux/x64", "windows/x64")
NOMI = {"macos/arm64": "Mac arm64", "linux/x64": "Linux x64", "windows/x64": "Windows x64"}
URL_CASK = "https://formulae.brew.sh/api/cask.json"
URL_FLATHUB = "https://flathub.org/api/v2/appstream"
URL_WINGET = "https://cdn.winget.microsoft.com/cache/source.msix"
RAW_WINGET = "https://raw.githubusercontent.com/microsoft/winget-pkgs/master/"
SHA = re.compile(r"[0-9a-f]{64}")
NOME_CACHE = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]{0,254}")
GITHUB = re.compile(r"github\.com/([A-Za-z0-9][\w.-]*)/([A-Za-z0-9_][\w.-]*)", re.I)
# Quello che il launcher installa già senza niente scritto per l'app (`PROVEN_KINDS` di controllo_automatico.py).
FORMATI_INSTALLATI = {"macos/arm64": (".dmg", ".zip"), "linux/x64": (".appimage", ".tar.gz", ".tgz", ".zip", ".deb"),
                      "windows/x64": (".exe", ".zip")}


def percorso_cache(cache, nome):
    parti = nome.split("/")
    if not all(NOME_CACHE.fullmatch(parte) for parte in parti) or cache.is_symlink():
        raise ValueError(f"percorso cache non valido: {nome}")
    percorso = cache
    for parte in parti:
        percorso /= parte
        if percorso.is_symlink():
            raise ValueError(f"link simbolico nella cache: {percorso}")
    if not percorso.resolve().is_relative_to(cache.resolve()):
        raise ValueError(f"percorso fuori dalla cache: {percorso}")
    return percorso


def salva_cache(cache, nome, sorgente):
    percorso = percorso_cache(cache, nome)
    percorso.parent.mkdir(parents=True, exist_ok=True)
    file = tempfile.NamedTemporaryFile(dir=percorso.parent, delete=False)
    temporaneo = Path(file.name)
    try:
        with file:
            shutil.copyfileobj(sorgente, file)
        temporaneo.replace(percorso_cache(cache, nome))
    finally:
        temporaneo.unlink(missing_ok=True)
    return percorso


def estrai_indice_winget(cache, msix, nome):
    with zipfile.ZipFile(percorso_cache(cache, msix)) as archivio, archivio.open("Public/index.db") as indice:
        return salva_cache(cache, nome, indice)


def scarica(url, destinazione, giorni=3):
    """Un file in cache, riletto dopo `giorni`. Una richiesta gentile per volta."""
    cache, nome = destinazione.parent, destinazione.name
    destinazione = percorso_cache(cache, nome)
    if destinazione.is_file() and time.time() - destinazione.stat().st_mtime < giorni * 86400:
        return destinazione.read_bytes()
    time.sleep(0.3)
    with urlopen(Request(url, headers={"User-Agent": USER_AGENT}), timeout=120) as risposta:
        corpo = risposta.read(400 * 1024 * 1024)
    salva_cache(cache, nome, BytesIO(corpo))
    return corpo


class Rete:
    """Le richieste di Flathub e winget: in cache, con un tetto, e un 429 si aspetta una volta. Una richiesta che non riesce torna NON_LETTO
    (mai None: None vuol dire «non c'è», 404), così un fallimento non abbassa un numero in silenzio."""

    def __init__(self, cache, tetto, pausa=0.3):
        self.cache, self.tetto, self.pausa, self.fatte, self.fallite = cache, tetto, pausa, 0, 0

    @staticmethod
    def json(grezzo):
        try:
            return json.loads(grezzo)
        except ValueError:
            return NON_LETTO

    def leggi(self, url, nome_file, giorni=7, dati=None, *, headers=None):
        # Gli identificatori delle fonti esterne possono scegliere un nome semplice, mai un percorso.
        try:
            if "/" in nome_file:
                raise ValueError("nome cache composto")
            percorso = percorso_cache(self.cache, nome_file)
        except (OSError, ValueError):
            self.fallite += 1
            return NON_LETTO
        if percorso.is_file() and time.time() - percorso.stat().st_mtime < giorni * 86400:
            return percorso.read_bytes()
        if self.fatte >= self.tetto:
            self.fallite += 1
            return NON_LETTO
        self.fatte += 1
        for tentativo in (0, 1):
            time.sleep(self.pausa)
            intestazioni = {"User-Agent": USER_AGENT, **({"Content-Type": "application/json"} if dati else {}), **(headers or {})}
            try:
                with urlopen(Request(url, data=dati, headers=intestazioni), timeout=60) as risposta:
                    corpo = risposta.read(4 * 1024 * 1024)
                salva_cache(self.cache, nome_file, BytesIO(corpo))
                return corpo
            except HTTPError as errore:
                if errore.code == 404:
                    return None
                if errore.code in (429, 503) and tentativo == 0:
                    attesa = errore.headers.get("Retry-After", "5") if errore.headers else "5"
                    time.sleep(min(int(attesa) if attesa.isdigit() else 5, 30))
                    continue
                break
            except (OSError, HTTPException, ValueError):
                break
        self.fallite += 1
        return NON_LETTO


def squash(testo):
    return re.sub(r"[^a-z0-9]", "", str(testo).lower())


def repo_di(scheda):
    trovato = GITHUB.search(scheda.get("repo", ""))
    return (trovato.group(1).lower(), trovato.group(2).lower().removesuffix(".git")) if trovato else None


def nomi_di(scheda):
    return {n for n in (squash(scheda.get("id", "")), squash(scheda.get("name", "")), squash((repo_di(scheda) or ("", ""))[1])) if len(n) >= 3}


SITI_GENERICI = {"github.com", "gitlab.com", "codeberg.org", "sourceforge.net", "bitbucket.org", "githubusercontent.com", "github.io",
                 "apps.apple.com", "microsoft.com", "play.google.com", "flathub.org", "brew.sh", "gitlab.io", "pages.dev", "netlify.app",
                 "vercel.app", "web.app", "herokuapp.com", "workers.dev"}
NON_LETTO = object()  # una richiesta fallita (429, rete, tetto): non è «assente», e il numero non si abbassa in silenzio


def host_di(url):
    trovato = re.match(r"https?://([^/:?#]+)", str(url or "").strip(), re.I)
    return trovato.group(1).lower().removeprefix("www.") if trovato else ""


def sito_sul_dominio_dell_autore(scheda, url_del_file):
    """True se il FILE sta sul sito dichiarato nella scheda (`website`): lo stesso host o un suo sottodominio (`cdn.openttd.org` per
    `openttd.org`). Mai un dominio accorciato: `mio.gitlab.io` e `altro.gitlab.io` sono due autori, e un sito su una piattaforma
    condivisa (github.io, gitlab.io, sourceforge.net, pages.dev...) non vale come dominio dell'autore se non è esattamente quell'host."""
    sito, file = host_di(scheda.get("website")), host_di(url_del_file)
    if not sito or not file or sito in SITI_GENERICI or sito.count(".") < 1:
        return False
    return file == sito or file.endswith("." + sito)


def url_nel_repo(url, repo):
    """True se l'indirizzo è DENTRO github.com/<proprietario>/<repo> della scheda: host github.com e i primi due segmenti del percorso."""
    trovato = re.match(r"https?://(?:www\.)?github\.com/([^/?#]+)/([^/?#]+)", str(url or "").strip(), re.I)
    return bool(trovato) and bool(repo) and trovato.group(1).lower() == repo[0] and trovato.group(2).lower().removesuffix(".git") == repo[1]


def file_dell_autore(scheda, url_del_file, stesso_nome):
    """La definizione di «certo»: l'indirizzo DEL FILE è nel repository della scheda, oppure sta sul sito dell'autore E il nome è lo stesso
    (un dominio da solo non basta: apache.org, frappe.io, grafana.com hanno molti prodotti). La homepage non conta."""
    return url_nel_repo(url_del_file, repo_di(scheda)) or (stesso_nome and sito_sul_dominio_dell_autore(scheda, url_del_file))


def bloccate(esiti):
    return {s: sorted(i for i, r in esiti["systems"][s].items() if not r["passes"] and r["why"] == BLOCCO) for s in SISTEMI}


# ---- Homebrew cask (Mac) --------------------------------------------------------------------------------------------
INTEL = re.compile(r"(?<![a-z0-9])(?:x86[-_]64|x64|amd64|intel)(?![a-z0-9])")
BRACCIO = re.compile(r"(?<![a-z0-9])(?:arm64|aarch64|arm|apple[-_ ]?silicon|universal2?)(?![a-z0-9])")


def solo_intel(url):
    """Il file è solo per Intel: un'indicazione Intel e nessuna di Apple Silicon nel NOME DEL FILE, come parole intere."""
    nome_file = str(url or "").lower().split("?")[0].split("#")[0].rstrip("/").rsplit("/", 1)[-1]  # solo il nome del file: `github.com/arm/tool/...` non è Apple Silicon
    return bool(INTEL.search(nome_file)) and not BRACCIO.search(nome_file)


def valuta_cask(scheda, cask, stesso_nome):
    url, sha = cask.get("url") or "", cask.get("sha256") or ""
    livello = "certo" if file_dell_autore(scheda, url, stesso_nome) else "per nome"
    difetto = ("deprecato" if cask.get("deprecated") else "disabilitato" if cask.get("disabled") else
               "senza sha256 (no_check)" if not SHA.fullmatch(sha) else "solo Intel" if solo_intel(url) else
               "non https" if not url.startswith("https://") else "")
    suffisso = standard.suffix_of(url.split("?")[0].rsplit("/", 1)[-1], "macos/arm64") or "(altro)"
    passa = livello == "certo" and not difetto
    return {"token": cask["token"], "versione": cask.get("version"), "livello": livello, "url": url,
            "sha256": sha if SHA.fullmatch(sha) else None, "formato": suffisso, "passa": passa, "difetto": difetto,
            "installabile_oggi": passa and suffisso in FORMATI_INSTALLATI["macos/arm64"]}


def cerca_cask(schede, casks):
    per_nome: dict[str, list[dict]] = {}
    for cask in casks:
        for nome in {squash(cask["token"]), *(squash(n) for n in cask.get("name") or [])}:
            per_nome.setdefault(nome, []).append(cask)
    risultati = {}
    for scheda in schede:
        repo, nomi = repo_di(scheda), nomi_di(scheda)
        candidati = {c["token"]: c for c in per_nome_unici(nomi, per_nome)}
        for cask in casks:  # un cask il cui file (o la cui pagina) cita il repository è un candidato, anche con un altro nome
            if repo and (url_nel_repo(cask.get("url"), repo) or url_nel_repo(cask.get("homepage"), repo)):
                candidati[cask["token"]] = cask
        valutati = [valuta_cask(scheda, c, bool({squash(c["token"]), *(squash(n) for n in c.get("name") or [])} & nomi)) for c in candidati.values()]
        if valutati:
            # Il migliore tra tutti i cask dello stesso programma, non il primo dell'elenco: `foo` deprecato non nasconde `foo-bin` valido.
            risultati[scheda["id"]] = max(valutati, key=lambda v: (v["livello"] == "certo", v["passa"], v["installabile_oggi"], not v["difetto"]))
    return risultati


def per_nome_unici(nomi, per_nome):
    visti, fuori = set(), []
    for nome in nomi:
        for cask in per_nome.get(nome, []):
            if cask["token"] not in visti:
                visti.add(cask["token"])
                fuori.append(cask)
    return fuori


def chiudi_riga(migliore, incerto, segnaposto):
    """La riga di un'app dopo aver guardato tutti i candidati. Se una richiesta non è riuscita (429, tetto, rete) e la migliore trovata non è
    «certo», la riga è «non misurata»: un candidato che non ha risposto potrebbe essere quello giusto, e un omonimo che ha risposto non lo
    sostituisce. Una «certo» trovata resta, anche con altre richieste fallite."""
    if migliore and migliore.get("livello") == "certo":
        return migliore
    if incerto:
        return {**(migliore or {}), **{k: v for k, v in segnaposto.items() if k not in (migliore or {})}, "livello": "non misurato",
                "non_misurato": True, "passa": False, "installabile_oggi": False}
    return migliore


# ---- Flathub (Linux) ------------------------------------------------------------------------------------------------
def cerca_flathub(schede, ids, dettaglio, ricerca=lambda nome: []):  # `ricerca` torna gli id, [] o NON_LETTO
    """`dettaglio(id)` torna la scheda appstream (dict), None (assente) o NON_LETTO; `ricerca(nome)` gli id che la ricerca di Flathub dà.
    «Certo» solo se l'id è verificato da Flathub E l'indirizzo letto nella sua scheda è nel repository della scheda (o sul sito
    dell'autore, con lo stesso nome). L'id `io.github.<proprietario>.<repo>` da solo non basta: va letto. Mai «passa»: non c'è un hash di file."""
    per_ultimo: dict[str, list[str]] = {}
    for app_id in ids:
        per_ultimo.setdefault(squash(app_id.rsplit(".", 1)[-1]), []).append(app_id)
    minuscole = {i.lower(): i for i in ids}
    risultati = {}
    for scheda in schede:
        repo, nomi = repo_di(scheda), nomi_di(scheda)
        candidati = []
        if repo:
            candidati += [minuscole[i] for i in (f"io.github.{repo[0]}.{repo[1]}".lower(), f"com.github.{repo[0]}.{repo[1]}".lower()) if i in minuscole]
        candidati += sorted({i for n in nomi for i in per_ultimo.get(n, [])})[:3]
        migliore, incerto = None, False
        trovati_dalla_ricerca = ricerca(scheda.get("name") or scheda["id"])
        if trovati_dalla_ricerca is NON_LETTO:
            incerto = True  # la ricerca non ha risposto (429, tetto, JSON rotto): non è «nessuna app», è non misurata
            trovati_dalla_ricerca = []
        candidati += list(trovati_dalla_ricerca[:3])
        for app_id in list(dict.fromkeys(candidati))[:5]:
            dati = dettaglio(app_id)
            if dati is NON_LETTO:
                incerto = True
                continue
            if not dati:
                continue
            indirizzi = [v for v in (dati.get("urls") or {}).values() if v]
            stesso_nome = bool({squash(app_id.rsplit(".", 1)[-1]), squash(dati.get("name") or "")} & nomi)
            indirizzo_ok = any(url_nel_repo(u, repo) for u in indirizzi) or (stesso_nome and any(sito_sul_dominio_dell_autore(scheda, u) for u in indirizzi))
            verificata = str((dati.get("metadata") or {}).get("flathub::verification::verified")).lower() == "true"
            if indirizzo_ok and verificata:
                livello = "certo"
            elif indirizzo_ok:
                livello = "indirizzo giusto, id non verificato"
            elif stesso_nome:
                livello = "per nome"
            else:
                continue
            voce = {"flathub_id": app_id, "livello": livello, "passa": False, "verificata": verificata}
            ordine = ("certo", "indirizzo giusto, id non verificato", "per nome")
            if migliore is None or ordine.index(livello) < ordine.index(migliore["livello"]):
                migliore = voce
        risultato = chiudi_riga(migliore, incerto, {"flathub_id": (migliore or {}).get("flathub_id", "?"), "passa": False})
        if risultato:
            risultati[scheda["id"]] = risultato
    return risultati


# ---- winget (Windows) -----------------------------------------------------------------------------------------------
PRE = re.compile(r"(?i)(?<![a-z])(?:alpha|beta|rc|pre|preview|dev|nightly|snapshot|canary)(?![a-z])")  # parole intere: `source` non contiene `rc`


def versione_chiave(versione):
    """Ordine delle versioni: i numeri iniziali (anche con una `v` davanti), poi una versione finale prima di una pre-release
    (`1.2.3` dopo `1.2.3-rc1`), poi il resto. Una versione senza numeri iniziali viene prima di tutte."""
    testo = str(versione).strip()
    numeri = re.match(r"[vV]?(\d+(?:\.\d+)*)(.*)$", testo)
    if not numeri:
        return ((), 0, testo)
    resto = numeri.group(2)
    return (tuple(int(p) for p in numeri.group(1).split(".")), 0 if PRE.search(resto) else 1, resto)


def indice_winget(percorso_db):
    """[(id, nome, versione più alta, cartella nel repo)]: l'indice pubblico di winget."""
    banca = sqlite3.connect(f"file:{percorso_db}?mode=ro", uri=True)
    parti = {r[0]: (r[1], r[2]) for r in banca.execute("select rowid, parent, pathpart from pathparts")}

    def cartella(rowid):
        pezzi = []
        while rowid:
            padre, nome = parti[rowid]
            pezzi.append(nome)
            rowid = padre
        return "/".join(reversed(pezzi))

    migliori: dict[str, tuple] = {}
    for id_, nome, versione, parte in banca.execute(
            "select i.id, n.name, v.version, m.pathpart from manifest m join ids i on i.rowid=m.id "
            "join names n on n.rowid=m.name join versions v on v.rowid=m.version"):
        if id_ not in migliori or versione_chiave(versione) > versione_chiave(migliori[id_][2]):
            migliori[id_] = (id_, nome, versione, parte)
    return [(i, n, v, cartella(p).rsplit("/", 1)[0]) for i, n, v, p in migliori.values()]


def leggi_installer(testo):
    """[{architettura, tipo, url, sha256}] da un `*.installer.yaml`."""
    try:
        import yaml
        documento = yaml.safe_load(testo) or {}
    except Exception:  # noqa: BLE001 - un YAML che non si legge è «non letto», mai un errore dello studio
        return []
    radice_tipo = documento.get("InstallerType")
    return [{"architettura": str(i.get("Architecture", "")).lower(), "tipo": str(i.get("InstallerType") or radice_tipo or "").lower(),
             "url": str(i.get("InstallerUrl", "")), "sha256": str(i.get("InstallerSha256", "")).lower()}
            for i in documento.get("Installers") or []]


TIPI_INSTALLABILI = ("nullsoft", "inno", "exe", "zip", "portable")  # exe NSIS/Inno e zip: quelli che il launcher installa oggi
TIPI_NON_INSTALLABILI = ("msi", "wix", "msix", "appx")


def voce_rango(voce):
    """Quale riga tenere tra più pacchetti dello stesso programma: prima «certo» (un confronto tra booleani, mai tra stringhe), poi
    «passa», poi «installabile oggi»: un wix certo non nasconde un exe NSIS certo, e un omonimo di un mirror non cancella quello dell'autore."""
    return (voce["livello"] == "certo", voce["passa"], voce["installabile_oggi"])


def cerca_winget(schede, indice, installer):
    """`installer(cartella, id)` torna il testo del file installer, None (assente) o NON_LETTO.

    Si guarda solo l'installer x64 o neutro (mai arm64) con un SHA-256 pubblicato, e il suo FILE deve stare nel repository della scheda o
    sul sito dell'autore (con lo stesso nome). Tra più installer si sceglie il migliore: prima quelli dell'autore, poi un exe/zip prima di un msi."""
    per_nome: dict[str, list[tuple]] = {}
    for voce in indice:
        for chiave in {squash(voce[1]), squash(voce[0].rsplit(".", 1)[-1])}:
            per_nome.setdefault(chiave, []).append(voce)
    risultati = {}
    for scheda in schede:
        candidati = sorted({v for n in nomi_di(scheda) for v in per_nome.get(n, [])})[:3]
        migliore, incerto = None, False
        for id_, nome, versione, cartella in candidati:
            testo = installer(cartella, id_)
            if testo is NON_LETTO:
                incerto = True
                continue
            if not testo:
                continue
            x64 = [r for r in leggi_installer(testo) if r["architettura"] in ("x64", "neutral") and SHA.fullmatch(r["sha256"])]
            # stesso_nome è vero per costruzione: i candidati vengono dal nome
            valutati = [{"r": r, "certo": file_dell_autore(scheda, r["url"], True), "ok": r["tipo"] in TIPI_INSTALLABILI} for r in x64]
            valutati.sort(key=lambda v: (v["certo"], v["ok"], v["r"]["tipo"] not in TIPI_NON_INSTALLABILI), reverse=True)
            scelto = valutati[0] if valutati else None
            certo = bool(scelto and scelto["certo"])
            voce = {"winget_id": id_, "versione": versione, "livello": "certo" if certo else "per nome",
                    "tipo": scelto["r"]["tipo"] if scelto else "?", "url": scelto["r"]["url"] if scelto else "",
                    "sha256": scelto["r"]["sha256"] if scelto else None,
                    "passa": certo,  # lo standard: file dell'autore, x64, hash pubblicato; il formato è un'altra domanda
                    "installabile_oggi": certo and scelto["ok"]}
            if migliore is None or voce_rango(voce) > voce_rango(migliore):
                migliore = voce
        risultato = chiudi_riga(migliore, incerto, {"winget_id": candidati[0][0] if candidati else "?", "versione": candidati[0][2] if candidati else "",
                                                    "tipo": "?", "url": "", "sha256": None, "passa": False, "installabile_oggi": False})
        if risultato:
            risultati[scheda["id"]] = risultato
    return risultati


# ---- formati non ancora installati ----------------------------------------------------------------------------------
def formati_non_installati(esiti):
    """{sistema: {suffisso: [id]}}: passano lo standard ma il launcher non installa quel formato."""
    fuori = {}
    for sistema, righe in esiti["systems"].items():
        for app_id, riga in righe.items():
            if not riga["passes"]:
                continue
            suffisso = standard.suffix_of(riga["asset"], sistema) or "(altro)"
            if suffisso not in FORMATI_INSTALLATI[sistema]:
                fuori.setdefault(sistema, {}).setdefault(suffisso, []).append(app_id)
    return fuori


def pacchetti_per_formato(esiti):
    """{sistema: {suffisso: quante app passano lo standard con quel formato}}, per tutti i formati."""
    conti = {}
    for sistema, righe in esiti["systems"].items():
        for riga in righe.values():
            if riga["passes"]:
                suffisso = standard.suffix_of(riga["asset"], sistema) or "(altro)"
                conti.setdefault(sistema, {})[suffisso] = conti.setdefault(sistema, {}).get(suffisso, 0) + 1
    return conti


def scrivi(percorso, dati, oggi):
    righe = ["# Installare su tutti i sistemi: cosa sbloccano Homebrew, Flathub e winget", "",
             f"Studio a numeri del {oggi}, nessun codice di prodotto. Cosa si misura e come si decide: docstring di "
             "`tools/studio_installa_su_tutte.py`. Si rilancia con:", "",
             "```bash", "python3 tools/studio_installa_su_tutte.py --cache CARTELLA_DI_LAVORO", "```", "",
             "Le app di partenza sono quelle che lo standard ferma con «nessun pacchetto dell'autore per questo sistema» "
             "(`docs/verification/standard-installabile/esiti.json`). «Certo» = l'indirizzo del FILE (non la homepage) è dentro "
             "`github.com/<autore>/<repo>` della scheda, oppure sul sito dell'autore (host esatto o sottodominio) con lo stesso nome; "
             "Flathub: id verificato E indirizzo letto nella sua scheda. «Per nome» = stesso nome, niente prova: non si conta.", "",
             "## Totali per sistema", "",
             "| Sistema | App senza pacchetto | Fonte | Copertura certa | Per nome / non verificata (non contate) | Passano lo standard (hash di file) | "
             "Installabili oggi | Non misurate |", "|---|---:|---|---:|---:|---:|---:|---:|"]
    for sistema in SISTEMI:
        fonte, nome = dati["fonti"][sistema], {"macos/arm64": "Homebrew cask", "linux/x64": "Flathub", "windows/x64": "winget"}[sistema]
        certi = sum(1 for r in fonte.values() if r["livello"] == "certo")
        non_misurate = sum(1 for r in fonte.values() if r.get("non_misurato"))
        passano = sum(1 for r in fonte.values() if r["passa"])
        installabili = sum(1 for r in fonte.values() if r.get("installabile_oggi"))
        righe.append(f"| {NOMI[sistema]} | {len(dati['bloccate'][sistema])} | {nome} | {certi} | {len(fonte) - certi - non_misurate} | "
                     f"{passano if sistema != 'linux/x64' else '0 (nessun hash di file su Flathub)'} | "
                     f"{installabili if sistema != 'linux/x64' else '—'} | {non_misurate} |")
    richieste = dati.get("richieste", {})
    righe += ["", f"Richieste di rete per Flathub e winget: {richieste.get('fatte', 0)} (tetto {richieste.get('tetto', 0)}), fallite o oltre il tetto: "
                  f"{richieste.get('fallite', 0)}. «Installabili oggi» = passano E il formato è uno che il launcher installa (Mac dmg/zip, Windows exe NSIS/Inno e zip).", "",
              "## App che passano lo standard con un formato che il launcher non installa ancora", "",
              "Da `esiti.json`, senza rete: l'app ha già un pacchetto dell'autore con hash, ma in un formato senza «Installa».", "",
              "| Sistema | Formato | App |", "|---|---|---:|"]
    for sistema, per_formato in dati["formati"].items():
        for formato, ids in sorted(per_formato.items(), key=lambda riga: -len(riga[1])):
            righe.append(f"| {NOMI[sistema]} | `{formato}` | {len(ids)} |")
    tutti = dati["tutti_i_formati"]
    cercati = (("macos/arm64", (".pkg", ".tar.gz", ".tgz", ".tar.xz", ".tar.bz2")), ("linux/x64", (".deb", ".rpm")),
               ("windows/x64", (".msix", ".msixbundle", ".msi")))
    righe += ["", "I formati che interessano, con tutti i pacchetti che passano lo standard (anche quelli già installabili):", "",
              "| Sistema | Formato | Passano lo standard |", "|---|---|---:|"]
    for sistema, formati in cercati:
        righe += [f"| {NOMI[sistema]} | `{f}` | {tutti.get(sistema, {}).get(f, 0)} |" for f in formati]
    righe += ["", "Le app Linux con un `.deb` che passano ma non hanno il tasto sono ferme per un'altra ragione (root, servizio, porta aperta: "
                  "`LINUX_ARCHIVE_WINDOWED` in `controllo_automatico.py`), non per il formato.", ""]
    righe += ["", "## Limiti di questo studio", "",
              "- «Certo» è una regola automatica sull'indirizzo del file (repository della scheda, o sito dell'autore con lo stesso nome), non una "
              "verifica a mano: prima di costruire un'installazione su una fonte, le righe che interessano vanno guardate una per una.",
              "- Homebrew: il cask mette l'architettura nell'indirizzo, non in un campo; «solo Intel» è letto dall'indirizzo come parole intere. "
              "Tra più cask dello stesso programma si tiene il migliore, non il primo. "
              "Un cask ha un solo hash per file e aggiorna il suo indirizzo a ogni versione: un esito vale come quello dello standard (30 giorni).",
              "- Flathub: la copertura c'è, l'hash di un file no (OSTree). Per usarlo serve un modo di installare che lo "
              "firmi per conto suo (`flatpak`), cioè una scelta nuova, non un'altra riga del dato.",
              "- winget: la versione più alta è letta dai numeri (una finale batte la sua pre-release, `v1.0.0` non batte `2.0.0`); si guarda solo l'installer x64 o "
              "neutro e, tra più installer, quello dell'autore e installabile prima. Dei tipi di installer solo exe (NSIS, Inno) e zip sono già "
              "installabili; msi e msix passano lo standard ma non hanno il tasto. Gli indirizzi sono dei produttori: lo studio non scarica nessun pacchetto.",
              "- Le app «senza pacchetto» sono quelle che lo standard ha già fermato per quel solo motivo: stelle e release fresca sono già a posto.",
              "- Non provato dal vivo: nessuna installazione, nessun download dei pacchetti."]
    for sistema in SISTEMI:
        righe += ["", f"## {NOMI[sistema]}: app per app", ""]
        fonte = dati["fonti"][sistema]
        if sistema == "macos/arm64":
            righe += ["| App | Cask | Versione | Copertura | Formato | Passa | Installabile oggi | Note |", "|---|---|---|---|---|---|---|---|"]
            for i in dati["bloccate"][sistema]:
                r = fonte.get(i)
                righe.append(f"| {i} | `{r['token']}` | {r['versione']} | {r['livello']} | `{r['formato']}` | {'sì' if r['passa'] else 'no'} | {'sì' if r['installabile_oggi'] else 'no'} | {r['difetto']} |" if r
                             else f"| {i} | — | | nessuna | | no | no | |")
        elif sistema == "linux/x64":
            righe += ["| App | Id Flathub | Copertura | Id verificato da Flathub |", "|---|---|---|---|"]
            for i in dati["bloccate"][sistema]:
                r = fonte.get(i)
                righe.append(f"| {i} | `{r['flathub_id']}` | {r['livello']} | {'sì' if r.get('verificata') else 'no'} |" if r else f"| {i} | — | nessuna | |")
        else:
            righe += ["| App | Id winget | Versione | Copertura | Tipo | Passa | Installabile oggi |", "|---|---|---|---|---|---|---|"]
            for i in dati["bloccate"][sistema]:
                r = fonte.get(i)
                righe.append(f"| {i} | `{r['winget_id']}` | {r['versione']} | {r['livello']} | `{r['tipo']}` | {'sì' if r['passa'] else 'no'} | "
                             f"{'sì' if r['installabile_oggi'] else 'no'} |" if r else f"| {i} | — | | nessuna | | no | |")
    percorso.write_text("\n".join(righe) + "\n", encoding="utf-8")


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--cache", required=True, type=Path)
    parser.add_argument("--out", type=Path, default=USCITA)
    parser.add_argument("--max-richieste", type=int, default=1500, help="tetto alle richieste di rete per Flathub e winget (una ogni 0,3 secondi)")
    argomenti = parser.parse_args(argv)
    cache = argomenti.cache
    cache.mkdir(parents=True, exist_ok=True)
    oggi = datetime.now(timezone.utc).date().isoformat()
    schede = {s["id"]: s for s in json.loads(CARDS.read_text(encoding="utf-8"))}
    esiti = json.loads(ESITI.read_text(encoding="utf-8"))
    senza = bloccate(esiti)
    casks = json.loads(scarica(URL_CASK, cache / "cask.json"))
    ids_flathub = json.loads(scarica(URL_FLATHUB, cache / "flathub-lista.json"))

    rete = Rete(cache, argomenti.max_richieste)
    msix = "winget-source.msix"
    scarica(URL_WINGET, cache / msix)
    indice = indice_winget(estrai_indice_winget(cache, msix, "winget-index/Public/index.db"))

    def dettaglio(app_id):
        grezzo = rete.leggi(f"{URL_FLATHUB}/{app_id}", f"flathub-{app_id}.json")
        return grezzo if grezzo is None or grezzo is NON_LETTO else rete.json(grezzo)

    def installer(cartella, id_):
        grezzo = rete.leggi(f"{RAW_WINGET}{quote(cartella)}/{quote(id_)}.installer.yaml", f"winget-{id_}.yaml")
        return grezzo if grezzo is None or grezzo is NON_LETTO else grezzo.decode("utf-8", "replace")

    def ricerca(nome):
        corpo = json.dumps({"query": nome, "hits_per_page": 3}).encode()
        grezzo = rete.leggi(f"{URL_FLATHUB.rsplit('/', 1)[0]}/search", f"flathub-cerca-{squash(nome)[:60]}.json", dati=corpo)
        if grezzo is NON_LETTO:
            return NON_LETTO
        letto = rete.json(grezzo) if isinstance(grezzo, bytes) else None
        if letto is NON_LETTO:
            return NON_LETTO
        return [h["app_id"] for h in letto.get("hits", []) if h.get("app_id")] if isinstance(letto, dict) else []

    dati = {"bloccate": senza, "formati": formati_non_installati(esiti), "tutti_i_formati": pacchetti_per_formato(esiti), "fonti": {
        "macos/arm64": cerca_cask([schede[i] for i in senza["macos/arm64"]], casks),
        "linux/x64": cerca_flathub([schede[i] for i in senza["linux/x64"]], ids_flathub, dettaglio, ricerca),
        "windows/x64": cerca_winget([schede[i] for i in senza["windows/x64"]], indice, installer)},
        "richieste": {"fatte": rete.fatte, "fallite": rete.fallite, "tetto": rete.tetto}}
    scrivi(argomenti.out, dati, oggi)
    argomenti.out.with_suffix(".json").write_text(json.dumps(dati, ensure_ascii=False, indent=1, sort_keys=True) + "\n", encoding="utf-8")
    for sistema in SISTEMI:
        fonte = dati["fonti"][sistema]
        print(f"{sistema}: {len(senza[sistema])} senza pacchetto; certe {sum(1 for r in fonte.values() if r['livello'] == 'certo')}, "
              f"per nome {sum(1 for r in fonte.values() if r['livello'] != 'certo')}, passano {sum(1 for r in fonte.values() if r['passa'])}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
