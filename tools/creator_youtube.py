#!/usr/bin/env python3
"""Aggiorna la sezione Creator di Sh*ftAnything (#433) dalla YouTube Data API v3.

Uso:
  python3 tools/creator_youtube.py --piano                 # cosa cerca, senza chiave
  python3 tools/creator_youtube.py --check                 # regole del file + ordine
  YOUTUBE_API_KEY=... python3 tools/creator_youtube.py --aggiorna [--paesi IT,DE]
                                                          # rilegge i canali e riscrive creator.json

La chiave si legge SOLO dalla variabile d'ambiente YOUTUBE_API_KEY: mai da file, mai in argv,
mai nei log (gli errori HTTP vengono riscritti senza URL). Le risposte dell'API si mettono in
cache (rapporti/cache-youtube/, fuori da git) identificate dai parametri SENZA chiave, così un
ritentativo non spende quota di nuovo. search.list ha un tetto di 100 chiamate al giorno
(bucket separato): --max-ricerche (default 90) le conta e si ferma prima.

Criteri (#433, scritti nel ticket):
- oltre 10.000 iscritti (10.000 esatti non bastano), letti da channels.list part=statistics;
  chi nasconde il contatore resta fuori con il motivo «contatore nascosto»;
- ultimo contenuto entro 6 mesi da checked_on, letto dall'ultimo video della playlist uploads
  (i documenti della API dicono di usare playlistItems.list, non search.list);
- argomento AI e automazioni: i candidati arrivano da ricerche per argomento nella lingua del
  paese (search.list type=channel, regionCode, relevanceLanguage, order=viewCount) e devono
  far match almeno un argomento della tabella ARGOMENTI_PAROLE sul titolo e sulla descrizione;
- paese solo se dichiarato dal canale (snippet.country), con la fonte in ogni scheda;
- lingua da snippet.defaultAudioLanguage o defaultLanguage, altrimenti la lingua della ricerca;
- ordinamento del file: iscritti del canale principale decrescente, poi nome dalla A alla Z.

Le 100 schede già verificate (#212) si conservano: i loro canali YouTube si rileggono per
handle (channels.list forHandle), i numeri si aggiornano, l'immagine si aggiunge, i campi
editoriali (argomenti, livello, descrizione, lingue) restano quelli verificati. Le voci nuove
prendono argomenti e livello dalle tabelle di parole qui sotto (convenzione scritta, ripetibile
a ogni aggiornamento) e una descrizione assemblata dai soli dati letti. I canali senza YouTube
(X, newsletter, podcast, corsi, siti) restano come sono.

Client: urllib della libreria standard (nessuna dipendenza nuova; google-api-python-client
sarebbe Apache-2.0 ma qui non serve). Immagini: nel repo finiscono solo URL e provenienza,
mai copie (standards/clean-room.md di craft-contrib: le miniature sono dei creator).
"""
from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import json
import os
import re
import sys
import unicodedata
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DATI = ROOT / "crates" / "core" / "creator.json"
CACHE = ROOT / "rapporti" / "cache-youtube"
REPORT = ROOT / "rapporti" / "aggiorna-report.json"
API = "https://www.googleapis.com/youtube/v3"
MIN_SEGUACI = 10_000  # oltre: 10.000 esatti non bastano
MESI_ATTIVITA = 6
CARTELLA_PAESI = 50
FONTI_API = "https://www.googleapis.com/youtube/v3/channels"
HOST_IMMAGINI = ("https://yt3.googleusercontent.com/", "https://yt3.ggpht.com/")

# Le 15 lingue di interfaccia (crates/ui-egui/src/i18n/*.tsv) diventano i paesi da cercare.
PAESI: dict[str, list[str]] = {
    "it": ["IT"],
    "de": ["DE", "AT", "CH"],
    "es": ["ES", "MX", "AR", "CO", "CL"],
    "fr": ["FR", "BE"],
    "pt": ["BR", "PT"],
    "ru": ["RU", "BY", "KZ"],
    "uk": ["UA"],
    "pl": ["PL"],
    "cs": ["CZ"],
    "hu": ["HU"],
    "bs": ["BA"],
    "ja": ["JP"],
    "ka": ["GE"],
    "zh": ["CN"],
    "zh-TW": ["TW"],
    "en": ["US", "GB", "CA", "AU", "NZ", "IN"],
}

# Le ricerche per ogni lingua: la prima sul tema generico, la seconda su AI e automazioni.
RICERCHE: dict[str, list[str]] = {
    "it": ["intelligenza artificiale", "automazioni AI"],
    "de": ["künstliche Intelligenz", "KI Automatisierung"],
    "es": ["inteligencia artificial", "automatización IA"],
    "fr": ["intelligence artificielle", "automatisation IA"],
    "pt": ["inteligência artificial", "automação IA"],
    "ru": ["искусственный интеллект", "автоматизация ИИ"],
    "uk": ["штучний інтелект", "автоматизація ШІ"],
    "pl": ["sztuczna inteligencja", "automatyzacja AI"],
    "cs": ["umělá inteligence", "automatizace AI"],
    "hu": ["mesterséges intelligencia", "AI automatizálás"],
    "bs": ["vještačka inteligencija", "AI automatizacija"],
    "ja": ["AI 人工知能", "AI 自動化"],
    "ka": ["ხელოვნური ინტელექტი", "AI ავტომატიზაცია"],
    "zh": ["人工智能", "AI 自动化"],
    "zh-TW": ["人工智慧", "AI 自動化"],
    "en": ["artificial intelligence", "AI automation"],
}

# Canali cercati per nome oltre alle ricerche per tema (es. richieste nominative del ticket).
PER_NOME: dict[str, list[str]] = {"IT": ["Simone Rizzo"]}

ARGOMENTI_PAROLE: dict[str, list[str]] = {
    "programmazione-ai": [
        "coding", "code", "program", "developer", "svilupp", "software", "programmier",
        "программир", "编程", "プログラミング",
    ],
    "agenti": ["agent", "agente", "agentic", "mcp", "crewai", "langchain", "n8n", "make.com", "zapier"],
    "business": [
        "business", "marketing", "seo", "money", "income", "startup", "imprend", "freelanc",
        "passive", "entrepreneuriat", "бизнес", "ビジネス", "创业",
    ],
    "ricerca": ["research", "paper", "arxiv", "ricerca", "forschung", "investigaci", "исследован", "研究"],
    "strumenti-notizie": [
        "news", "notiz", "weekly", "review", "recension", "tool", "strumenti", "werkzeug",
        "herramientas", "outils", "новости", "ツール", "工具", "aggiornament",
    ],
    "immagini-video": [
        "midjourney", "stable diffusion", "sora", "flux", "dall-e", "immagin", "video",
        "visual", "ai art", "видео", "画像", "图像",
    ],
    "formazione-ml": [
        "machine learning", "deep learning", "data scien", "pytorch", "tensorflow", "statist",
        "scikit", "corso", "course", "tutorial", "learn", "impar", "lernen", "formation",
        "учеб", "курс", "教育", "academy", "school", "scuola",
    ],
}

# Convenzione del livello (nostra, scritta, ripetibile): le parole del canale decidono.
LIVELLI_PAROLE: dict[str, list[str]] = {
    "principiante": [
        "beginner", "tutorial", "corso", "course", "learn", "imparar", "fondament", "basics",
        "基础", "入門", "初心", "для начинающих", "новичк", "school", "academy", "scuola",
    ],
    "esperto": ["research", "paper", "arxiv", "ricerca", "phd", "conference", "исследован", "研究"],
}

LINGUE_TESTO = {
    "it": ("italiano", "Italian"), "en": ("inglese", "English"), "es": ("spagnolo", "Spanish"),
    "fr": ("francese", "French"), "de": ("tedesco", "German"), "pt": ("portoghese", "Portuguese"),
    "ru": ("russo", "Russian"), "uk": ("ucraino", "Ukrainian"), "pl": ("polacco", "Polish"),
    "cs": ("ceco", "Czech"), "hu": ("ungherese", "Hungarian"), "bs": ("bosniaco", "Bosnian"),
    "ja": ("giapponese", "Japanese"), "ka": ("georgiano", "Georgian"), "zh": ("cinese", "Chinese"),
}
ARGOMENTI_TESTO = {
    "programmazione-ai": ("programmazione AI", "AI coding"),
    "immagini-video": ("immagini e video", "images & video"),
    "business": ("business", "business"),
    "ricerca": ("ricerca", "research"),
    "agenti": ("agenti", "agents"),
    "strumenti-notizie": ("strumenti e notizie", "tools & news"),
    "formazione-ml": ("formazione ML", "ML education"),
}


def mesi_prima(giorno: dt.date, mesi: int) -> dt.date:
    indice = giorno.year * 12 + giorno.month - 1 - mesi
    anno, mese = divmod(indice, 12)
    mese += 1
    ultimo = (dt.date(anno + (mese == 12), mese % 12 + 1, 1) - dt.timedelta(days=1)).day
    return dt.date(anno, mese, min(giorno.day, ultimo))


def togli_accenti(testo: str) -> str:
    decomposto = unicodedata.normalize("NFD", testo)
    return "".join(c for c in decomposto if not unicodedata.combining(c))


def slug(nome: str) -> str:
    base = togli_accenti(nome).lower()
    parole = re.findall(r"[a-z0-9]+", base)
    return "-".join(parole) if parole else "canale"


def match_parole(testo: str, parole: list[str]) -> list[str]:
    basso = togli_accenti(testo).lower()
    return [p for p in parole if p in basso]


def handle_da_url(url: str) -> str | None:
    """@handle, UC-id o username da un URL canale YouTube."""
    for forma in (r"youtube\.com/@([^/?\s]+)", r"youtube\.com/channel/(UC[^/?\s]+)", r"youtube\.com/(?:c|user)/([^/?\s]+)"):
        if m := re.search(forma, url):
            return m.group(1)
    return None


def url_canale(custom_url: str | None, channel_id: str) -> str:
    handle = custom_url.lstrip("@") if custom_url else ""
    if handle and not handle.startswith(("UC", "HC")):
        return f"https://www.youtube.com/@{handle}"
    return f"https://www.youtube.com/channel/{channel_id}"


def fonte_api(channel_id: str) -> str:
    return f"{FONTI_API}?part=snippet,statistics,contentDetails&id={channel_id}"


class ErroreApi(Exception):
    """Errore dell'API senza la chiave nel messaggio."""


def _leggi_url(url: str) -> bytes:
    """La rete vera: urllib, con la chiave mai nell'eventuale messaggio d'errore."""
    richiesta = urllib.request.Request(url, headers={"User-Agent": "ShiftAnything-creator/1.0"})
    try:
        with urllib.request.urlopen(richiesta, timeout=30) as risposta:
            return risposta.read()
    except urllib.error.HTTPError as errore:
        dettaglio = errore.read().decode("utf-8", "replace")[:300]
        dettaglio = re.sub(r"AIza[0-9A-Za-z_-]{30,}", "[chiave]", dettaglio)
        raise ErroreApi(f"{errore.code} {errore.reason}: {dettaglio}") from None
    except (urllib.error.URLError, TimeoutError, OSError) as errore:
        raise ErroreApi(f"rete: {errore}") from None


class Api:
    """Client read-only della YouTube Data API v3: chiave solo in env, risposte in cache."""

    def __init__(self, chiave: str, cache: Path, oggi: dt.date, usa_cache: bool = True, transport=None):
        self.chiave = chiave
        self.cache = cache
        self.oggi = oggi
        self.usa_cache = usa_cache
        # transport sostituisce la rete nei test: prende l'URL completo e torna i byte.
        self.transport = transport or _leggi_url
        self.cache.mkdir(parents=True, exist_ok=True)
        self.unita_spese = 0
        self.ricerche_spese = 0
        self.registro: list[str] = []

    def _get(self, metodo: str, parametri: dict[str, str], costo_unita: int = 1) -> dict:
        query = urllib.parse.urlencode(sorted(parametri.items()))
        url_senza_chiave = f"{API}/{metodo}?{query}"
        digest = hashlib.sha256(url_senza_chiave.encode()).hexdigest()[:24]
        percorso = self.cache / f"{digest}.json"
        if self.usa_cache and percorso.exists():
            riga = json.loads(percorso.read_text(encoding="utf-8"))
            return riga["risposta"]
        url = f"{url_senza_chiave}&key={urllib.parse.quote(self.chiave)}"
        try:
            corpo = json.loads(self.transport(url).decode("utf-8"))
        except ErroreApi:
            raise
        except Exception as errore:  # noqa: BLE001 - la rete può fallire in molti modi
            raise ErroreApi(f"{metodo}: {errore}") from None
        if self.usa_cache:
            percorso.write_text(
                json.dumps({"url": url_senza_chiave, "salvato_il": self.oggi.isoformat(), "risposta": corpo}, ensure_ascii=False),
                encoding="utf-8",
            )
        self.unita_spese += costo_unita
        return corpo

    def cerca(self, **parametri) -> dict:
        # search.list costa 100 unità su 10.000 al giorno: lo si conta a parte e si usa con parsimonia.
        self.ricerche_spese += 1
        return self._get("search", parametri, costo_unita=100)

    def canali(self, ids: list[str]) -> list[dict]:
        if not ids:
            return []
        fuori: list[dict] = []
        for passo in range(0, len(ids), 50):
            risposta = self._get(
                "channels",
                {"part": "snippet,statistics,contentDetails", "id": ",".join(ids[passo : passo + 50]), "maxResults": "50"},
            )
            fuori.extend(risposta.get("items", []))
        return fuori

    def canale_per_handle(self, handle: str) -> dict | None:
        risposta = self._get("channels", {"part": "snippet,statistics,contentDetails", "forHandle": handle})
        if risposta.get("items"):
            return risposta["items"][0]
        risposta = self._get("channels", {"part": "snippet,statistics,contentDetails", "forUsername": handle})
        if risposta.get("items"):
            return risposta["items"][0]
        return None

    def ultimo_contenuto(self, playlist_uploads: str) -> str | None:
        risposta = self._get("playlistItems", {"part": "snippet", "playlistId": playlist_uploads, "maxResults": "1"})
        voci = risposta.get("items", [])
        if not voci:
            return None
        pubblicato = voci[0]["snippet"]["publishedAt"][:10]
        return pubblicato


def immagine_da(canale: dict) -> dict | None:
    miniature = canale.get("snippet", {}).get("thumbnails", {})
    for taglia in ("high", "medium", "default"):
        scelta = miniature.get(taglia)
        if scelta and scelta.get("url", "").startswith(HOST_IMMAGINI):
            return {"url": scelta["url"], "source": fonte_api(canale["id"]), "checked_on": None}
    return None


def argomenti_del(canale: dict) -> list[str]:
    snippet = canale.get("snippet", {})
    testo = f"{snippet.get('title', '')} {snippet.get('description', '')}"
    return [argomento for argomento in ARGOMENTI_PAROLE if match_parole(testo, ARGOMENTI_PAROLE[argomento])]


def livello_del(canale: dict) -> str:
    snippet = canale.get("snippet", {})
    testo = f"{snippet.get('title', '')} {snippet.get('description', '')}"
    if match_parole(testo, LIVELLI_PAROLE["esperto"]):
        return "esperto"
    if match_parole(testo, LIVELLI_PAROLE["principiante"]):
        return "principiante"
    return "intermedio"


def lingua_del(canale: dict, lingua_ricerca: str) -> list[str]:
    snippet = canale.get("snippet", {})
    for campo in ("defaultAudioLanguage", "defaultLanguage"):
        codice = (snippet.get(campo) or "")[:2].lower()
        if codice and codice.isalpha() and len(codice) == 2:
            return [codice]
    return [lingua_ricerca]


def descrizione_da(nome: str, argomenti: list[str], lingua: str) -> dict:
    etichette_it = " e ".join(ARGOMENTI_TESTO[a][0] for a in argomenti[:2])
    etichette_en = " & ".join(ARGOMENTI_TESTO[a][1] for a in argomenti[:2])
    come = LINGUE_TESTO.get(lingua, (lingua, lingua))
    return {
        "it": f"{nome}: canale YouTube su {etichette_it}, in {come[0]}.",
        "en": f"{nome}: YouTube channel about {etichette_en}, in {come[1]}.",
    }


def ordina(voci: list[dict]) -> list[dict]:
    return sorted(voci, key=lambda v: (-max(c["followers"] for c in v["channels"]), v["name"].casefold()))


def carica() -> dict:
    return json.loads(DATI.read_text(encoding="utf-8"))


def comando_piano() -> None:
    totale_ricerche = sum(len(r) for lingua, paesi in PAESI.items() for _ in paesi for r in [RICERCHE[lingua]])
    righe = []
    for lingua, paesi in PAESI.items():
        for paese in paesi:
            ricerche = " / ".join(RICERCHE[lingua])
            righe.append(f"{paese} ({lingua}): {ricerche}")
    extra = [f"{p}: {nome!r}" for p, nomi in PER_NOME.items() for nome in nomi]
    print("\n".join(righe))
    print("per nome: " + "; ".join(extra) if extra else "per nome: nessuno")
    print(f"paesi: {sum(len(v) for v in PAESI.values())} · ricerche per tema: {totale_ricerche} "
          f"+ {sum(len(v) for v in PER_NOME.values())} per nome · tetto search.list: 100 al giorno")


def comando_check() -> int:
    doc = carica()
    voci = doc["entries"]
    problemi: list[str] = []
    precedente = None
    for voce in voci:
        chiave = (-max(c["followers"] for c in voce["channels"]), voce["name"].casefold())
        if precedente is not None and chiave < precedente:
            problemi.append(f"ordine rotto a {voce['id']}")
        precedente = chiave
        if voce.get("image"):
            immagine = voce["image"]
            if not immagine.get("url", "").startswith(HOST_IMMAGINI):
                problemi.append(f"{voce['id']}: immagine non da un host immagini ufficiale")
            if not immagine.get("source", "").startswith("https://"):
                problemi.append(f"{voce['id']}: immagine senza fonte")
            if not re.fullmatch(r"\d{4}-\d{2}-\d{2}", immagine.get("checked_on", "")):
                problemi.append(f"{voce['id']}: immagine senza data")
    if problemi:
        print("CHECK KO: " + "; ".join(problemi[:20]))
        return 1
    print(f"CHECK OK: {len(voci)} voci, ordine per iscritti e nome, "
          f"{sum(1 for v in voci if v.get('image'))} immagini con provenienza")
    return 0


def comando_aggiorna(oggi: dt.date, paesi_scelti: list[str] | None, max_ricerche: int, usa_cache: bool,
                     transport=None) -> int:
    chiave = os.environ.get("YOUTUBE_API_KEY", "").strip()
    if not chiave:
        print("Serve YOUTUBE_API_KEY nell'ambiente (mai in argv, mai nei file).", file=sys.stderr)
        return 2
    api = Api(chiave, CACHE, oggi, usa_cache=usa_cache, transport=transport)
    doc = carica()
    voci = doc["entries"]
    per_id = {v["id"]: v for v in voci}
    per_handle: dict[str, dict] = {}  # handle originato -> voce; il minuscolo serve solo a non ripeterlo
    visti_handle: set[str] = set()
    per_canale_api: dict[str, dict] = {}
    per_nome_api: dict[str, str] = {}
    for voce in voci:
        for canale in voce["channels"]:
            if canale["type"] == "youtube" and (handle := handle_da_url(canale["url"])):
                if handle.casefold() not in visti_handle:
                    per_handle[handle] = voce
                    visti_handle.add(handle.casefold())
                break
    motivo_fuori: list[dict] = []
    passati: set[str] = set()
    riletti_ok = 0
    per_url: dict[str, dict] = {}
    for voce in voci:
        for canale in voce["channels"]:
            if canale["type"] == "youtube":
                per_url[canale["url"].rstrip("/").casefold()] = voce

    # 1) Riletti: le schede esistenti con un canale YouTube si rileggono per handle.
    for handle, voce in sorted(per_handle.items()):
        canale = api.canale_per_handle(handle)
        if canale is None:
            motivo_fuori.append({"id": voce["id"], "motivo": "handle non trovato alla rilettura"})
            continue
        statistiche = canale.get("statistics", {})
        per_canale_api[canale["id"]] = canale
        per_nome_api[voce["id"]] = canale["id"]
        playlist = canale.get("contentDetails", {}).get("relatedPlaylists", {}).get("uploads", "")
        ultimo = api.ultimo_contenuto(playlist) if playlist else None
        url = url_canale(canale.get("snippet", {}).get("customUrl"), canale["id"])
        iscritti = int(statistiche.get("subscriberCount") or 0)
        if statistiche.get("hiddenSubscriberCount"):
            motivo_fuori.append({"id": voce["id"], "motivo": "contatore nascosto (resta l'ultima lettura)"})
            continue
        for canale_voce in voce["channels"]:
            if canale_voce["type"] != "youtube":
                continue
            canale_voce["url"] = url
            canale_voce["followers"] = iscritti
            canale_voce["followers_source"] = fonte_api(canale["id"])
            canale_voce["followers_checked_on"] = oggi.isoformat()
            if ultimo:
                canale_voce["last_content_on"] = ultimo
        snippet = canale.get("snippet", {})
        if snippet.get("country"):
            voce["country"] = snippet["country"]
            voce["country_source"] = fonte_api(canale["id"])
        voce["name"] = snippet.get("title", voce["name"])
        immagine = immagine_da(canale)
        if immagine:
            immagine["checked_on"] = oggi.isoformat()
            voce["image"] = immagine
        passati.add(voce["id"])
        riletti_ok += 1

    # 2) Ricerche per tema e per nome nei paesi scelti.
    piano: list[tuple[str, str, str]] = []
    for lingua, paesi in PAESI.items():
        for paese in paesi:
            if paesi_scelti and paese not in paesi_scelti:
                continue
            for domanda in RICERCHE[lingua]:
                piano.append((paese, lingua, domanda))
    for paese, nomi in PER_NOME.items():
        if paesi_scelti and paese not in paesi_scelti:
            continue
        lingua = next(l for l, ps in PAESI.items() if paese in ps)
        for nome in nomi:
            piano.append((paese, lingua, nome))

    candidati: dict[str, str] = {}
    for paese, lingua, domanda in piano:
        if api.ricerche_spese >= max_ricerche:
            motivo_fuori.append({"ricerca": domanda, "motivo": "tetto ricerche raggiunto"})
            break
        risultati = api.cerca(
            part="snippet", q=domanda, type="channel", regionCode=paese,
            relevanceLanguage="zh-Hans" if lingua == "zh" else "zh-Hant" if lingua == "zh-TW" else lingua,
            order="viewCount", maxResults="50",
        )
        for voce_ricerca in risultati.get("items", []):
            identificativo = voce_ricerca.get("id", {}).get("channelId")
            if identificativo:
                candidati.setdefault(identificativo, lingua)

    # 3) Dati completi dei candidati nuovi.
    id_nuovi = [i for i in candidati if i not in per_canale_api]
    per_paese_passati: dict[str | None, int] = {}
    limite_attivita = mesi_prima(oggi, MESI_ATTIVITA)
    for canale in api.canali(id_nuovi):
        statistiche = canale.get("statistics", {})
        snippet = canale.get("snippet", {})
        url = url_canale(snippet.get("customUrl"), canale["id"])
        if url.rstrip("/").casefold() in per_url:
            # Canale già in catalogo con un'altra URL: niente scheda doppia, resta quella verificata.
            continue
        iscritti = int(statistiche.get("subscriberCount") or 0)
        se_non_passa = {}
        if statistiche.get("hiddenSubscriberCount"):
            se_non_passa = {"motivo": "contatore nascosto"}
        elif iscritti <= MIN_SEGUACI:
            se_non_passa = {"motivo": f"sotto la soglia ({iscritti})"}
        else:
            argomenti = argomenti_del(canale)
            if not argomenti:
                se_non_passa = {"motivo": "fuori argomento"}
        playlist = canale.get("contentDetails", {}).get("relatedPlaylists", {}).get("uploads", "")
        ultimo = api.ultimo_contenuto(playlist) if playlist and not se_non_passa else None
        if not se_non_passa and (ultimo is None or dt.date.fromisoformat(ultimo) < limite_attivita):
            se_non_passa = {"motivo": f"non attivo da 6 mesi (ultimo {ultimo})"}
        if se_non_passa:
            motivo_fuori.append({"canale": snippet.get("title", canale["id"]), **se_non_passa})
            continue
        lingua_ricerca = candidati[canale["id"]]
        lingua_codice = lingua_del(canale, "zh" if lingua_ricerca.startswith("zh") else lingua_ricerca[:2].lower())
        argomenti = argomenti_del(canale)
        nome = snippet.get("title", "")
        base = slug(nome)
        if not re.findall(r"[a-z0-9]+", togli_accenti(nome).lower()):
            # Nome senza parole ascii (per es. tutto cirillico): la coda dell'id canale lo distingue.
            base = f"canale-{canale['id'][-8:].lower()}"
        identificativo = f"creator-{base}"
        contatore = 2
        while identificativo in per_id:
            identificativo = f"creator-{base}-{contatore}"
            contatore += 1
        voce_nuova = {
            "id": identificativo,
            "name": nome,
            "channels": [{
                "type": "youtube",
                "url": url_canale(snippet.get("customUrl"), canale["id"]),
                "followers": iscritti,
                "followers_source": fonte_api(canale["id"]),
                "followers_checked_on": oggi.isoformat(),
                "last_content_on": ultimo,
            }],
            "country": snippet.get("country") or None,
            "country_source": fonte_api(canale["id"]) if snippet.get("country") else None,
            "languages": lingua_codice,
            "content_types": ["youtube"],
            "topics": argomenti,
            "level": livello_del(canale),
            "description": descrizione_da(nome, argomenti, lingua_codice[0]),
            "image": None,
        }
        immagine = immagine_da(canale)
        if immagine:
            immagine["checked_on"] = oggi.isoformat()
            voce_nuova["image"] = immagine
        voci.append(voce_nuova)
        per_id[identificativo] = voce_nuova
        passati.add(identificativo)
        per_paese_passati[voce_nuova["country"]] = per_paese_passati.get(voce_nuova["country"], 0) + 1

    # 4) Scrittura: stesso ordine sempre (iscritti decrescente, poi nome) e stesso formato.
    doc["entries"] = ordina(voci)
    doc["checked_on"] = oggi.isoformat()
    DATI.write_text(json.dumps(doc, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    per_paese_totale: dict[str, int] = {}
    per_paese_mancanti: dict[str, int] = {}
    for voce in doc["entries"]:
        chiave = voce.get("country") or "non dichiarato"
        per_paese_totale[chiave] = per_paese_totale.get(chiave, 0) + 1
    rapporto = {
        "giorno": oggi.isoformat(),
        "voci": len(doc["entries"]),
        "riletti": riletti_ok,
        "nuovi": sum(per_paese_passati.values()),
        "per_paese": per_paese_totale,
        "sotto_quota_50": sorted(
            [(p, n) for p, n in per_paese_totale.items() if p != "non dichiarato" and n < CARTELLA_PAESI],
            key=lambda riga: riga[1],
        ),
        "fuori": motivo_fuori,
        "unita": api.unita_spese,
        "ricerche": api.ricerche_spese,
    }
    REPORT.write_text(json.dumps(rapporto, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"Scritte {len(doc['entries'])} voci ({riletti_ok} rilette, {rapporto['nuovi']} nuove); "
          f"ricerche {api.ricerche_spese}, unità {api.unita_spese}. Report: {REPORT}")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--piano", action="store_true", help="stampa le ricerche previste")
    parser.add_argument("--check", action="store_true", help="controlla creator.json (ordine e immagini)")
    parser.add_argument("--aggiorna", action="store_true", help="rilegge i canali e riscrive creator.json")
    parser.add_argument("--paesi", default="", help="limita --aggiorna a questi paesi (es. IT,DE)")
    parser.add_argument("--max-ricerche", type=int, default=90, help="tetto search.list per giro")
    parser.add_argument("--nocache", action="store_true", help="ignora la cache delle risposte")
    argomenti = parser.parse_args()
    if argomenti.piano:
        comando_piano()
        return 0
    if argomenti.check:
        return comando_check()
    if argomenti.aggiorna:
        paesi = [p.strip().upper() for p in argomenti.paesi.split(",") if p.strip()]
        return comando_aggiorna(dt.date.today(), paesi, argomenti.max_ricerche, not argomenti.nocache,
                                transport=_leggi_url)
    parser.print_help()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
