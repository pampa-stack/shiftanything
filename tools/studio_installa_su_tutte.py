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

    python3 tools/studio_installa_su_tutte.py --cache CARTELLA [--out docs/proposte/installa-su-tutte.md]

Come si decide. Una fonte «copre» un'app quando il suo pacchetto è dello stesso progetto, e lo è:
- **certo**: l'indirizzo del pacchetto o della pagina è dentro il repository della scheda (cask, winget), oppure sta sul
  dominio del sito dichiarato nella scheda (`website`, esclusi GitHub e simili) E il nome è lo stesso (un dominio da solo non
  basta: apache.org, frappe.io, grafana.com hanno molti prodotti); su Flathub: l'identificativo è
  `io.github.<proprietario>.<repo>`, o l'indirizzo del progetto nella scheda Flathub è quel repository o quel sito;
- **per nome**: lo stesso nome senza spazi né trattini, ma niente prova di indirizzo: da confermare a mano, non si conta.
L'app **passa lo standard** su quella fonte (stelle e release già viste dallo standard, che qui sono già verificate) se la
copertura è certa e il pacchetto ha un SHA-256 di file pubblicato dalla fonte. Flathub non lo ha: l'installazione è un
commit OSTree firmato, non un file con SHA-256 (le «sources» del manifesto hanno quello del codice sorgente, non del
pacchetto): su Flathub si conta la copertura, mai il passaggio dello standard. Un cask con `no_check`, deprecato o disabilitato non passa.
Gli indirizzi dei pacchetti restano dei loro editori: qui si legge e non si scarica nessun pacchetto.
"""

import argparse
import json
import re
import sqlite3
import sys
import time
import zipfile
from datetime import datetime, timezone
from pathlib import Path
from http.client import HTTPException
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
GITHUB = re.compile(r"github\.com/([A-Za-z0-9][\w.-]*)/([A-Za-z0-9_][\w.-]*)", re.I)
# Quello che il launcher installa già senza niente scritto per l'app (`PROVEN_KINDS` di controllo_automatico.py).
FORMATI_INSTALLATI = {"macos/arm64": (".dmg", ".zip"), "linux/x64": (".appimage", ".tar.gz", ".tgz", ".zip", ".deb"),
                      "windows/x64": (".exe", ".zip")}


def scarica(url, destinazione, giorni=3):
    """Un file in cache, riletto dopo `giorni`. Una richiesta gentile per volta."""
    if destinazione.is_file() and time.time() - destinazione.stat().st_mtime < giorni * 86400:
        return destinazione.read_bytes()
    time.sleep(0.3)
    with urlopen(Request(url, headers={"User-Agent": USER_AGENT}), timeout=120) as risposta:
        corpo = risposta.read(400 * 1024 * 1024)
    destinazione.write_bytes(corpo)
    return corpo


def squash(testo):
    return re.sub(r"[^a-z0-9]", "", str(testo).lower())


def repo_di(scheda):
    trovato = GITHUB.search(scheda.get("repo", ""))
    return (trovato.group(1).lower(), trovato.group(2).lower().removesuffix(".git")) if trovato else None


def nomi_di(scheda):
    return {n for n in (squash(scheda.get("id", "")), squash(scheda.get("name", "")), squash((repo_di(scheda) or ("", ""))[1])) if len(n) >= 3}


SITI_GENERICI = {"github.com", "gitlab.com", "codeberg.org", "sourceforge.net", "bitbucket.org", "githubusercontent.com", "github.io",
                 "apps.apple.com", "microsoft.com", "play.google.com", "flathub.org", "brew.sh"}


def host_di(url):
    trovato = re.match(r"https?://([^/:?#]+)", str(url or "").strip(), re.I)
    return trovato.group(1).lower().removeprefix("www.") if trovato else ""


def dominio(host):
    """Il dominio che si registra: `cdn.openttd.org` e `www.openttd.org` sono lo stesso sito (`bbc.co.uk` ha tre parti)."""
    parti = host.split(".")
    return ".".join(parti[-3:] if len(parti) >= 3 and len(parti[-1]) == 2 and parti[-2] in ("co", "com", "org", "net", "ac") else parti[-2:])


def stesso_sito(scheda, *indirizzi):
    """True se un indirizzo è sul dominio del progetto dichiarato nella scheda (`website`), purché non sia una piattaforma generica."""
    sito = host_di(scheda.get("website"))
    if not sito or sito in SITI_GENERICI or sito.endswith(".github.io"):
        return False
    return any(host_di(i) and dominio(host_di(i)) == dominio(sito) for i in indirizzi)


def dentro_il_repo(testo, repo):
    """True se un indirizzo (o più) cita github.com/<proprietario>/<repo> proprio di quel repository."""
    return any(m.group(1).lower() == repo[0] and m.group(2).lower().removesuffix(".git") == repo[1] for m in GITHUB.finditer(str(testo)))


def bloccate(esiti):
    return {s: sorted(i for i, r in esiti["systems"][s].items() if not r["passes"] and r["why"] == BLOCCO) for s in SISTEMI}


# ---- Homebrew cask (Mac) --------------------------------------------------------------------------------------------
def cerca_cask(schede, casks):
    per_nome: dict[str, list[dict]] = {}
    for cask in casks:
        for nome in {squash(cask["token"]), *(squash(n) for n in cask.get("name") or [])}:
            per_nome.setdefault(nome, []).append(cask)
    risultati = {}
    for scheda in schede:
        repo, certi, per_nome_trovati = repo_di(scheda), [], []
        nomi = nomi_di(scheda)
        for cask in casks:
            stesso_nome = bool({squash(cask["token"]), *(squash(n) for n in cask.get("name") or [])} & nomi)
            # Il solo dominio non basta (apache.org, frappe.io, grafana.com hanno molti prodotti): serve anche lo stesso nome.
            if (repo and (dentro_il_repo(cask.get("url"), repo) or dentro_il_repo(cask.get("homepage"), repo))) \
                    or (stesso_nome and stesso_sito(scheda, cask.get("homepage"), cask.get("url"))):
                certi.append(cask)
        for nome in nomi_di(scheda):
            per_nome_trovati += [c for c in per_nome.get(nome, []) if c not in certi]
        scelta, livello = (certi[0], "certo") if certi else ((per_nome_trovati[0], "per nome") if per_nome_trovati else (None, None))
        if not scelta:
            continue
        url, sha = scelta.get("url") or "", scelta.get("sha256") or ""
        solo_intel = re.search(r"(?<![a-z0-9])(?:x86[-_]64|x64|intel|amd64)(?![a-z0-9])", url.lower()) and not re.search(r"arm|aarch|universal|apple", url.lower())
        difetto = ("deprecato" if scelta.get("deprecated") else "disabilitato" if scelta.get("disabled") else
                   "senza sha256 (no_check)" if not SHA.fullmatch(sha) else "solo Intel" if solo_intel else
                   "non https" if not url.startswith("https://") else "")
        suffisso = standard.suffix_of(url.split("?")[0].rsplit("/", 1)[-1], "macos/arm64") or "(altro)"
        risultati[scheda["id"]] = {"token": scelta["token"], "versione": scelta.get("version"), "livello": livello, "url": url,
                                   "sha256": sha if SHA.fullmatch(sha) else None, "formato": suffisso,
                                   "passa": livello == "certo" and not difetto, "difetto": difetto}
    return risultati


# ---- Flathub (Linux) ------------------------------------------------------------------------------------------------
def cerca_flathub(schede, ids, dettaglio, ricerca=lambda nome: []):
    """`dettaglio(id)` torna la scheda appstream (dict) o None; `ricerca(nome)` gli id che la ricerca di Flathub dà per quel nome.
    Solo le candidate costano una richiesta."""
    per_ultimo: dict[str, list[str]] = {}
    for app_id in ids:
        per_ultimo.setdefault(squash(app_id.rsplit(".", 1)[-1]), []).append(app_id)
    minuscole = {i.lower(): i for i in ids}
    risultati = {}
    for scheda in schede:
        repo = repo_di(scheda)
        if repo:
            for prefisso in ("io.github", "com.github"):
                trovato = minuscole.get(f"{prefisso}.{repo[0]}.{repo[1]}".lower())
                if trovato:
                    risultati[scheda["id"]] = {"flathub_id": trovato, "livello": "certo", "passa": False}
                    break
            if scheda["id"] in risultati:
                continue
        candidati = sorted({i for n in nomi_di(scheda) for i in per_ultimo.get(n, [])})[:3]
        candidati += [i for i in ricerca(scheda.get("name") or scheda["id"])[:3] if i not in candidati]
        for app_id in candidati:
            dati = dettaglio(app_id) or {}
            urls = " ".join(str(v) for v in (dati.get("urls") or {}).values() if v)
            stesso_nome = bool({squash(app_id.rsplit(".", 1)[-1]), squash(dati.get("name") or "")} & nomi_di(scheda))
            livello = "certo" if (repo and dentro_il_repo(urls, repo)) or (stesso_nome and stesso_sito(scheda, (dati.get("urls") or {}).get("homepage"))) else "per nome"
            if livello == "per nome" and not stesso_nome:
                continue  # un risultato della ricerca senza prova di indirizzo né lo stesso nome non è una copertura
            if scheda["id"] not in risultati or livello == "certo":
                risultati[scheda["id"]] = {"flathub_id": app_id, "livello": livello, "passa": False,
                                           "verificata": bool((dati.get("metadata") or {}).get("flathub::verification::verified"))}
            if livello == "certo":
                break
    return risultati


# ---- winget (Windows) -----------------------------------------------------------------------------------------------
def versione_chiave(versione):
    return [(0, int(p)) if p.isdigit() else (1, p) for p in re.findall(r"\d+|[A-Za-z]+", versione)]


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


def cerca_winget(schede, indice, installer):
    """`installer(cartella, id)` torna il testo del file installer o None."""
    per_nome: dict[str, list[tuple]] = {}
    for voce in indice:
        for chiave in {squash(voce[1]), squash(voce[0].rsplit(".", 1)[-1])}:
            per_nome.setdefault(chiave, []).append(voce)
    risultati = {}
    for scheda in schede:
        repo = repo_di(scheda)
        candidati = sorted({v for n in nomi_di(scheda) for v in per_nome.get(n, [])})[:3]
        for id_, nome, versione, cartella in candidati:
            righe = leggi_installer(installer(cartella, id_) or "")
            x64 = [r for r in righe if r["architettura"] in ("x64", "neutral")]
            certo = (bool(repo) and any(dentro_il_repo(r["url"], repo) for r in righe)) or stesso_sito(scheda, *[r["url"] for r in righe])
            scelto = next((r for r in x64 if SHA.fullmatch(r["sha256"])), None)
            tipo = (scelto or (x64[0] if x64 else {})).get("tipo", "")
            suffisso = standard.suffix_of((scelto or {}).get("url", "").split("?")[0].rsplit("/", 1)[-1], "windows/x64") or ""
            ok_tipo = tipo in ("nullsoft", "inno", "exe", "zip", "portable") or suffisso in (".exe", ".zip")
            livello = "certo" if certo else "per nome"
            voce = {"winget_id": id_, "versione": versione, "livello": livello, "tipo": tipo or "?", "url": scelto["url"] if scelto else "",
                    "sha256": scelto["sha256"] if scelto else None, "passa": certo and bool(scelto) and tipo not in ("msi", "wix", "msix", "appx"),
                    "installabile_oggi": certo and bool(scelto) and ok_tipo}
            if scheda["id"] not in risultati or livello == "certo":
                risultati[scheda["id"]] = voce
            if livello == "certo":
                break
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
             "(`docs/verification/standard-installabile/esiti.json`). «Certo» = l'indirizzo è dentro il repository della scheda; "
             "«per nome» = stesso nome, da confermare a mano, non si conta.", "", "## Totali per sistema", "",
             "| Sistema | App senza pacchetto | Fonte | Copertura certa | Per nome (da confermare) | Passano lo standard (hash di file) |",
             "|---|---:|---|---:|---:|---:|"]
    for sistema in SISTEMI:
        fonte, nome = dati["fonti"][sistema], {"macos/arm64": "Homebrew cask", "linux/x64": "Flathub", "windows/x64": "winget"}[sistema]
        certi = sum(1 for r in fonte.values() if r["livello"] == "certo")
        passano = sum(1 for r in fonte.values() if r["passa"])
        righe.append(f"| {NOMI[sistema]} | {len(dati['bloccate'][sistema])} | {nome} | {certi} | {len(fonte) - certi} | "
                     f"{passano if sistema != 'linux/x64' else '0 (nessun hash di file su Flathub)'} |")
    wg = dati["fonti"]["windows/x64"]
    righe += ["", f"Di quelle di winget che passano, il launcher installa già oggi (exe NSIS/Inno, zip): "
                  f"{sum(1 for r in wg.values() if r.get('installabile_oggi'))}; gli altri tipi (msi, msix) no.", "",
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
              "- «Certo» è una regola automatica (indirizzo nel repository o stesso dominio e stesso nome), non una verifica a mano: "
              "prima di costruire un'installazione su una fonte, le righe che interessano vanno guardate una per una.",
              "- Homebrew: il cask mette l'architettura nell'indirizzo, non in un campo; «solo Intel» è letto dal nome del file. "
              "Un cask ha un solo hash per file e aggiorna il suo indirizzo a ogni versione: un esito vale come quello dello standard (30 giorni).",
              "- Flathub: la copertura c'è, l'hash di un file no (OSTree). Per usarlo serve un modo di installare che lo "
              "firmi per conto suo (`flatpak`), cioè una scelta nuova, non un'altra riga del dato.",
              "- winget: la versione più alta è letta dai numeri, e dei tipi di installer solo exe (NSIS, Inno) e zip sono già "
              "installabili; msi e msix no. Gli indirizzi sono dei produttori: lo studio non scarica nessun pacchetto.",
              "- Le app «senza pacchetto» sono quelle che lo standard ha già fermato per quel solo motivo: stelle e release fresca sono già a posto.",
              "- Non provato dal vivo: nessuna installazione, nessun download dei pacchetti."]
    for sistema in SISTEMI:
        righe += ["", f"## {NOMI[sistema]}: app per app", ""]
        fonte = dati["fonti"][sistema]
        if sistema == "macos/arm64":
            righe += ["| App | Cask | Versione | Copertura | Formato | Passa | Note |", "|---|---|---|---|---|---|---|"]
            for i in dati["bloccate"][sistema]:
                r = fonte.get(i)
                righe.append(f"| {i} | `{r['token']}` | {r['versione']} | {r['livello']} | `{r['formato']}` | {'sì' if r['passa'] else 'no'} | {r['difetto']} |" if r
                             else f"| {i} | — | | nessuna | | no | |")
        elif sistema == "linux/x64":
            righe += ["| App | Id Flathub | Copertura | Verificata da Flathub |", "|---|---|---|---|"]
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
    argomenti = parser.parse_args(argv)
    cache = argomenti.cache
    cache.mkdir(parents=True, exist_ok=True)
    oggi = datetime.now(timezone.utc).date().isoformat()
    schede = {s["id"]: s for s in json.loads(CARDS.read_text(encoding="utf-8"))}
    esiti = json.loads(ESITI.read_text(encoding="utf-8"))
    senza = bloccate(esiti)
    casks = json.loads(scarica(URL_CASK, cache / "cask.json"))
    ids_flathub = json.loads(scarica(URL_FLATHUB, cache / "flathub-lista.json"))

    def dettaglio(app_id):
        try:
            return json.loads(scarica(f"{URL_FLATHUB}/{app_id}", cache / f"flathub-{app_id}.json", giorni=7))
        except (OSError, HTTPException, ValueError):
            return None

    msix = cache / "winget-source.msix"
    scarica(URL_WINGET, msix)
    lavoro = cache / "winget-index"
    lavoro.mkdir(exist_ok=True)
    with zipfile.ZipFile(msix) as archivio:
        archivio.extract("Public/index.db", lavoro)
    indice = indice_winget(lavoro / "Public" / "index.db")

    def installer(cartella, id_):
        try:
            return scarica(f"{RAW_WINGET}{quote(cartella)}/{quote(id_)}.installer.yaml", cache / f"winget-{id_}.yaml", giorni=7).decode("utf-8", "replace")
        except (OSError, HTTPException, ValueError):
            return None

    def ricerca(nome):
        percorso = cache / f"flathub-cerca-{squash(nome)[:60]}.json"
        try:
            if not (percorso.is_file() and time.time() - percorso.stat().st_mtime < 7 * 86400):
                time.sleep(0.3)
                richiesta = Request(f"{URL_FLATHUB.rsplit('/', 1)[0]}/search", data=json.dumps({"query": nome, "hits_per_page": 3}).encode(),
                                    headers={"User-Agent": USER_AGENT, "Content-Type": "application/json"})
                with urlopen(richiesta, timeout=60) as risposta:
                    percorso.write_bytes(risposta.read(2 * 1024 * 1024))
            return [h["app_id"] for h in json.loads(percorso.read_text(encoding="utf-8")).get("hits", []) if h.get("app_id")]
        except (OSError, HTTPException, ValueError):
            return []

    dati = {"bloccate": senza, "formati": formati_non_installati(esiti), "tutti_i_formati": pacchetti_per_formato(esiti), "fonti": {
        "macos/arm64": cerca_cask([schede[i] for i in senza["macos/arm64"]], casks),
        "linux/x64": cerca_flathub([schede[i] for i in senza["linux/x64"]], ids_flathub, dettaglio, ricerca),
        "windows/x64": cerca_winget([schede[i] for i in senza["windows/x64"]], indice, installer)}}
    scrivi(argomenti.out, dati, oggi)
    argomenti.out.with_suffix(".json").write_text(json.dumps(dati, ensure_ascii=False, indent=1, sort_keys=True) + "\n", encoding="utf-8")
    for sistema in SISTEMI:
        fonte = dati["fonti"][sistema]
        print(f"{sistema}: {len(senza[sistema])} senza pacchetto; certe {sum(1 for r in fonte.values() if r['livello'] == 'certo')}, "
              f"per nome {sum(1 for r in fonte.values() if r['livello'] != 'certo')}, passano {sum(1 for r in fonte.values() if r['passa'])}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
