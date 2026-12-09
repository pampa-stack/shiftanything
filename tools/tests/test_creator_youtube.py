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
           paese=None, descrizione="weekly news about tools and software"),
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
        # Chi nasconde il contatore resta con i vecchi numeri e il motivo nel report.
        nasconde = voci["creator-nasconde"]
        self.assertEqual(nasconde["channels"][0]["followers"], 80_000)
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
