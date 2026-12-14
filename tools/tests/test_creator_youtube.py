"""Lo script della sezione Creator (#433) girato contro un'API finta: nessuna rete.

    python3 -m unittest tools.tests.test_creator_youtube  (da radice)
"""
import datetime as dt
import importlib.util
import json
import os
import sys
import tempfile
import unittest
import urllib.parse
from pathlib import Path

PERCORSO = Path(__file__).resolve().parents[1] / "creator_youtube.py"
spec = importlib.util.spec_from_file_location("creator_youtube", PERCORSO)
cy = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cy)

OGGI = dt.date(2026, 12, 8)


def canale(identificativo, titolo, handle, *, iscritti, attivo_giorni_fa, paese=None,
           descrizione="", nascosto=False, lingua_audio=None):
    snippet = {
        "title": titolo,
        "description": descrizione,
        "customUrl": f"@{handle}",
        "country": paese,
        "thumbnails": {"default": {"url": f"https://yt3.googleusercontent.com/{identificativo}=s88"},
                       "medium": {"url": f"https://yt3.googleusercontent.com/{identificativo}=s240"},
                       "high": {"url": f"https://yt3.googleusercontent.com/{identificativo}=s800"}},
    }
    if lingua_audio:
        snippet["defaultAudioLanguage"] = lingua_audio
    statistiche = {"subscriberCount": str(iscritti), "videoCount": "100", "viewCount": "1000"}
    if nascosto:
        statistiche["hiddenSubscriberCount"] = True
    ultimo = (OGGI - dt.timedelta(days=attivo_giorni_fa)).isoformat()
    return {
        "id": identificativo,
        "snippet": snippet,
        "statistics": statistiche,
        "contentDetails": {"relatedPlaylists": {"uploads": "UU" + identificativo}},
        "_ultimo": ultimo,
    }


CANALI = [
    canale("UCsimone", "Simone Rizzo", "SimoneRizzoAI", iscritti=12_345, attivo_giorni_fa=5,
           paese="IT", descrizione="AI e automazioni: agenti e n8n per lavorare meglio.", lingua_audio="it"),
    canale("UClento", "Canale Lento", "Lento", iscritti=20_000, attivo_giorni_fa=240,
           paese="IT", descrizione="agenti e automazioni con l'AI"),
    canale("UCpiccolo", "Piccolo", "Piccolo", iscritti=3_000, attivo_giorni_fa=2, paese="IT"),
    canale("UCfuoritema", "Fuori Tema", "FuoriTema", iscritti=50_000, attivo_giorni_fa=3,
           paese="IT", descrizione="cucina e ricette tradizionali"),
    canale("UCadam", "Adam Test", "AdamTest", iscritti=250_123, attivo_giorni_fa=10,
           paese="US", descrizione="AI agents and business", lingua_audio="en"),
    canale("UCnasconde", "Nasconde", "Nasconde", iscritti=99_999, attivo_giorni_fa=1,
           paese="IT", nascosto=True, descrizione="ai news"),
    canale("UCkuka", "Robot Group", "RobotGroup", iscritti=201_000, attivo_giorni_fa=5,
           paese="DE",
           descrizione="The Robot Group YouTube Channel is maintained by Robot SE & Co. KGaA. "
                       "As a global leader in intelligent automation we offer robots and AI-driven systems."),
    canale("UCsenzaulingua", "Foglia News", "FogliaNews", iscritti=30_000, attivo_giorni_fa=10,
           paese=None, descrizione="weekly news about AI tools and software"),
    canale("UCitaliano", "Voce Nuova", "VoceNuova", iscritti=25_000, attivo_giorni_fa=10,
           paese=None, descrizione="Tutto sull'intelligenza artificiale per le aziende, con esempi e novità"),
]
PER_ID = {c["id"]: c for c in CANALI}
PER_HANDLE = {c["snippet"]["customUrl"].lstrip("@"): c for c in CANALI}


def trasporto(url: str) -> bytes:
    pezzi = urllib.parse.urlsplit(url)
    parametri = {k: v[0] for k, v in urllib.parse.parse_qs(pezzi.query).items()}
    metodo = pezzi.path.rsplit("/", 1)[-1]
    if metodo == "search":
        trovati = [c for c in CANALI if c["snippet"]["country"] == parametri.get("regionCode") or parametri.get("regionCode") == "IT"]
        if parametri.get("q") == "Simone Rizzo":
            trovati = [PER_HANDLE["SimoneRizzoAI"]]
        else:
            trovati = [PER_HANDLE["Piccolo"], PER_HANDLE["Lento"], PER_HANDLE["FuoriTema"],
                       PER_HANDLE["AdamTest"], PER_HANDLE["RobotGroup"], PER_HANDLE["FogliaNews"], PER_HANDLE["VoceNuova"]]
        return json.dumps({"items": [{"id": {"channelId": c["id"]}, "snippet": {"title": c["snippet"]["title"]}} for c in trovati]}).encode()
    if metodo == "channels":
        if "forHandle" in parametri:
            canale_trovato = PER_HANDLE.get(parametri["forHandle"].lstrip("@"))
        elif "forUsername" in parametri:
            canale_trovato = PER_HANDLE.get(parametri["forUsername"].lstrip("@"))
        else:
            canale_trovato = None
            voci = [PER_ID[i] for i in parametri["id"].split(",") if i in PER_ID]
            return json.dumps({"items": [{k: v for k, v in c.items() if not k.startswith("_")} for c in voci]}).encode()
        return json.dumps({"items": ([{k: v for k, v in canale_trovato.items() if not k.startswith("_")}] if canale_trovato else [])}).encode()
    if metodo == "playlistItems":
        identificativo = parametri["playlistId"][2:]
        canale_trovato = PER_ID.get(identificativo)
        if canale_trovato is None:
            return json.dumps({"items": []}).encode()
        return json.dumps({"items": [{"snippet": {"publishedAt": canale_trovato["_ultimo"] + "T10:00:00Z"}}]}).encode()
    raise AssertionError(f"chiamata inattesa: {metodo} {parametri}")


def catalogo_di_partenza():
    return {
        "format": 1,
        "checked_on": "2026-11-30",
        "criteria": {
            "min_followers_exclusive": 10000,
            "max_inactivity_months": 6,
            "public_only": True,
            "note": {"it": "x", "en": "x"},
        },
        "sources": ["prova"],
        "entries": [
            {
                "id": "creator-adam-test",
                "name": "Adam Test",
                "channels": [{
                    "type": "youtube",
                    "url": "https://www.youtube.com/@AdamTest",
                    "followers": 243_000,
                    "followers_source": "https://vidiq.com/youtube-stats/channel/@AdamTest/",
                    "followers_checked_on": "2026-11-30",
                    "last_content_on": "2026-11-01",
                }],
                "country": None,
                "country_source": None,
                "languages": ["en"],
                "content_types": ["youtube"],
                "topics": ["agenti", "business"],
                "level": "intermedio",
                "description": {"it": "Adam Test: agenti e business.", "en": "Adam Test: agents and business."},
            },
            {
                "id": "creator-nasconde",
                "name": "Nasconde",
                "channels": [{
                    "type": "youtube",
                    "url": "https://www.youtube.com/@Nasconde",
                    "followers": 80_000,
                    "followers_source": "https://vidiq.com/youtube-stats/channel/@Nasconde/",
                    "followers_checked_on": "2026-11-30",
                    "last_content_on": "2026-11-20",
                }],
                "country": None,
                "country_source": None,
                "languages": ["it"],
                "content_types": ["youtube"],
                "topics": ["strumenti-notizie"],
                "level": "intermedio",
                "description": {"it": "Nasconde: notizie AI.", "en": "Nasconde: AI news."},
            },
            {
                "id": "creator-solo-newsletter",
                "name": "Solo Newsletter",
                "channels": [{
                    "type": "newsletter",
                    "url": "https://solonewsletter.example/abbonati",
                    "followers": 30_000,
                    "followers_source": "https://solonewsletter.example/infatti",
                    "followers_checked_on": "2026-11-30",
                    "last_content_on": "2026-12-01",
                }],
                "country": None,
                "country_source": None,
                "languages": ["en"],
                "content_types": ["newsletter"],
                "topics": ["strumenti-notizie"],
                "level": "intermedio",
                "description": {"it": "Solo Newsletter: notizie AI.", "en": "Solo Newsletter: AI news."},
            },
        ],
    }


class TestCreatorYoutube(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.cartella = tempfile.TemporaryDirectory()
        cls.radice = Path(cls.cartella.name)
        cls.dati = cls.radice / "creator.json"
        cls.cache = cls.radice / "cache"
        cls.report = cls.radice / "report.json"
        cls.dati.write_text(json.dumps(catalogo_di_partenza(), ensure_ascii=False), encoding="utf-8")
        cls.backup = {nome: getattr(cy, nome) for nome in ("DATI", "REPORT", "CACHE", "PAESI", "RICERCHE", "PER_NOME")}
        cy.DATI, cy.REPORT, cy.CACHE = cls.dati, cls.report, cls.cache
        cy.PAESI = {"it": ["IT"]}
        cy.RICERCHE = {"it": ["intelligenza artificiale"]}
        cy.PER_NOME = {"IT": ["Simone Rizzo"]}
        cls.chiave_vecchia = os.environ.pop("YOUTUBE_API_KEY", None)
        os.environ["YOUTUBE_API_KEY"] = "AIza" + "x" * 35

    @classmethod
    def tearDownClass(cls):
        for nome, valore in cls.backup.items():
            setattr(cy, nome, valore)
        if cls.chiave_vecchia is None:
            os.environ.pop("YOUTUBE_API_KEY", None)
        else:
            os.environ["YOUTUBE_API_KEY"] = cls.chiave_vecchia
        cls.cartella.cleanup()

    def aggiorna(self):
        codice = cy.comando_aggiorna(OGGI, [], 90, True, transport=trasporto)
        self.assertEqual(codice, 0)
        return json.loads(self.dati.read_text(encoding="utf-8")), json.loads(self.report.read_text(encoding="utf-8"))

    def test_giro_completo_con_api_finta(self):
        doc, report = self.aggiorna()
        voci = {v["id"]: v for v in doc["entries"]}
        # Adam rilegge: numero nuovo, fonte API, paese aggiunto, immagine con provenienza.
        adam = voci["creator-adam-test"]
        canale_yt = adam["channels"][0]
        self.assertEqual(canale_yt["followers"], 250_123)
        self.assertTrue(canale_yt["followers_source"].startswith("https://www.googleapis.com/youtube/v3/channels?"))
        self.assertEqual(canale_yt["followers_checked_on"], "2026-12-08")
        self.assertEqual(adam["country"], "US")
        self.assertTrue(adam["country_source"].startswith("https://www.googleapis.com/"))
        self.assertEqual(adam["image"]["url"], "https://yt3.googleusercontent.com/UCadam=s800")
        self.assertEqual(adam["image"]["checked_on"], "2026-12-08")
        self.assertTrue(adam["image"]["source"].startswith("https://www.googleapis.com/"))
        # I campi editoriali verificati restano.
        self.assertEqual(adam["topics"], ["agenti", "business"])
        self.assertEqual(adam["level"], "intermedio")
        # Chi nasconde il contatore è un canale riletto che non passa (come i candidati nuovi): esce col motivo scritto.
        self.assertNotIn("creator-nasconde", voci)
        self.assertIn("contatore nascosto", json.dumps(report["fuori"], ensure_ascii=False))
        # La newsletter non viene toccata.
        self.assertNotIn("image", voci["creator-solo-newsletter"])
        self.assertEqual(voci["creator-solo-newsletter"]["channels"][0]["followers"], 30_000)
        # Simone Rizzo entra con nome esatto, argomenti dalle parole e descrizione dai dati.
        self.assertIn("creator-simone-rizzo", voci)
        simone = voci["creator-simone-rizzo"]
        self.assertEqual(simone["name"], "Simone Rizzo")
        self.assertEqual(simone["country"], "IT")
        self.assertEqual(simone["languages"], ["it"])
        self.assertIn("agenti", simone["topics"])
        self.assertIn("canale YouTube su", simone["description"]["it"])
        self.assertIn("in italiano", simone["description"]["it"])
        self.assertEqual(simone["channels"][0]["last_content_on"], "2026-12-03")
        # Chi resta fuori con il motivo scritto.
        self.assertNotIn("creator-canale-lento", voci)
        self.assertNotIn("creator-piccolo", voci)
        self.assertNotIn("creator-fuori-tema", voci)
        self.assertNotIn("creator-robot-group", voci)
        motivi = json.dumps(report["fuori"], ensure_ascii=False)
        self.assertIn("sotto la soglia", motivi)
        self.assertIn("non attivo da 6 mesi", motivi)
        self.assertIn("fuori argomento", motivi)
        self.assertIn("canale aziendale", motivi)
        # La lingua non dichiarata si legge dal testo del canale; se non si legge, il canale esce (#433).
        self.assertNotIn("creator-foglia-news", voci)
        self.assertIn("lingua non dichiarata", motivi)
        nuova = voci["creator-voce-nuova"]
        self.assertEqual(nuova["languages"], ["it"])
        self.assertIn(", in italiano", nuova["description"]["it"])
        # Nessuna scheda doppia per un canale già in catalogo.
        self.assertEqual([i for i in voci if voci[i]["name"] == "Adam Test"], ["creator-adam-test"])
        # Ordine del file: iscritti decrescente, poi nome.
        chiavi = [(-max(c["followers"] for c in v["channels"]), v["name"].casefold()) for v in doc["entries"]]
        self.assertEqual(chiavi, sorted(chiavi))
        # Il check dello script adesso passa.
        self.assertEqual(cy.comando_check(), 0)

    def test_quota_ricerche_finita_non_perde_il_giro(self):
        def senza_quota(url: str) -> bytes:
            if "/search?" in url:
                raise cy.ErroreApi("429 Too Many Requests: quotaExceeded")
            return trasporto(url)

        with tempfile.TemporaryDirectory() as vuota:
            vecchia = cy.CACHE
            cy.CACHE = Path(vuota)
            try:
                codice = cy.comando_aggiorna(OGGI, [], 90, True, transport=senza_quota)
            finally:
                cy.CACHE = vecchia
        self.assertEqual(codice, 0)
        report = json.loads(self.report.read_text(encoding="utf-8"))
        self.assertIn("quota ricerche del giorno finita", json.dumps(report["fuori"], ensure_ascii=False))
        # Le schede già in catalogo si sono rilette lo stesso.
        self.assertGreater(report["riletti"], 0)

    def test_la_cache_non_contiene_mai_la_chiave(self):
        self.aggiorna()
        for percorso in self.cache.glob("*.json"):
            testo = percorso.read_text(encoding="utf-8")
            self.assertNotIn("key=", testo)
            self.assertNotIn("AIza", testo)

    def test_la_cache_e_ridotta_e_porta_la_data_vera_della_lettura(self):
        with tempfile.TemporaryDirectory() as cartella:
            cache = Path(cartella)
            chiamate = []

            def rete(url):
                chiamate.append(url)
                return json.dumps({"items": [{"id": "UCx", "etag": "inutile", "kind": "inutile",
                                              "snippet": {"title": "X", "description": "d", "localized": {"title": "X"}},
                                              "statistics": {"subscriberCount": "1234", "viewCount": "9"},
                                              "contentDetails": {"relatedPlaylists": {"uploads": "UUx", "likes": ""}}}]}).encode()

            api = cy.Api("chiave-finta", cache, OGGI, transport=rete)
            api.canali(["UCx"])
            salvato = json.loads(next(cache.glob("*.json")).read_text(encoding="utf-8"))["risposta"]["items"][0]
            self.assertNotIn("etag", salvato)  # la cache tiene solo i campi che la scheda usa
            self.assertNotIn("viewCount", salvato["statistics"])
            self.assertNotIn("localized", salvato["snippet"])
            # Una risposta di 3 giorni fa si riusa ma porta la sua data, non quella di oggi.
            file = next(cache.glob("*.json"))
            riga = json.loads(file.read_text(encoding="utf-8"))
            riga["salvato_il"] = (OGGI - dt.timedelta(days=3)).isoformat()
            file.write_text(json.dumps(riga), encoding="utf-8")
            riletto = cy.Api("chiave-finta", cache, OGGI, transport=rete).canali(["UCx"])
            self.assertEqual(riletto[0]["_letto_il"], "2026-12-05")
            self.assertEqual(len(chiamate), 1)
            # Una risposta più vecchia della scadenza si rilegge: non sembra nuova.
            riga["salvato_il"] = (OGGI - dt.timedelta(days=cy.SCADENZA_CACHE_GIORNI + 1)).isoformat()
            file.write_text(json.dumps(riga), encoding="utf-8")
            scaduto = cy.Api("chiave-finta", cache, OGGI, transport=rete).canali(["UCx"])
            self.assertEqual(scaduto[0]["_letto_il"], "2026-12-08")
            self.assertEqual(len(chiamate), 2)

    def test_senza_chiave_non_parte(self):
        os.environ.pop("YOUTUBE_API_KEY")
        try:
            self.assertEqual(cy.comando_aggiorna(OGGI, [], 90, True, transport=trasporto), 2)
        finally:
            os.environ["YOUTUBE_API_KEY"] = "AIza" + "x" * 35

    def test_funzioni_pure(self):
        self.assertEqual(cy.slug("Simone Rizzo Jr."), "simone-rizzo-jr")
        self.assertEqual(cy.handle_da_url("https://www.youtube.com/@Foo"), "Foo")
        self.assertIsNone(cy.handle_da_url("https://example.com/foo"))
        self.assertEqual(cy.mesi_prima(dt.date(2026, 12, 8), 6), dt.date(2026, 6, 8))
        self.assertEqual(cy.url_canale("@Foo", "UC1"), "https://www.youtube.com/@Foo")
        self.assertEqual(cy.url_canale(None, "UC1"), "https://www.youtube.com/channel/UC1")
        voci = [
            {"name": "B", "channels": [{"followers": 10}]},
            {"name": "a", "channels": [{"followers": 10}]},
            {"name": "C", "channels": [{"followers": 20}]},
        ]
        self.assertEqual([v["name"] for v in cy.ordina(voci)], ["C", "a", "B"])


if __name__ == "__main__":
    unittest.main()


# --- Revisione della PR #494: un test per ogni difetto ---------------------------------------

def giro_isolato(carte, canali, ricerche, errori=None, oggi=OGGI, username=None, **opzioni):
    """Un giro intero in una cartella nuova. carte: voci già nel file; canali: i canali dell'API finta;
    ricerche: {testo della ricerca: [id canale]}; errori: {metodo: ErroreApi da alzare}."""
    per_id = {c["id"]: c for c in canali}
    per_handle = {c["snippet"]["customUrl"].lstrip("@"): c for c in canali}
    errori = errori or {}
    chiamate: list[str] = []

    def rete(url: str) -> bytes:
        pezzi = urllib.parse.urlsplit(url)
        parametri = {k: v[0] for k, v in urllib.parse.parse_qs(pezzi.query).items()}
        metodo = pezzi.path.rsplit("/", 1)[-1]
        chiamate.append(metodo + ":" + ",".join(f"{k}={v}" for k, v in sorted(parametri.items()) if k != "key"))
        if metodo in errori and errori[metodo](parametri):
            raise errori[metodo](parametri)
        pulito = lambda c: {k: v for k, v in c.items() if not k.startswith("_")}
        if metodo == "search":
            ids = ricerche.get(parametri["q"], [])
            return json.dumps({"items": [{"id": {"channelId": i}, "snippet": {"title": per_id[i]["snippet"]["title"]}} for i in ids]}).encode()
        if metodo == "channels":
            if "forHandle" in parametri:
                trovato = per_handle.get(parametri["forHandle"].lstrip("@"))
                return json.dumps({"items": [pulito(trovato)] if trovato else []}).encode()
            if "forUsername" in parametri:
                trovato = per_id.get((username or {}).get(parametri["forUsername"]))
                return json.dumps({"items": [pulito(trovato)] if trovato else []}).encode()
            return json.dumps({"items": [pulito(per_id[i]) for i in parametri["id"].split(",") if i in per_id]}).encode()
        if metodo == "playlistItems":
            trovato = per_id.get(parametri["playlistId"][2:])
            if trovato is None:
                return json.dumps({"items": []}).encode()
            return json.dumps({"items": [{"snippet": {"publishedAt": trovato["_ultimo"] + "T10:00:00Z"}}]}).encode()
        raise AssertionError(metodo)

    with tempfile.TemporaryDirectory() as cartella:
        radice = Path(cartella)
        base = catalogo_di_partenza()
        base["entries"] = carte
        (radice / "creator.json").write_text(json.dumps(base, ensure_ascii=False), encoding="utf-8")
        salvati = {n: getattr(cy, n) for n in ("DATI", "REPORT", "CACHE", "PAESI", "RICERCHE", "PER_NOME")}
        cy.DATI, cy.REPORT, cy.CACHE = radice / "creator.json", radice / "report.json", radice / "cache"
        cy.PAESI, cy.RICERCHE, cy.PER_NOME = {"it": ["IT"]}, {"it": list(ricerche)[:1] or ["x"]}, {}
        cy.PER_NOME = {"IT": list(ricerche)[1:]}
        chiave_vecchia = os.environ.get("YOUTUBE_API_KEY")
        os.environ["YOUTUBE_API_KEY"] = "AIza" + "x" * 35
        try:
            codice = cy.comando_aggiorna(oggi, [], 90, True, transport=rete, **opzioni)
            doc = json.loads(cy.DATI.read_text(encoding="utf-8"))
            report = json.loads(cy.REPORT.read_text(encoding="utf-8"))
            residui = sorted(p.name for p in radice.iterdir() if p.name.endswith(".tmp"))
        finally:
            for n, v in salvati.items():
                setattr(cy, n, v)
            if chiave_vecchia is None:
                os.environ.pop("YOUTUBE_API_KEY", None)
            else:
                os.environ["YOUTUBE_API_KEY"] = chiave_vecchia
    assert codice == 0
    return doc, report, chiamate, residui


def scheda(identificativo, nome, canali_yt, *, paese=None, fonte_paese=None):
    return {
        "id": identificativo, "name": nome, "channels": canali_yt,
        "country": paese, "country_source": fonte_paese, "languages": ["en"],
        "content_types": ["youtube"], "topics": ["agenti"], "level": "intermedio",
        "description": {"it": f"{nome}: agenti.", "en": f"{nome}: agents."},
    }


def canale_yt(url, iscritti=50_000, ultimo="2026-11-20"):
    return {"type": "youtube", "url": url, "followers": iscritti,
            "followers_source": "https://vidiq.com/x", "followers_checked_on": "2026-11-30",
            "last_content_on": ultimo}


def errore_http(codice, ragione, corpo):
    import io
    import urllib.error
    return urllib.error.HTTPError("https://www.googleapis.com/youtube/v3/search", codice, ragione, {}, io.BytesIO(json.dumps(corpo).encode()))


class TestRevisione494(unittest.TestCase):
    def test_1_quota_403_e_429_si_riconoscono_e_il_giro_si_scrive(self):
        from unittest import mock
        # La rete vera: HTTP 403 con reason quotaExceeded (anche con il motivo oltre i 300 caratteri) e HTTP 429.
        lungo = {"error": {"code": 403, "message": "x" * 400,
                           "errors": [{"domain": "youtube.quota", "reason": "quotaExceeded"}]}}
        for codice, ragione, corpo in ((403, "Forbidden", lungo), (429, "Too Many Requests", {"error": {"code": 429}}),
                                       (403, "Forbidden", {"error": {"errors": [{"reason": "dailyLimitExceeded"}]}}),
                                       (403, "Forbidden", {"error": {"errors": [{"reason": "rateLimitExceeded"}]}})):
            with mock.patch("urllib.request.urlopen", side_effect=errore_http(codice, ragione, corpo)):
                with self.assertRaises(cy.QuotaFinita):
                    cy._leggi_url("https://www.googleapis.com/youtube/v3/search?key=AIza" + "x" * 35)
        # Un 403 che non è quota (chiave sbagliata) resta un errore normale e non si scambia per fine quota.
        with mock.patch("urllib.request.urlopen", side_effect=errore_http(403, "Forbidden", {"error": {"errors": [{"reason": "forbidden"}]}})):
            with self.assertRaises(cy.ErroreApi) as ctx:
                cy._leggi_url("https://www.googleapis.com/youtube/v3/search?key=AIza" + "x" * 35)
            self.assertNotIsInstance(ctx.exception, cy.QuotaFinita)

        # Giro con candidati già trovati: la prima ricerca va, la seconda (per nome) finisce la quota con 403.
        canali = [canale("UCnuovo", "Nuovo Creator", "NuovoCreator", iscritti=40_000, attivo_giorni_fa=3, paese="IT",
                         descrizione="Tutto sull'intelligenza artificiale per le aziende, con esempi e novità")]
        quota = lambda p: cy.ErroreApi("403 Forbidden: {\"reason\": \"quotaExceeded\"}") if p.get("q") == "per nome" else None
        doc, report, _, residui = giro_isolato([], canali, {"ia": ["UCnuovo"], "per nome": []}, errori={"search": quota})
        self.assertIn("creator-nuovo-creator", {v["id"] for v in doc["entries"]})
        self.assertFalse(report["completo"])
        self.assertIn("quota ricerche del giorno finita", json.dumps(report["fuori"]))
        self.assertEqual(residui, [])

    def test_1_quota_nelle_altre_chiamate_fuori_dal_try(self):
        canali = [canale("UCuno", "Uno", "Uno", iscritti=40_000, attivo_giorni_fa=3, paese="IT",
                         descrizione="Tutto sull'intelligenza artificiale per le aziende, con esempi e novità"),
                  canale("UCdue", "Due", "Due", iscritti=40_000, attivo_giorni_fa=3, paese="IT",
                         descrizione="Tutto sull'intelligenza artificiale per le aziende, con esempi e novità")]
        carta = scheda("creator-vecchia", "Vecchia", [canale_yt("https://www.youtube.com/@Uno")])
        for metodo, filtro in (("channels", lambda p: "forHandle" in p), ("playlistItems", lambda p: True)):
            errore = lambda p, filtro=filtro: cy.ErroreApi("403 Forbidden: quotaExceeded") if filtro(p) else None
            doc, report, _, _ = giro_isolato([carta], canali, {"ia": ["UCdue"]}, errori={metodo: errore})
            self.assertFalse(report["completo"], metodo)
            self.assertEqual(doc["checked_on"], "2026-11-30", metodo)  # un giro parziale non si dichiara di oggi
            self.assertIn("creator-vecchia", {v["id"] for v in doc["entries"]})

    def test_1_candidati_trovati_prima_della_quota_finiscono_nel_file(self):
        canali = [canale("UCuno", "Uno", "Uno", iscritti=40_000, attivo_giorni_fa=3, paese="IT",
                         descrizione="Tutto sull'intelligenza artificiale per le aziende, con esempi e novità"),
                  canale("UCdue", "Due", "Due", iscritti=40_000, attivo_giorni_fa=3, paese="IT",
                         descrizione="Tutto sull'intelligenza artificiale per le aziende, con esempi e novità")]
        # Il primo candidato si legge, alla seconda lettura delle attività la quota finisce.
        stato = {"n": 0}

        def quota_al_secondo(parametri):
            stato["n"] += 1
            return cy.ErroreApi("429 Too Many Requests: quota") if stato["n"] >= 2 else None

        doc, report, _, _ = giro_isolato([], canali, {"ia": ["UCuno", "UCdue"]}, errori={"playlistItems": quota_al_secondo})
        nomi = {v["name"] for v in doc["entries"]}
        self.assertIn("Uno", nomi)  # già valutato prima della quota
        self.assertFalse(report["completo"])

    def test_2_scrittura_atomica_e_giro_completo_con_data_di_oggi(self):
        from unittest import mock
        canali = [canale("UCuno", "Uno", "Uno", iscritti=40_000, attivo_giorni_fa=3, paese="IT",
                         descrizione="Tutto sull'intelligenza artificiale per le aziende, con esempi e novità")]
        carta = scheda("creator-uno", "Uno", [canale_yt("https://www.youtube.com/@Uno")])
        doc, report, _, residui = giro_isolato([carta], canali, {"ia": []})
        self.assertEqual(doc["checked_on"], OGGI.isoformat())  # giro completo
        self.assertTrue(report["completo"])
        self.assertEqual(residui, [])
        # Se la sostituzione fallisce, il file di prima resta com'era e il temporaneo sparisce.
        with tempfile.TemporaryDirectory() as cartella:
            file = Path(cartella) / "creator.json"
            file.write_text("{\"vecchio\": true}\n", encoding="utf-8")
            with mock.patch("os.replace", side_effect=OSError("disco pieno")):
                with self.assertRaises(OSError):
                    cy.scrivi_atomico(file, "{\"nuovo\": true}\n")
            self.assertEqual(file.read_text(encoding="utf-8"), "{\"vecchio\": true}\n")
            self.assertEqual([p.name for p in Path(cartella).iterdir()], ["creator.json"])
            cy.scrivi_atomico(file, "{\"nuovo\": true}\n")
            self.assertEqual(file.read_text(encoding="utf-8"), "{\"nuovo\": true}\n")

    def test_3_piu_canali_youtube_nella_stessa_scheda_ognuno_coi_suoi_dati(self):
        canali = [canale("UCmain", "Main", "Main", iscritti=300_000, attivo_giorni_fa=3, paese="US", descrizione="AI agents"),
                  canale("UCclips", "Clips", "Clips", iscritti=45_000, attivo_giorni_fa=9, paese="US", descrizione="AI clips")]
        carta = scheda("creator-main", "Main", [canale_yt("https://www.youtube.com/@Main", 1), canale_yt("https://www.youtube.com/@Clips", 2)])
        doc, _, _, _ = giro_isolato([carta], canali, {"ia": []})
        voce = next(v for v in doc["entries"] if v["id"] == "creator-main")
        per_url = {c["url"]: c for c in voce["channels"]}
        self.assertEqual(set(per_url), {"https://www.youtube.com/@Main", "https://www.youtube.com/@Clips"})
        self.assertEqual(per_url["https://www.youtube.com/@Main"]["followers"], 300_000)
        self.assertEqual(per_url["https://www.youtube.com/@Clips"]["followers"], 45_000)
        self.assertIn("UCclips", per_url["https://www.youtube.com/@Clips"]["followers_source"])
        self.assertEqual(len([v for v in doc["entries"] if v["name"] in ("Main", "Clips")]), 1)

    def test_4_url_channel_uc_letti_con_id_e_niente_scheda_doppia(self):
        canali = [canale("UCabcdefghijklmnopqrstuv", "Senza Handle", "SenzaHandle", iscritti=70_000, attivo_giorni_fa=4, paese="IT", descrizione="AI e automazioni")]
        carta = scheda("creator-senza-handle", "Senza Handle", [canale_yt("https://www.youtube.com/channel/UCabcdefghijklmnopqrstuv", 12_000)])
        doc, _, chiamate, _ = giro_isolato([carta], canali, {"ia": ["UCabcdefghijklmnopqrstuv"]})
        self.assertTrue(any(c.startswith("channels:") and "id=UCabcdefghijklmnopqrstuv" in c and "forHandle" not in c for c in chiamate))
        voce = next(v for v in doc["entries"] if v["id"] == "creator-senza-handle")
        self.assertEqual(voce["channels"][0]["followers"], 70_000)
        self.assertEqual(len([v for v in doc["entries"] if v["name"] == "Senza Handle"]), 1)

    def test_5_la_rilettura_applica_soglia_e_attivita(self):
        canali = [canale("UCcalato", "Calato", "Calato", iscritti=8_000, attivo_giorni_fa=3, paese="IT", descrizione="AI"),
                  canale("UCfermo", "Fermo", "Fermo", iscritti=90_000, attivo_giorni_fa=250, paese="IT", descrizione="AI"),
                  canale("UCbene", "Bene", "Bene", iscritti=90_000, attivo_giorni_fa=20, paese="IT", descrizione="AI")]
        carte = [scheda(f"creator-{n.lower()}", n, [canale_yt(f"https://www.youtube.com/@{n}")]) for n in ("Calato", "Fermo", "Bene")]
        doc, report, _, _ = giro_isolato(carte, canali, {"ia": []})
        self.assertEqual({v["id"] for v in doc["entries"]}, {"creator-bene"})
        motivi = json.dumps(report["fuori"], ensure_ascii=False)
        self.assertIn("sotto la soglia (8000)", motivi)
        self.assertIn("non attivo da 6 mesi", motivi)

    def test_6_il_tema_vuole_parole_intere_legate_all_ai(self):
        generico = {"snippet": {"title": "Video Tutorial", "description": "Tool, news, learn and code every week. World War II. chair art."}}
        self.assertEqual(cy.argomenti_del(generico), ([], False))
        self.assertEqual(cy.argomenti_del({"snippet": {"title": "Chair art", "description": "II"}}), ([], False))
        self.assertNotEqual(cy.argomenti_del({"snippet": {"title": "Marco", "description": "AI per le aziende"}})[0], [])
        self.assertNotEqual(cy.argomenti_del({"snippet": {"title": "Kai", "description": "KI-Automatisierung mit n8n"}})[0], [])
        self.assertNotEqual(cy.argomenti_del({"snippet": {"title": "AI超元域", "description": "擅长大模型微调、AI智能体开发"}})[0], [])
        self.assertEqual(cy.argomenti_del({"snippet": {"title": "Kinder", "description": "Chair and rail"}}), ([], False))
        # Un canale fuori tema con tanti iscritti non entra in un giro intero.
        canali = [canale("UCww2", "World War II", "WW2", iscritti=500_000, attivo_giorni_fa=2, paese="US",
                         descrizione="Video tutorial, tool, news, learn and code. World War II history for you and your family.",
                         lingua_audio="en")]
        doc, report, _, _ = giro_isolato([], canali, {"ia": ["UCww2"]})
        self.assertEqual(doc["entries"], [])
        self.assertIn("fuori argomento", json.dumps(report["fuori"]))

    def test_7_il_rilevatore_legge_georgiano_e_bosniaco(self):
        self.assertEqual(cy.lingua_dal_testo("ხელოვნური ინტელექტი და ავტომატიზაცია ყველასთვის"), "ka")
        bosniaco = "Ovo je naš kanal o vještačkoj inteligenciji. Sve što možete naučiti, kako koristiti i šta je novo."
        self.assertEqual(cy.lingua_dal_testo(bosniaco), "bs")
        # E un canale che si presenta così entra, senza defaultAudioLanguage.
        canali = [canale("UCbos", "Kanal AI", "KanalAI", iscritti=30_000, attivo_giorni_fa=4, paese="BA", descrizione=bosniaco)]
        doc, _, _, _ = giro_isolato([], canali, {"ia": ["UCbos"]})
        self.assertEqual(doc["entries"][0]["languages"], ["bs"])

    def test_medio_il_paese_che_il_canale_non_dichiara_piu_esce(self):
        canali = [canale("UCsenza", "Senza", "Senza", iscritti=60_000, attivo_giorni_fa=3, paese=None, descrizione="AI agenti")]
        carta = scheda("creator-senza", "Senza", [canale_yt("https://www.youtube.com/@Senza")], paese="IT",
                       fonte_paese="https://www.googleapis.com/youtube/v3/channels?part=snippet&id=UCsenza")
        doc, _, _, _ = giro_isolato([carta], canali, {"ia": []})
        self.assertIsNone(doc["entries"][0]["country"])
        self.assertIsNone(doc["entries"][0]["country_source"])


# --- Seconda revisione della PR #494 ---------------------------------------------------------

DESCRIZIONE_AI = "Tutto sull'intelligenza artificiale per le aziende, con esempi e novità"


def con_playlist_vuota(c):
    c["contentDetails"] = {}
    return c


class TestRevisione494Seconda(unittest.TestCase):
    def test_1_le_sigle_corte_da_sole_non_bastano(self):
        for testo in ("Benvenuti ai tutorial di cucina", "Ele ia ao mercado todos os dias", "Ki mit tud a konyhában", "brand.ai"):
            self.assertEqual(cy.argomenti_del({"snippet": {"title": "Canale", "description": testo}}), ([], False), testo)
        for testo in ("AI Jason", "Aprendendo IA todo dia", "KI-Automatisierung", "intelligenza artificiale per tutti", "ChatGPT in 10 minuti"):
            self.assertNotEqual(cy.argomenti_del({"snippet": {"title": "Canale", "description": testo}})[0], [], testo)

    def test_1_una_scheda_generata_entrata_solo_con_la_sigla_esce_alla_rilettura(self):
        canali = [canale("UCcucina", "Cucina Facile", "CucinaFacile", iscritti=60_000, attivo_giorni_fa=3, paese="IT",
                         descrizione="Benvenuti ai tutorial di cucina", lingua_audio="it")]
        carta = scheda("creator-cucina-facile", "Cucina Facile", [canale_yt("https://www.youtube.com/@CucinaFacile")])
        carta["description"] = {"it": "Cucina Facile: canale YouTube su intelligenza artificiale, in italiano.",
                                "en": "Cucina Facile: YouTube channel about artificial intelligence, in Italian."}
        doc, report, _, _ = giro_isolato([carta], canali, {"ia": []})
        self.assertEqual(doc["entries"], [])
        self.assertIn("fuori argomento", json.dumps(report["fuori"]))

    def test_2_i_criteri_si_giudicano_sul_canale_youtube_non_sul_massimo(self):
        canali = [canale("UCpoco", "Poco", "Poco", iscritti=8_000, attivo_giorni_fa=3, paese="IT", descrizione="AI"),
                  canale("UCfermo2", "Fermo2", "Fermo2", iscritti=90_000, attivo_giorni_fa=900, paese="IT", descrizione="AI")]
        newsletter = {"type": "newsletter", "url": "https://n.example/x", "followers": 30_000,
                      "followers_source": "https://n.example/y", "followers_checked_on": "2026-11-30", "last_content_on": "2026-12-01"}
        carte = [scheda("creator-poco", "Poco", [canale_yt("https://www.youtube.com/@Poco"), newsletter]),
                 scheda("creator-fermo2", "Fermo2", [canale_yt("https://www.youtube.com/@Fermo2"), dict(newsletter)])]
        doc, report, _, _ = giro_isolato(carte, canali, {"ia": []})
        self.assertEqual(doc["entries"], [])
        motivi = json.dumps(report["fuori"])
        self.assertIn("sotto la soglia (8000)", motivi)
        self.assertIn("non attivo da 6 mesi", motivi)

    def test_3_playlist_assente_alla_rilettura_e_ultimo_contenuto_non_leggibile(self):
        canali = [con_playlist_vuota(canale("UCsenzap", "Senzap", "Senzap", iscritti=90_000, attivo_giorni_fa=3, paese="IT", descrizione="AI")),
                  canale("UCconp", "Conp", "Conp", iscritti=90_000, attivo_giorni_fa=3, paese="IT", descrizione="AI")]
        carte = [scheda("creator-senzap", "Senzap", [canale_yt("https://www.youtube.com/@Senzap")]),
                 scheda("creator-conp", "Conp", [canale_yt("https://www.youtube.com/@Conp")])]
        doc, report, _, _ = giro_isolato(carte, canali, {"ia": []})
        self.assertEqual([v["id"] for v in doc["entries"]], ["creator-conp"])
        self.assertIn("ultimo contenuto non leggibile", json.dumps(report["fuori"]))

    def test_4_un_handle_che_inizia_per_uc_resta_handle(self):
        self.assertEqual(cy.riferimento_canale("https://www.youtube.com/@UCL"), ("handle", "UCL"))
        self.assertEqual(cy.riferimento_canale("https://www.youtube.com/@UCDavis"), ("handle", "UCDavis"))
        self.assertEqual(cy.riferimento_canale("https://www.youtube.com/channel/UCabcdefghijklmnopqrstuv"),
                         ("id", "UCabcdefghijklmnopqrstuv"))
        self.assertIsNone(cy.riferimento_canale("https://www.youtube.com/channel/UCcorto"))
        self.assertEqual(cy.url_canale("@UCL", "UCabcdefghijklmnopqrstuv"), "https://www.youtube.com/@UCL")
        canali = [canale("UCrealeucl", "UCL", "UCL", iscritti=70_000, attivo_giorni_fa=3, paese="GB", descrizione="AI")]
        carta = scheda("creator-ucl", "UCL", [canale_yt("https://www.youtube.com/@UCL", 12_000)])
        doc, _, chiamate, _ = giro_isolato([carta], canali, {"ia": []})
        self.assertTrue(any("forHandle=UCL" in c for c in chiamate))
        self.assertEqual(doc["entries"][0]["channels"][0]["followers"], 70_000)
        self.assertEqual(doc["entries"][0]["channels"][0]["url"], "https://www.youtube.com/@UCL")

    def test_5_quota_sul_secondo_blocco_tiene_i_candidati_del_primo(self):
        canali = [canale(f"UCn{i:02d}", f"Nome{i:02d}", f"Nome{i:02d}", iscritti=40_000 + i, attivo_giorni_fa=3, paese="IT",
                         descrizione=DESCRIZIONE_AI) for i in range(51)]
        ids = [c["id"] for c in canali]
        quota = lambda p: cy.ErroreApi("403 Forbidden: quotaExceeded") if "UCn50" in p.get("id", "") else None
        doc, report, _, _ = giro_isolato([], canali, {"ia": ids}, errori={"channels": quota})
        self.assertEqual(len(doc["entries"]), 50)
        self.assertFalse(report["completo"])

    def test_6_cache_atomica_e_cache_illeggibile_ignorata(self):
        from unittest import mock
        with tempfile.TemporaryDirectory() as cartella:
            cache = Path(cartella) / "cache"
            rete = mock.Mock(return_value=json.dumps({"items": []}).encode())
            api = cy.Api("chiave-finta", cache, OGGI, transport=rete)
            api.canali(["UCx"])
            file = next(cache.glob("*.json"))
            # Un file monco (kill a metà scrittura) non fa cadere il giro: si rilegge dalla rete.
            file.write_text('{"url": "x", "salvato_il": "2026-12-0', encoding="utf-8")
            api2 = cy.Api("chiave-finta", cache, OGGI, transport=rete)
            self.assertEqual(api2.canali(["UCx"]), [])
            self.assertEqual(rete.call_count, 2)
            json.loads(file.read_text(encoding="utf-8"))  # ora è di nuovo un JSON intero
            # Se la scrittura fallisce a metà, il file resta intero e il giro continua.
            prima = file.read_text(encoding="utf-8")
            with mock.patch("os.replace", side_effect=OSError("disco pieno")):
                cy.Api("chiave-finta", cache, OGGI, usa_cache=True, transport=rete).canali(["UCy"])
            self.assertEqual(file.read_text(encoding="utf-8"), prima)
            self.assertEqual([p.name for p in cache.iterdir() if p.name.endswith(".tmp")], [])


class TestRevisione494Terza(unittest.TestCase):
    def test_il_canale_non_riletto_non_fa_uscire_la_scheda(self):
        # @MainMorto non esiste più (forHandle vuoto, numeri vecchi e fermi al 2020); @ClipsOk è riletto, attivo e sopra soglia.
        canali = [canale("UCclipsok", "ClipsOk", "ClipsOk", iscritti=90_000, attivo_giorni_fa=3, paese="IT", descrizione="AI")]
        carta = scheda("creator-main-morto", "MainMorto", [
            canale_yt("https://www.youtube.com/@MainMorto", 80_000, "2020-01-01"),
            canale_yt("https://www.youtube.com/@ClipsOk", 1_000, "2020-01-01")])
        doc, report, _, _ = giro_isolato([carta], canali, {"ia": []})
        self.assertEqual([v["id"] for v in doc["entries"]], ["creator-main-morto"])
        per_url = {c["url"]: c for c in doc["entries"][0]["channels"]}
        self.assertEqual(per_url["https://www.youtube.com/@ClipsOk"]["followers"], 90_000)
        self.assertEqual(per_url["https://www.youtube.com/@MainMorto"]["followers"], 80_000)
        self.assertEqual(doc["entries"][0]["name"], "ClipsOk")  # i dati della scheda vengono dal canale che passa

    def test_se_nessun_canale_riletto_passa_la_scheda_esce(self):
        canali = [canale("UCa", "A", "A", iscritti=5_000, attivo_giorni_fa=3, paese="IT", descrizione="AI"),
                  canale("UCb", "B", "B", iscritti=90_000, attivo_giorni_fa=900, paese="IT", descrizione="AI")]
        carta = scheda("creator-ab", "A", [canale_yt("https://www.youtube.com/@A"), canale_yt("https://www.youtube.com/@B")])
        doc, report, _, _ = giro_isolato([carta], canali, {"ia": []})
        self.assertEqual(doc["entries"], [])
        self.assertIn("creator-ab", json.dumps(report["fuori"]))


class TestRevisione494Quarta(unittest.TestCase):
    def test_giro_parziale_non_toglie_una_scheda_con_un_canale_non_riletto(self):
        # @Aaa è riletto e sotto soglia; @Zeta non si rilegge perché la quota finisce (si legge per handle, in ordine A-Z).
        canali = [canale("UCaaa", "Aaa", "Aaa", iscritti=5_000, attivo_giorni_fa=3, paese="IT", descrizione="AI"),
                  canale("UCzeta", "Zeta", "Zeta", iscritti=90_000, attivo_giorni_fa=3, paese="IT", descrizione="AI")]
        carta = scheda("creator-aaa-zeta", "Aaa", [canale_yt("https://www.youtube.com/@Aaa"), canale_yt("https://www.youtube.com/@Zeta")])
        quota = lambda p: cy.ErroreApi("403 Forbidden: quotaExceeded") if p.get("forHandle") == "Zeta" else None
        doc, report, _, _ = giro_isolato([carta], canali, {"ia": []}, errori={"channels": quota})
        self.assertEqual([v["id"] for v in doc["entries"]], ["creator-aaa-zeta"])
        self.assertFalse(report["completo"])
        self.assertEqual(report["rimossi"], 0)

    def test_giro_completo_toglie_la_scheda_se_nessun_canale_passa(self):
        canali = [canale("UCaaa", "Aaa", "Aaa", iscritti=5_000, attivo_giorni_fa=3, paese="IT", descrizione="AI"),
                  canale("UCzeta", "Zeta", "Zeta", iscritti=6_000, attivo_giorni_fa=3, paese="IT", descrizione="AI")]
        carta = scheda("creator-aaa-zeta", "Aaa", [canale_yt("https://www.youtube.com/@Aaa"), canale_yt("https://www.youtube.com/@Zeta")])
        doc, _, _, _ = giro_isolato([carta], canali, {"ia": []})
        self.assertEqual(doc["entries"], [])


class TestRevisione494Quinta(unittest.TestCase):
    def test_contatore_nascosto_alla_rilettura_e_un_canale_che_non_passa(self):
        canali = [canale("UCnasc", "Nasc", "Nasc", iscritti=90_000, attivo_giorni_fa=3, paese="IT", descrizione="AI", nascosto=True),
                  canale("UCbasso", "Basso", "Basso", iscritti=4_000, attivo_giorni_fa=3, paese="IT", descrizione="AI"),
                  canale("UCok", "Ok", "Ok", iscritti=90_000, attivo_giorni_fa=3, paese="IT", descrizione="AI"),
                  canale("UCnasc2", "Nasc2", "Nasc2", iscritti=90_000, attivo_giorni_fa=3, paese="IT", descrizione="AI", nascosto=True)]
        carte = [scheda("creator-tutti-fuori", "Nasc", [canale_yt("https://www.youtube.com/@Nasc"), canale_yt("https://www.youtube.com/@Basso")]),
                 scheda("creator-uno-passa", "Nasc2", [canale_yt("https://www.youtube.com/@Nasc2"), canale_yt("https://www.youtube.com/@Ok")])]
        doc, report, _, _ = giro_isolato(carte, canali, {"ia": []})
        # Tutti i canali sotto soglia o nascosti: la scheda esce, col motivo scritto.
        self.assertEqual([v["id"] for v in doc["entries"]], ["creator-uno-passa"])
        self.assertIn("contatore nascosto", json.dumps(report["fuori"]))
        self.assertTrue(report["completo"])
        # Con un canale che passa, il nascosto non fa uscire la scheda e resta con i numeri vecchi.
        per_url = {c["url"]: c for c in doc["entries"][0]["channels"]}
        self.assertEqual(per_url["https://www.youtube.com/@Nasc2"]["followers"], 50_000)
        self.assertEqual(per_url["https://www.youtube.com/@Ok"]["followers"], 90_000)


class TestFonti587(unittest.TestCase):
    def test_una_lettura_riprende_dopo_timeout(self):
        from unittest import mock

        risposta = mock.MagicMock()
        risposta.__enter__.return_value.read.return_value = b"risposta"
        with mock.patch.object(cy.urllib.request, "urlopen", side_effect=[TimeoutError, risposta]) as rete:
            with mock.patch.object(cy.time, "sleep"):
                self.assertEqual(cy._leggi_url("https://example.test/readme"), b"risposta")
        self.assertEqual(rete.call_count, 2)

    def test_temi_tech_anche_nella_lingua_del_canale(self):
        for descrizione in ("Cursos de desenvolvimento web", "Tutoriels de cybersécurité"):
            canale = {"snippet": {"description": descrizione}}
            self.assertEqual(cy.argomenti_del(canale)[0], ["strumenti-notizie"])
        generico = {"snippet": {"description": "Decoding family relationships"}}
        self.assertEqual(cy.argomenti_del(generico)[0], [])

    def test_una_citazione_in_altra_scrittura_non_cambia_la_lingua(self):
        self.assertEqual(cy.lingua_dal_testo(
            "I teach software engineering on this channel and on my blog. 中文"), "en")
        self.assertEqual(cy.lingua_dal_testo("이 채널에서는 인공지능을 공부합니다."), "ko")
        self.assertEqual(cy.lingua_dal_testo(
            "この動画は人工知能の解説です。 https://example.test/very-long-link-to-download-the-resources"), "ja")

    def test_la_lingua_dei_video_puo_essere_dichiarata_in_una_bio_inglese(self):
        canale = {"snippet": {"description": "On this channel I teach hardware. New videos in Hindi every week."}}
        self.assertEqual(cy.lingua_del(canale, "en"), (["hi"], True))
        self.assertIsNone(cy.lingua_dal_testo("AI AI AI | example.ai"))

    def test_un_canale_istituzionale_e_un_secondario_non_contano_come_creator(self):
        from unittest import mock

        id_principale, id_secondario, id_istituzione = ("UC" + c * 22 for c in "FGH")
        canali = [canale(i, titolo, titolo.lower(), iscritti=50_000, attivo_giorni_fa=1,
                         descrizione="Programming tutorials on this channel", lingua_audio="en")
                  for i, titolo in ((id_secondario, "Secondo"), (id_principale, "Primo"), (id_istituzione, "Istituto"))]
        fonti = {("id", c["id"]): ["lista"] for c in canali}
        with mock.patch.object(cy, "CANALI_SECONDARI", {id_secondario: id_principale}):
            with mock.patch.object(cy, "CANALI_ISTITUZIONALI", {id_istituzione}):
                doc, report, _, _ = giro_isolato(
                    [], canali, {}, scoperta=(fonti, {"lista": {"errore": None}}))
        self.assertEqual([v["name"] for v in doc["entries"]], ["Primo"])
        self.assertEqual({r["motivo"] for r in report["fuori"]},
                         {"canale secondario", "canale aziendale (non un creator)"})

    def test_la_ricerca_facoltativa_conserva_le_due_fonti(self):
        id_video = "UC" + "E" * 22
        voce = canale(id_video, "Voce", "voce", iscritti=50_000, attivo_giorni_fa=1,
                      descrizione="Learn Linux and programming with us.", lingua_audio="en")
        doc, report, _, _ = giro_isolato(
            [], [voce], {"tech": [id_video]}, cerca_anche=True,
            scoperta=({("id", id_video): ["lista"]}, {"lista": {"errore": None}}))
        scheda, = doc["entries"]
        fonti = report["fonti_per_scheda"][scheda["id"]]
        self.assertIn("lista", fonti)
        ricerca, = set(fonti) - {"lista"}
        self.assertEqual(report["fonti_ricerche"][ricerca], OGGI.isoformat())
        self.assertNotIn("key=", ricerca)

    def test_scoperta_unisce_le_fonti_senza_visitare_i_link(self):
        from unittest import mock

        def readme(url):
            if url == "https://raw.githubusercontent.com/prova/awesome/HEAD/README.md":
                return b"[Video](https://www.youtube.com/@Voce/videos) https://x.com/Voce"
            if url == "https://raw.githubusercontent.com/prova/catalogo/HEAD/README.md":
                return (b"https://youtube.com/@voce https://twitter.com/voce "
                        b"https://youtube.com.example/@falso https://youtube.com/watch?v=falso")
            if url == "https://example.test/lista":
                return b'<a href="https://www.youtube.com/@voce">Canale</a>'
            self.fail(f"Richiesta inattesa: {url}")

        with mock.patch.object(cy, "FONTI_AWESOME", ("prova/awesome",)):
            with mock.patch.object(cy, "FONTI_WEB", ("https://example.test/lista",)):
                candidati, fonti = cy.scopri_fonti(OGGI, [], readme, ["prova/catalogo"])
        self.assertEqual(set(candidati), {("handle", "voce"), ("x", "voce")})
        self.assertEqual(set(candidati[("handle", "voce")]), set(fonti))
        self.assertEqual(set(candidati[("x", "voce")]), set(fonti) - {"https://example.test/lista"})
        self.assertEqual({f["gruppo"] for f in fonti.values()}, {"awesome", "catalogo", "lista-web"})

    def test_gli_alias_legacy_non_sono_handle(self):
        riferimenti = cy.profili_da(
            "https://youtube.com/@Voce https://youtube.com/user/Voce https://youtube.com/c/Voce")
        self.assertEqual(riferimenti, {("handle", "voce"), ("username", "voce"), ("custom", "voce")})
        voce = canale("UC" + "D" * 22, "Voce", "voce", iscritti=50_000, attivo_giorni_fa=1,
                      descrizione="Learn Linux and programming with us.", lingua_audio="en")
        fonti = {"lista": {"errore": None}}
        for tipo in ("custom", "username"):
            with self.subTest(tipo=tipo):
                doc, _, chiamate, _ = giro_isolato(
                    [], [voce], {}, username={"voce": voce["id"]},
                    scoperta=({(tipo, "voce"): ["lista"]}, fonti))
                self.assertTrue(all("forHandle" not in c for c in chiamate))
                self.assertEqual(bool(doc["entries"]), tipo == "username")

    def test_importa_una_sola_scheda_per_id_con_immagine_e_criteri(self):
        id_valido = "UC" + "A" * 22
        validi = canale(id_valido, "Voce", "voce", iscritti=50_000, attivo_giorni_fa=1,
                        descrizione="Learn Linux and programming with us.", lingua_audio="en")
        validi["snippet"]["customUrl"] = "voce"
        senza_foto = canale("UC" + "B" * 22, "Senza foto", "senza-foto", iscritti=50_000, attivo_giorni_fa=1,
                            descrizione="Linux", lingua_audio="en")
        senza_foto["snippet"].pop("thumbnails")
        sotto_soglia = canale("UC" + "C" * 22, "Soglia", "soglia", iscritti=10_000, attivo_giorni_fa=1,
                             descrizione="Linux", lingua_audio="en")
        fonti = {"lista": {"errore": None}, "readme": {"errore": None}}
        candidati = {("handle", "voce"): ["lista"], ("id", id_valido): ["readme"],
                     ("handle", "senza-foto"): ["lista"], ("handle", "soglia"): ["lista"],
                     ("tiktok", "@voce"): ["lista"]}
        doc, report, chiamate, _ = giro_isolato(
            [], [validi, senza_foto, sotto_soglia], {}, scoperta=(candidati, fonti))
        self.assertEqual([v["name"] for v in doc["entries"]], ["Voce"])
        voce, = doc["entries"]
        self.assertEqual(voce["channels"][0]["followers_source"], cy.fonte_api(id_valido))
        self.assertEqual(voce["channels"][0]["followers_checked_on"], OGGI.isoformat())
        self.assertTrue(voce["image"]["url"])
        self.assertTrue(voce["channels"][0]["url"].endswith(id_valido))
        self.assertEqual(report["nuovi_per_fonte"], {"lista": 1, "readme": 1})
        self.assertEqual(report["fonti_per_scheda"], {voce["id"]: ["lista", "readme"]})
        self.assertTrue(all(not c.startswith("search:") for c in chiamate))
