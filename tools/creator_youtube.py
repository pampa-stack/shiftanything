#!/usr/bin/env python3
"""Aggiorna la sezione Creator di Sh*ftAnything (#433) dalla YouTube Data API v3.

Uso:
  python3 tools/creator_youtube.py --piano                 # cosa cerca, senza chiave
  python3 tools/creator_youtube.py --check                 # regole del file + ordine
  python3 tools/creator_youtube.py --scopri               # fonti pubbliche, senza chiave
  # Per --aggiorna, iniettare YOUTUBE_API_KEY da 1Password nell’ambiente.
  python3 tools/creator_youtube.py --aggiorna --da-fonti   # verifica i candidati scoperti
  python3 tools/creator_youtube.py --aggiorna --da-fonti --cerca-anche --paesi IT,ES,BR,US
  python3 tools/creator_youtube.py --aggiorna [--paesi IT,DE]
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
- argomento tech, open source, AI e automazioni: i candidati arrivano da ricerche per argomento nella lingua del
  paese (search.list type=channel, regionCode, relevanceLanguage, order=viewCount) e devono
  avere un tema riconoscibile dal titolo e dalla descrizione;
- paese solo se dichiarato dal canale (snippet.country), con la fonte in ogni scheda;
- lingua da snippet.defaultAudioLanguage o defaultLanguage, altrimenti la lingua della ricerca;
- ordinamento del file: iscritti del canale principale decrescente, poi nome dalla A alla Z.

Le 100 schede già verificate (#212) si conservano: i loro canali YouTube si rileggono per
handle (channels.list forHandle), i numeri si aggiornano, l'immagine si aggiunge, i campi
editoriali (argomenti, livello, descrizione, lingue) restano quelli verificati. Le voci nuove
prendono argomenti e livello dalle tabelle di parole qui sotto (convenzione scritta, ripetibile
a ogni aggiornamento) e una descrizione assemblata dai soli dati letti. I canali senza YouTube
(X, newsletter, podcast, corsi, siti) restano come sono.

Limiti noti (non risolti, scritti anche nella PR):
- handle rinominato: se l'handle di una scheda non esiste più (forHandle torna vuoto) la scheda
  resta con i numeri vecchi e nel rapporto compare «non trovato alla rilettura»; la ricerca può poi
  trovare lo stesso canale col nuovo @ e aggiungere una seconda scheda. Da sistemare a mano.
- titolo cambiato: il nome della scheda segue il titolo YouTube, ma la descrizione assemblata si
  riscrive solo se combacia ancora col template; le descrizioni a mano (#212) non si toccano mai.

Client: urllib della libreria standard (nessuna dipendenza nuova; google-api-python-client
sarebbe Apache-2.0 ma qui non serve). Immagini: nel repo finiscono solo URL e provenienza,
mai copie (standards/clean-room.md di craft-contrib: le miniature sono dei creator).
"""
from __future__ import annotations

import argparse
import datetime as dt
import concurrent.futures
import hashlib
import html
import json
import os
import re
import sys
import tempfile
import time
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

# Secondo giro (#433): altre due ricerche per lingua, su strumenti e agenti, per trovare i canali
# che le prime non restituiscono. Le prime ricerche restano in cache e non costano quota.
RICERCHE_EXTRA: dict[str, list[str]] = {
    "it": ["ChatGPT Claude tutorial", "agenti AI"],
    "de": ["ChatGPT Claude Tutorial", "KI Agenten"],
    "es": ["ChatGPT Claude tutorial", "agentes de IA"],
    "fr": ["ChatGPT Claude tutoriel", "agents IA"],
    "pt": ["ChatGPT Claude tutorial", "agentes de IA"],
    "ru": ["ChatGPT Claude обучение", "ИИ агенты"],
    "uk": ["ChatGPT Claude навчання", "ШІ агенти"],
    "pl": ["ChatGPT Claude poradnik", "agenci AI"],
    "cs": ["ChatGPT Claude návod", "AI agenti"],
    "hu": ["ChatGPT Claude oktatóanyag", "AI ügynökök"],
    "bs": ["ChatGPT Claude tutorijal", "AI agenti"],
    "ja": ["ChatGPT Claude 使い方", "AIエージェント"],
    "ka": ["ChatGPT Claude გაკვეთილი", "AI აგენტები"],
    "zh": ["ChatGPT Claude 教程", "AI 智能体"],
    "zh-TW": ["ChatGPT Claude 教學", "AI 代理"],
    "en": ["ChatGPT Claude tutorial", "AI agents"],
}

# Canali cercati per nome oltre alle ricerche per tema (es. richieste nominative del ticket).
PER_NOME: dict[str, list[str]] = {"IT": ["Simone Rizzo"]}

ARGOMENTI_PAROLE: dict[str, list[str]] = {
    "programmazione-ai": [
        "coding", "program", "developer", "svilupp", "software", "programmier",
        "программир", "програмуван", "编程", "プログラミング", "programación", "programação",
        "programozás", "programiranje", "kodowani",
    ],
    "agenti": [
        "agent", "agente", "agentic", "mcp", "crewai", "langchain", "n8n", "make.com", "zapier",
        "automação", "automatización", "automatisierung", "automatisation", "автоматизац",
        "automatyzacj", "automatizac", "automatizál", "automatizacija", "自動化", "自动化",
    ],
    "business": [
        "business", "marketing", "seo", "money", "income", "startup", "imprend", "freelanc",
        "passive", "entrepreneuriat", "бизнес", "ビジネス", "创业", "emprend", "empreendedor",
        "negocios", "argent", "деньги",
    ],
    "ricerca": ["research", "paper", "arxiv", "ricerca", "forschung", "investigaci", "исследован", "研究", "recherche"],
    "strumenti-notizie": [
        "notiz", "ai tools", "ai news", "strumenti ai", "werkzeug", "herramientas",
        "outils", "новости", "ツール", "工具", "aggiornament", "chatgpt",
        "claude", "llm", "openai", "noticias", "notícias", "wiadomości", "hírek", "zprávy",
        "ニュース", "新闻", "новини", "intelligenza", "intelligence", "inteligencia",
        "inteligence", "kunstliche", "artificial",
    ],
    "immagini-video": [
        "midjourney", "stable diffusion", "sora", "flux", "dall-e", "immagin", "ai video",
        "text to video", "text-to-video", "ai art", "видео", "画像", "图像",
    ],
    "formazione-ml": [
        "machine learning", "deep learning", "data scien", "pytorch", "tensorflow", "statist",
        "scikit", "corso", "course", "impar", "lernen", "formation",
        "учеб", "курс", "教育", "academy", "school", "scuola", "neural", "机器学习", "機械学習",
        "машинное обучение", "uczenie maszynowe", "strojové učení", "gépi tanulás",
        "машинне навчання", "aprendizado de máquina", "apprentissage automatique",
        "aprendizaje automático",
    ],
}

# Le sigle di «intelligenza artificiale» non si possono cercare come sottostringa («available»
# contiene «ai»): si cercano come parole intere. Un canale che le dichiara è nel tema, con
# argomento di default «strumenti-notizie» quando le parole degli altri argomenti non dicono di più.
SIGLE_AI = re.compile(r"(?:^|[^a-z0-9])(ai|ia|ki|ии|ші)(?:[^a-z0-9]|$)", re.IGNORECASE)

# Il tema (#433): un canale è di AI solo se dice AI con parole intere (o scritture cinesi e giapponesi,
# che non hanno spazi). Le parole generiche (video, tutorial, tool, news, learn, code) non bastano.
ANCORE_AI = [
    "gpt", "chatgpt", "claude", "llm", "llms", "openai", "gemini",
    "copilot", "mcp", "n8n", "midjourney", "agentic", "artificial intelligence", "intelligenza artificiale",
    "inteligencia artificial", "intelligence artificielle", "kunstliche intelligenz",
    "sztuczna inteligencja", "umela inteligence", "mesterseges intelligencia", "vjestacka inteligencija",
    "vestacka inteligencija", "stucnyi intelekt", "machine learning", "deep learning", "generative ai",
    "искусственный интеллект", "штучний інтелект", "ხელოვნური ინტელექტი", "人工智能", "人工智慧", "人工知能",
    "生成ai", "机器学习", "機械学習", "大模型", "智能体", "大语言模型", "langchain", "llamaindex", "crewai",
    "huggingface", "hugging face", "neural network", "neural networks", "large language model", "vibe coding",
]
ANCORE_TECH = [
    "open source", "linux", "software development", "software engineering", "software engineer",
    "computer science", "programming", "coding", "cybersecurity", "devops", "web development",
    "game development", "data engineering", "data science", "tech reviews", "tech news",
    "programación", "desarrollo web", "ciberseguridad", "programação", "desenvolvimento web",
    "programmazione", "sviluppo web", "informatica", "programmation", "développement web",
    "cybersécurité", "programmierung", "softwareentwicklung", "webentwicklung",
]

# La sezione raccoglie persone e piccoli studi che insegnano o raccontano AI (creator.rs): un
# canale dove l'azienda è il soggetto resta fuori, con il motivo scritto nel report. Le formule
# sono presentazioni d'azienda; i suffissi legali (GmbH, Inc.) non bastano, perché capitano anche
# nelle bio delle persone (Nate Herk: «featured in Forbes and Inc.»).
AZIENDE_PAROLE = [
    "maintained by", "official youtube channel of", "official youtube page of",
    "the official channel of", "welcome to the official", "global leader", "world's leading",
    "world leader in", " kgaa", "se & co", "manufacturer", "supplier of", "our products",
    "our solutions", "our company", "is a company", "is a corporation", "we are a company",
    "online training provider", "professional training platform", "edtech company",
]
# Canali intestati a prodotti, aziende o istituzioni, rilevati nel lotto #587.
# L'ID della Data API resta valido quando viene rinominato l'handle.
CANALI_ISTITUZIONALI = {
    "UC5qxlwEKM7-5YZudb24l0bg",  # AI at Meta
    "UCrDwWp7EBBv4NwvScIpBDOA",  # Anthropic
    "UCvP5cfpfIgkb0Dt8o7Qt21A",  # Automattic
    "UCtatfZMf-8EkIwASXM4ts0A",  # AssemblyAI
    "UCHUCowIfMiQd_IeLDaftV_g",  # Audacity
    "UCJ6q9Ie29ajGqKApbLqfBOg",  # Black Hat
    "UCo1NHk_bgbAbDBc4JinrXww",  # Bugcrowd
    "UC8hYZGEkI2dDO8scT8C5UQA",  # Carnegie Mellon University
    "UCM2UeCsmt65PJ1MHP5pXs0g",  # Caspio
    "UCvqbFHwN-nwalWPjPUKpvTA",  # Cloud Native Computing Foundation
    "UCcabW7890RKJzL968QWEykA",  # CS50, Harvard
    "UCCsREoj8rSRkEvxWqxr74rQ",  # Cybernews
    "UCqSNdDNH1Iq25ucNmqaGvig",  # Cycling '74
    "UC79Gv3mYp6zKiSwYemEik9A",  # DataCamp
    "UCXXyKAzv7b7u4QfOBjm5uMg",  # Dolibarr
    "UCvtT19MZW8dq5Wwfu6B0oxw",  # .NET
    "UCt9kG_EDX8zwGSC1-ycJJVA",  # Elementor
    "UC8lxnUR_CzruT2KA6cb7p0Q",  # Envato
    "UCP4bf6IHJJQehibu6ai__cg",  # Firebase
    "UCwXdFgeE9KYzlDdR7TG9cMw",  # Flutter
    "UCn3bV5kx77HsVwtnlCeEi_A",  # Frappe
    "UC0JB7TSe49lg56u6qH8y_MQ",  # GDC
    "UC7c3Kb6jYCRj4JOHHZTxKsQ",  # GitHub
    "UCP7jMXSY2xbc3KCAE0MHQ-A",  # Google DeepMind
    "UC_x5XG1OV2P6uZZ5FSM9Ttw",  # Google for Developers
    "UCO5cgpkcYjnsdxZdEDR3Jog",  # Google Quantum AI
    "UCObs0kLIrDjX2LLSybqNaEA",  # Great Learning
    "UCk6ONJlPzjw3DohAeMSgsng",  # H2O.ai
    "UCOf7UPMHBjAavgD0Qw5q5ww",  # HackerRank
    "UCHlNU7kIZhRgSbhHvFoy72w",  # Hugging Face
    "UCKWaEZ-_VweaEx1j62do_vQ",  # IBM Technology
    "UCSNeZleDn9c74yQc-EKnVTA",  # Kaggle
    "UCfX55Sx5hEFjoC3cNs6mCUQ",  # Linux Foundation
    "UCP_lo1MFyx5IXDeD9s_6nUw",  # Meta Developers
    "UCBpxspUNl1Th33XbugiHJzw",  # MIT CSAIL
    "UCiHVTkJtWSdc9N3h0nUGWLg",  # n8n
    "UC982FhzZx87lIWCimFiry_w",  # NHN Cloud
    "UCAqS8G72uv9P5HG1IfgnQ9g",  # Penpot
    "UCJq6AEgtWeZt7ziQ-fLKOeA",  # Prismic
    "UCYzwGkfOqrevO-4TuTjPLwQ",  # RSAC
    "UC9JWnvl5ZjZv09F5RqiLptw",  # SCALER
    "UCboaqA4fwGpljEKeUjO1iVQ",  # SHIFT AI
    "UCzz6ructab1U44QPI3HpZEQ",  # Stanford MLSys
    "UCCjyq_K1Xwfg8Lndy7lKMpA",  # TechCrunch
    "UCTVZRyybOCDBL2zLXSeQVsw",  # Thunkable
    "UCLq8gNoee7oXM7MvTdjyQvA",  # Vercel
    "UCELSb-IYi_d5rYFOxWeOz5g",  # Webflow
}

# Canali dichiarati secondari dallo stesso creator nella pagina pubblica.
CANALI_SECONDARI = {
    "UC2D_ekI79trchAxgRq5mwpQ": "UCBr_Fu6q9iHYQCh13jmpbrg",  # Errichto Hard Algorithms → Errichto
    "UCMn28O1sQGochG94HdlthbA": "UCX9NJ471o7Wie1DQe94RVIg",  # https://fazt.dev/contenido/fazt-y-fazt-code
    "UC7btqG2Ww0_2LwuQxpvo2HQ": "UCeVMnSShP_Iviwkknt83cww",  # ProgrammingWithHarry → CodeWithHarry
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
    "sk": ("slovacco", "Slovak"), "hi": ("hindi", "Hindi"), "te": ("telugu", "Telugu"),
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


def _parola_intera(parola: str) -> bool:
    return len(parola) <= 4 and parola.isascii() and parola.replace("-", "").replace(".", "").isalnum()


def match_parole(testo: str, parole: list[str]) -> list[str]:
    """Le parole presenti nel testo: radici lunghe come sottostringa, parole corte (fino a 4 lettere
    ASCII, come «ai», «seo», «sora») solo come parole intere («chair art» non contiene «ai art»)."""
    basso = togli_accenti(testo).lower()
    trovate = []
    for p in parole:
        if _parola_intera(p):
            if re.search(r"(?<!\w)" + re.escape(p) + r"(?!\w)", basso):
                trovate.append(p)
        elif p in basso:
            trovate.append(p)
    return trovate


# Le sigle corte (ai, ia, ki) sono parole comuni in italiano, portoghese, ungherese («Benvenuti ai
# tutorial»): da sole contano solo scritte in maiuscolo, come sigla («AI», «IA», «KI», «A.I.», «ИИ»).
SIGLE_MAIUSCOLE = re.compile(r"(?<![A-Za-z0-9])(?:AI|IA|KI|A\.I\.)(?![A-Za-z0-9])|(?<!\w)(?:ИИ|ШІ)(?!\w)")


def ha_tema_ai(testo: str) -> bool:
    return bool(parole_intere(testo, ANCORE_AI)) or bool(SIGLE_MAIUSCOLE.search(testo))


def parole_intere(testo: str, parole: list[str]) -> list[str]:
    """Le parole presenti come parole intere (scritture senza spazi, cinese e giapponese: sottostringa)."""
    basso = togli_accenti(testo).lower()
    trovate = []
    for p in parole:
        p = togli_accenti(p).lower()
        if re.search(r"[\u3040-\u30ff\u4e00-\u9fff]", p):
            if p in basso:
                trovate.append(p)
        else:
            # Parole latine: confine sulle sole lettere e cifre ASCII («AI超元域» è un AI); le altre scritture sul \w.
            carattere = "[a-z0-9]" if p.isascii() else r"\w"
            if re.search(f"(?<!{carattere})" + re.escape(p) + f"(?!{carattere})", basso):
                trovate.append(p)
    return trovate


def handle_da_url(url: str) -> str | None:
    """@handle, UC-id o username da un URL canale YouTube."""
    for forma in (r"youtube\.com/@([^/?\s]+)", r"youtube\.com/channel/(UC[^/?\s]+)", r"youtube\.com/(?:c|user)/([^/?\s]+)"):
        if m := re.search(forma, url):
            return m.group(1)
    return None


ID_CANALE = re.compile(r"(?:UC|HC)[0-9A-Za-z_-]{22}")  # un id canale è solo questo: «@UCL» è un handle


def riferimento_canale(url: str) -> tuple[str, str] | None:
    """("id", UC…) per /channel/<id valido>, ("handle", nome) per @handle, /c/ e /user/; altrimenti None."""
    if m := re.search(r"youtube\.com/channel/([^/?\s]+)", url):
        return ("id", m.group(1)) if ID_CANALE.fullmatch(m.group(1)) else None
    handle = handle_da_url(url)
    return ("handle", handle) if handle else None


FONTI_AWESOME = (
    "JoseDeFreitas/awesome-youtubers",
    "gusanmaz/awesome-youtube",
    "kunalmanik/Awesome-Youtube-Channels",
    "Ralpberry-Labs/best-youtube-channels-for-programmers",
    "Vimal379/awesome-dev-youtube",
    "jonchretien/awesome-videos",
    "topicplay/YouTubeList",
    "ErikCH/DevYouTubeList",
    "thisdot/tech-learning-resources",
    "rcarubbi/awesome-youtubers",
    "benthecoder/yt-channels-DS-AI-ML-CS",
    "wpacademy/educational-youtube-channels",
    "best-of-ai/best-ai-youtube-channels",
    "dgwyer/ml-resources",
    "victor-explore/AI-Content-Creators",
    "wesleyheron/youtube-br-desenvolvimento",
    "linsa-io/youtube",
    "PrejudiceNeutrino/YouTube_Channels",
    "rcarubbi/awesome-spanish-youtubers",
    "ArisGuimera/Tutoriales-programacion",
    "MrDonkey08/Recursos-de-computacion-e-informatica",
    "syntaxerror404page/concocimiento_en_programacion",
    "House-of-Vibes/vibe-coding-community-and-learning-resources",
)
FONTI_WEB = (
    "https://yigitkonur.com/research/ai-youtube-channels-to-follow-2026",
    "https://keeranai.com/ai-youtubers",
    "https://www.hyzenpro.com/best-ai-youtube-channels/",
    "https://www.hyzenpro.com/best-ai-youtube-channels/automation/",
    "https://aidatahub.io/youtube",
)
REPO_GITHUB = re.compile(r"[A-Za-z0-9][A-Za-z0-9-]*/[A-Za-z0-9_.-]+")
LINK_PROFILO = re.compile(
    r"https?://(?:www\.|m\.)?(?:youtube\.com|x\.com|twitter\.com|instagram\.com|tiktok\.com)"
    r"/[^\s<>()\[\]\x22\x27?#]+", re.IGNORECASE,
)
PROFILI_SOCIAL = {
    "x.com": ("x", r"[A-Za-z0-9_]{1,15}"),
    "twitter.com": ("x", r"[A-Za-z0-9_]{1,15}"),
    "instagram.com": ("instagram", r"[A-Za-z0-9_.]{1,30}"),
    "tiktok.com": ("tiktok", r"@[A-Za-z0-9_.]{1,24}"),
}


def profili_da(testo: str) -> set[tuple[str, str]]:
    """Legge riferimenti, senza copiare testo, seguire link o accedere ai social."""
    profili = set()
    for link in LINK_PROFILO.findall(html.unescape(testo)):
        url = urllib.parse.urlsplit(link)
        host = url.hostname.removeprefix("www.").removeprefix("m.")
        percorso = urllib.parse.unquote(url.path).rstrip("/")
        if host == "youtube.com":
            if rif := riferimento_canale(f"https://youtube.com{percorso}"):
                tipo, nome = rif
                if percorso.startswith("/user/"):
                    tipo = "username"
                elif percorso.startswith("/c/"):
                    tipo = "custom"
                if tipo == "id" or re.fullmatch(r"[\w.·-]{1,100}", nome):
                    profili.add((tipo, nome if tipo == "id" else nome.casefold()))
        elif host in PROFILI_SOCIAL:
            tipo, formato = PROFILI_SOCIAL[host]
            nome = percorso.removeprefix("/")
            if re.fullmatch(formato, nome) and nome.casefold() not in {
                "home", "share", "search", "explore", "intent", "login", "about", "accounts", "privacy",
            }:
                profili.add((tipo, nome.casefold()))
    return profili


def scopri_fonti(oggi: dt.date, extra: list[str], leggi=None, catalogo=None) -> tuple[dict, dict]:
    """Unisce per riferimento e conserva tutte le fonti che lo citano."""
    leggi = leggi or _leggi_url
    if catalogo is None:
        schede = json.loads((DATI.parent / "curated.json").read_text(encoding="utf-8"))
        catalogo = [s.get("repo", "").removeprefix("https://github.com/") for s in schede]
    repo = {}
    for gruppo, lista in (("awesome", (*FONTI_AWESOME, *extra)), ("catalogo", catalogo)):
        for nome in lista:
            if REPO_GITHUB.fullmatch(nome) and not any(p in {".", ".."} for p in nome.split("/")):
                repo.setdefault(nome.casefold(), (gruppo, nome))

    sorgenti = [
        (gruppo, [f"https://raw.githubusercontent.com/{nome}/HEAD/{file}"
                  for file in ("README.md", "readme.md", "README.rst")])
        for gruppo, nome in repo.values()
    ]
    sorgenti.extend(("lista-web", [url]) for url in FONTI_WEB)

    def leggi_fonte(voce):
        gruppo, urls = voce
        for url in urls:
            try:
                testo = leggi(url).decode("utf-8", "replace")
            except ErroreApi as errore:
                if not str(errore).startswith("404 "):
                    return gruppo, url, None, "lettura fallita"
            else:
                return gruppo, url, profili_da(testo), None
        return gruppo, urls[-1], None, "pagina non trovata" if gruppo == "lista-web" else "README non trovato"

    candidati = {}
    fonti = {}
    with concurrent.futures.ThreadPoolExecutor(max_workers=4) as pool:
        for gruppo, url, profili, errore in pool.map(leggi_fonte, sorgenti):
            fonti[url] = {"gruppo": gruppo, "letta_il": oggi.isoformat() if errore is None else None,
                          "profili": len(profili or ()), "errore": errore}
            for profilo in sorted(profili or ()):
                candidati.setdefault(profilo, []).append(url)
    return candidati, fonti


def rapporto_fonti(candidati: dict, fonti: dict) -> dict:
    return {"fonti": fonti, "riferimenti_distinti": len(candidati),
            "candidati": [{"tipo": tipo, "id_fonte": nome, "fonti": urls}
                          for (tipo, nome), urls in candidati.items()]}


def url_canale(custom_url: str | None, channel_id: str) -> str:
    handle = custom_url.lstrip("@") if custom_url else ""
    if handle and not ID_CANALE.fullmatch(handle):
        return f"https://www.youtube.com/@{handle}"
    return f"https://www.youtube.com/channel/{channel_id}"


def fonte_api(channel_id: str) -> str:
    return f"{FONTI_API}?part=snippet,statistics,contentDetails&id={channel_id}"


def url_api(metodo: str, parametri: dict[str, str]) -> str:
    return f"{API}/{metodo}?{urllib.parse.urlencode(sorted(parametri.items()))}"


class ErroreApi(Exception):
    """Errore dell'API senza la chiave nel messaggio."""


class QuotaFinita(ErroreApi):
    """La quota del giorno è finita: il giro si ferma e scrive quello che ha."""


# Visto davvero il 9 dic 2026 su search.list: HTTP 429 con «Quota exceeded for quota metric 'Search
# Queries' and limit 'Search Queries per day'». La tabella errori della YouTube Data API v3 descrive
# anche HTTP 403 con reason quotaExceeded (e rateLimitExceeded, dailyLimitExceeded): si accettano tutti.
MOTIVI_QUOTA = ("quotaExceeded", "rateLimitExceeded", "dailyLimitExceeded")


def e_quota(codice: int, testo: str) -> bool:
    return codice == 429 or (codice == 403 and any(m in testo for m in MOTIVI_QUOTA))


LIMITE_RISPOSTA = 5 * 1024 * 1024
SCADENZA_CACHE_GIORNI = 7  # una risposta più vecchia si rilegge (costa quota) invece di sembrare nuova


def riduci(metodo: str, corpo: dict) -> dict:
    """Della risposta dell'API la cache tiene solo i campi che la scheda usa."""
    def pezzo(origine: dict, chiavi: tuple[str, ...]) -> dict:
        return {k: origine[k] for k in chiavi if k in origine}

    if metodo == "channels":
        voci = []
        for voce in corpo.get("items", []):
            ridotta = {"id": voce.get("id")}
            ridotta["snippet"] = pezzo(voce.get("snippet", {}), ("title", "description", "customUrl", "country", "defaultLanguage", "defaultAudioLanguage", "thumbnails"))
            ridotta["statistics"] = pezzo(voce.get("statistics", {}), ("subscriberCount", "hiddenSubscriberCount"))
            uploads = voce.get("contentDetails", {}).get("relatedPlaylists", {}).get("uploads")
            ridotta["contentDetails"] = {"relatedPlaylists": {"uploads": uploads}} if uploads else {}
            voci.append(ridotta)
        return {"items": voci}
    if metodo == "search":
        return {"items": [{"id": {"channelId": v.get("id", {}).get("channelId")}, "snippet": pezzo(v.get("snippet", {}), ("title",))} for v in corpo.get("items", [])]}
    if metodo == "playlistItems":
        return {"items": [{"snippet": pezzo(v.get("snippet", {}), ("publishedAt",))} for v in corpo.get("items", [])]}
    return corpo


def _leggi_url(url: str) -> bytes:
    """La rete vera: urllib, con la chiave mai nell'eventuale messaggio d'errore."""
    richiesta = urllib.request.Request(url, headers={"User-Agent": "ShiftAnything-creator/1.0"})
    for tentativo in range(3):
        try:
            with urllib.request.urlopen(richiesta, timeout=30) as risposta:
                corpo = risposta.read(LIMITE_RISPOSTA + 1)
                if len(corpo) > LIMITE_RISPOSTA:
                    raise ErroreApi("risposta troppo grande")
                return corpo
        except urllib.error.HTTPError as errore:
            completo = errore.read(LIMITE_RISPOSTA).decode("utf-8", "replace")
            quota = e_quota(errore.code, completo)
            if quota:
                raise QuotaFinita(f"{errore.code} quota finita") from None
            problema = f"{errore.code} risposta HTTP non riuscita"
            if errore.code not in {500, 502, 503, 504}:
                raise ErroreApi(problema) from None
        except (urllib.error.URLError, TimeoutError, OSError) as errore:
            problema = f"rete: {type(errore).__name__}"
        if tentativo < 2:
            time.sleep(2 ** tentativo)
    raise ErroreApi(problema)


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
        self.quota_finita = False
        self.letta_il = oggi.isoformat()  # la data in cui l'ultima risposta è stata davvero scaricata

    @staticmethod
    def _salva_cache(percorso: Path, riga: dict) -> None:
        try:
            scrivi_atomico(percorso, json.dumps(riga, ensure_ascii=False))
        except OSError:
            pass  # la cache è solo un risparmio di quota: se non si scrive, il giro continua

    def _get(self, metodo: str, parametri: dict[str, str], costo_unita: int = 1) -> dict:
        url_senza_chiave = url_api(metodo, parametri)
        digest = hashlib.sha256(url_senza_chiave.encode()).hexdigest()[:24]
        percorso = self.cache / f"{digest}.json"
        if self.usa_cache and percorso.exists():
            try:
                riga = json.loads(percorso.read_text(encoding="utf-8"))
                salvato = dt.date.fromisoformat(riga["salvato_il"])
                ridotta = riduci(metodo, riga["risposta"])
            except (OSError, ValueError, KeyError, TypeError, AttributeError):
                riga = None  # cache illeggibile (file monco, formato vecchio): si ignora e si rilegge dalla rete
            if riga is not None and (self.oggi - salvato).days <= SCADENZA_CACHE_GIORNI:
                if ridotta != riga["risposta"]:  # le cache vecchie, complete, si riducono sul posto
                    riga["risposta"] = ridotta
                    self._salva_cache(percorso, riga)
                self.letta_il = salvato.isoformat()
                return ridotta
        url = f"{url_senza_chiave}&key={urllib.parse.quote(self.chiave)}"
        try:
            corpo = json.loads(self.transport(url).decode("utf-8"))
        except QuotaFinita:
            raise
        except ErroreApi as errore:
            codice = re.match(r"(\d{3}) ", str(errore))
            if codice and e_quota(int(codice.group(1)), str(errore)):
                raise QuotaFinita(str(errore)) from None
            raise
        except Exception as errore:  # noqa: BLE001 - la rete può fallire in molti modi
            raise ErroreApi(f"{metodo}: risposta illeggibile ({type(errore).__name__})") from None
        corpo = riduci(metodo, corpo)
        if self.usa_cache:
            self._salva_cache(percorso, {"url": url_senza_chiave, "salvato_il": self.oggi.isoformat(), "risposta": corpo})
        self.letta_il = self.oggi.isoformat()
        self.unita_spese += costo_unita
        return corpo

    def cerca(self, **parametri) -> dict:
        # search.list costa 100 unità su 10.000 al giorno: lo si conta a parte e si usa con parsimonia.
        prima = self.unita_spese
        risposta = self._get("search", parametri, costo_unita=100)
        if self.unita_spese > prima:  # una risposta già in cache non costa quota e non si conta
            self.ricerche_spese += 1
        return risposta

    def canali(self, ids: list[str]) -> list[dict]:
        if not ids:
            return []
        fuori: list[dict] = []
        for passo in range(0, len(ids), 50):
            try:
                risposta = self._get(
                    "channels",
                    {"part": "snippet,statistics,contentDetails", "id": ",".join(ids[passo : passo + 50]), "maxResults": "50"},
                )
            except QuotaFinita:
                # I blocchi già letti si tengono: chi chiama controlla quota_finita e segna il giro parziale.
                self.quota_finita = True
                break
            for voce in risposta.get("items", []):
                voce["_letto_il"] = self.letta_il
                fuori.append(voce)
        return fuori

    def canale_per_id(self, identificativo: str) -> dict | None:
        risposta = self._get("channels", {"part": "snippet,statistics,contentDetails", "id": identificativo})
        if risposta.get("items"):
            return {**risposta["items"][0], "_letto_il": self.letta_il}
        return None

    def canale_per_handle(self, handle: str, *, solo_handle: bool = False) -> dict | None:
        risposta = self._get("channels", {"part": "snippet,statistics,contentDetails", "forHandle": handle})
        if risposta.get("items"):
            return {**risposta["items"][0], "_letto_il": self.letta_il}
        return None if solo_handle else self.canale_per_username(handle)

    def canale_per_username(self, handle: str) -> dict | None:
        risposta = self._get("channels", {"part": "snippet,statistics,contentDetails", "forUsername": handle})
        if risposta.get("items"):
            return {**risposta["items"][0], "_letto_il": self.letta_il}
        return None

    def ultimo_contenuto(self, playlist_uploads: str) -> str | None:
        try:
            risposta = self._get("playlistItems", {"part": "snippet", "playlistId": playlist_uploads, "maxResults": "1"})
        except ErroreApi as errore:
            # Un canale senza upload visibili (404) non è un errore del giro: l'attività non è verificabile.
            if str(errore).startswith("404"):
                return None
            raise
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


def argomenti_del(canale: dict) -> tuple[list[str], bool]:
    """Gli argomenti del canale, e se l'unico indizio è la sigla «AI/IA/ИИ/…» del nome."""
    snippet = canale.get("snippet", {})
    testo = f"{snippet.get('title', '')} {snippet.get('description', '')}"
    if not ha_tema_ai(testo):
        return (["strumenti-notizie"] if parole_intere(testo, ANCORE_TECH) else []), False
    trovati = [argomento for argomento in ARGOMENTI_PAROLE if match_parole(testo, ARGOMENTI_PAROLE[argomento])]
    if trovati:
        return trovati, False
    return ["strumenti-notizie"], True


def e_azienda(canale: dict) -> bool:
    snippet = canale.get("snippet", {})
    testo = f"{snippet.get('title', '')} {snippet.get('description', '')}"
    return canale.get("id") in CANALI_ISTITUZIONALI or bool(match_parole(testo, AZIENDE_PAROLE))


def livello_del(canale: dict) -> str:
    snippet = canale.get("snippet", {})
    testo = f"{snippet.get('title', '')} {snippet.get('description', '')}"
    if match_parole(testo, LIVELLI_PAROLE["esperto"]):
        return "esperto"
    if match_parole(testo, LIVELLI_PAROLE["principiante"]):
        return "principiante"
    return "intermedio"


# Parole frequenti per lingua (alfabeto latino): la lingua di un canale che non la dichiara si
# legge dal suo stesso testo (titolo e descrizione), mai dalla lingua della ricerca che l'ha
# trovato (una ricerca in georgiano restituisce anche canali inglesi).
PAROLE_LINGUA: dict[str, set[str]] = {
    "en": {"the", "and", "of", "to", "in", "for", "with", "you", "your", "is", "are", "on", "this", "how", "about", "new", "videos", "channel"},
    "it": {"il", "lo", "la", "gli", "le", "di", "che", "per", "con", "una", "un", "del", "della", "nel", "sono", "come", "non", "su", "più", "tutto"},
    "es": {"el", "los", "las", "de", "que", "para", "con", "una", "un", "del", "en", "y", "por", "como", "es", "tu", "más", "canal"},
    "fr": {"le", "les", "des", "du", "de", "et", "pour", "avec", "une", "un", "dans", "sur", "est", "vous", "chaîne", "nous", "qui"},
    "pt": {"o", "os", "as", "de", "que", "para", "com", "uma", "um", "do", "da", "em", "e", "você", "não", "canal", "mais", "são"},
    "de": {"der", "die", "das", "und", "für", "mit", "ein", "eine", "den", "von", "ist", "auf", "im", "zu", "dem", "nicht", "kanal"},
    "pl": {"i", "w", "na", "z", "do", "się", "nie", "jest", "dla", "jak", "to", "oraz", "kanał", "że", "co"},
    "cs": {"a", "v", "na", "se", "je", "pro", "to", "s", "do", "jak", "že", "kanál", "nebo", "které", "ale", "od"},
    "sk": {"sú", "pre", "ako", "ktoré", "ktorý", "vám", "vás", "môžete", "slovenčine",
           "umelá", "technológie", "futuristické", "jednoducho", "čo", "zaujalo", "ďalšie", "teraz", "viac"},
    "hu": {"a", "az", "és", "egy", "hogy", "nem", "is", "van", "csatorna", "meg", "vagy", "mint", "ez", "videók", "ha"},
    "bs": {"je", "su", "što", "sam", "koji", "koja", "koje", "kako", "ili", "ovaj", "ovo", "kanal", "naš", "našem",
           "vještačka", "inteligencija", "učenje", "sve", "možete", "dobro", "nije", "biti"},
}


def lingua_dal_testo(testo: str) -> str | None:
    """Lingua del testo: alfabeto (cirillico, cinese, giapponese) o parole frequenti; None se non
    c'è un vincitore netto (almeno 3 parole e il doppio della seconda)."""
    testo = re.sub(r"https?://\S+", " ", testo)
    lettere = sum(c.isalpha() for c in testo)
    cinese_giapponese = "ja" if re.search(r"[\u3040-\u30ff]", testo) else "zh"
    cirillico = "uk" if re.search(r"[іїєґ]", testo.lower()) else "ru"
    for intervallo, lingua in (
        (r"[\u10a0-\u10ff]", "ka"),
        (r"[\u3040-\u30ff\u4e00-\u9fff]", cinese_giapponese),
        (r"[\u0400-\u04ff]", cirillico),
        (r"[\uac00-\ud7af]", "ko"),
    ):
        caratteri = len(re.findall(intervallo, testo))
        if caratteri and 2 * caratteri >= lettere:
            return lingua
    parole = re.findall(r"[^\W\d_]+", testo.lower())
    punti = sorted(((sum(1 for p in parole if p in lessico), lingua) for lingua, lessico in PAROLE_LINGUA.items()), reverse=True)
    (migliore, lingua), (secondo, _) = punti[0], punti[1]
    return lingua if migliore >= 3 and migliore >= 2 * secondo else None


def lingua_del(canale: dict, lingua_ricerca: str) -> tuple[list[str], bool]:
    """La lingua del canale: quella dichiarata (snippet.defaultAudioLanguage/defaultLanguage) o,
    in mancanza, quella del suo testo. Se nessuna delle due è leggibile resta la lingua della
    ricerca come indizio di scoperta, che la descrizione non afferma (secondo valore False)."""
    snippet = canale.get("snippet", {})
    # Una dichiarazione sulla lingua dei video è più diretta della lingua usata per la bio.
    if re.search(r"\bvideos? in hindi\b", snippet.get("description", ""), re.IGNORECASE):
        return ["hi"], True
    if re.search(r"\btelugu by\b", snippet.get("title", ""), re.IGNORECASE):
        return ["te"], True
    # Il testo del canale, quando è netto, vale più del campo dichiarato: molti canali lasciano
    # «en» di default anche se scrivono e parlano in un'altra lingua (es. DevExpert, in spagnolo).
    letta = lingua_dal_testo(f"{snippet.get('title', '')} {snippet.get('description', '')}")
    if letta:
        return [letta], True
    for campo in ("defaultAudioLanguage", "defaultLanguage"):
        codice = (snippet.get(campo) or "")[:2].lower()
        if codice and codice.isalpha() and len(codice) == 2:
            return [codice], True
    return [lingua_ricerca], False


def descrizione_da(nome: str, argomenti: list[str], da_sigla: bool, lingua: str, lingua_dichiarata: bool) -> dict:
    """Una frase per lingua costruita solo dai dati letti: il tema e, solo se il canale la
    dichiara, la lingua. Il tema per un canale la cui unica firma è la sigla «AI» è l'AI stessa."""
    tema_it = "intelligenza artificiale" if da_sigla else " e ".join(ARGOMENTI_TESTO[a][0] for a in argomenti[:2])
    tema_en = "artificial intelligence" if da_sigla else " & ".join(ARGOMENTI_TESTO[a][1] for a in argomenti[:2])
    coda = f", in {LINGUE_TESTO[lingua][0]}" if (lingua_dichiarata and lingua in LINGUE_TESTO) else ""
    coda_en = f", in {LINGUE_TESTO[lingua][1]}" if (lingua_dichiarata and lingua in LINGUE_TESTO) else ""
    return {
        "it": f"{nome}: canale YouTube su {tema_it}{coda}.",
        "en": f"{nome}: YouTube channel about {tema_en}{coda_en}.",
    }


def ordina(voci: list[dict]) -> list[dict]:
    return sorted(voci, key=lambda v: (-max(c["followers"] for c in v["channels"]), v["name"].casefold()))


def scrivi_atomico(percorso: Path, testo: str) -> None:
    """File temporaneo nella stessa cartella, poi os.replace: un kill o un disco pieno lasciano il file di prima."""
    percorso.parent.mkdir(parents=True, exist_ok=True)
    descrittore, temporaneo = tempfile.mkstemp(dir=percorso.parent, prefix=percorso.name + ".", suffix=".tmp")
    try:
        with os.fdopen(descrittore, "w", encoding="utf-8") as file:
            file.write(testo)
            file.flush()
            os.fsync(file.fileno())
        os.chmod(temporaneo, 0o644)
        os.replace(temporaneo, percorso)
    except BaseException:
        try:
            os.unlink(temporaneo)
        except OSError:
            pass
        raise


def carica() -> dict:
    return json.loads(DATI.read_text(encoding="utf-8"))


def comando_piano() -> None:
    totale_ricerche = sum(len(RICERCHE[lingua]) + len(RICERCHE_EXTRA[lingua]) for lingua, paesi in PAESI.items() for _ in paesi)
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


def motivo_criteri(canale: dict, limite_attivita: dt.date) -> str | None:
    """Gli stessi criteri dei candidati nuovi, giudicati sul canale YouTube principale della scheda
    (non sul massimo tra i canali: una newsletter da 30.000 non salva un canale YouTube da 8.000):
    oltre 10.000 iscritti e un contenuto entro 6 mesi. None se li rispetta."""
    iscritti = canale["followers"]
    if iscritti <= MIN_SEGUACI:
        return f"sotto la soglia ({iscritti})"
    ultimo = canale["last_content_on"]
    if dt.date.fromisoformat(ultimo) < limite_attivita:
        return f"non attivo da 6 mesi (ultimo {ultimo})"
    return None


def comando_aggiorna(oggi: dt.date, paesi_scelti: list[str] | None, max_ricerche: int, usa_cache: bool,
                     transport=None, scoperta=None, cerca_anche: bool = False) -> int:
    chiave = os.environ.get("YOUTUBE_API_KEY", "").strip()
    if not chiave:
        print("Serve YOUTUBE_API_KEY nell'ambiente (mai in argv, mai nei file).", file=sys.stderr)
        return 2
    api = Api(chiave, CACHE, oggi, usa_cache=usa_cache, transport=transport)
    doc = carica()
    voci = doc["entries"]
    per_id = {v["id"]: v for v in voci}
    per_canale_api: dict[str, dict] = {}
    motivo_fuori: list[dict] = []
    passati: set[str] = set()
    rimuovere: list[str] = []
    riletti_ok = 0
    parziale = False  # vero se la quota finisce prima di aver fatto tutto: il giro scrive lo stesso, ma non si dichiara completo
    limite_attivita = mesi_prima(oggi, MESI_ATTIVITA)

    # 1) Riletti: ogni canale YouTube di ogni scheda si rilegge per conto suo (handle, o id per gli URL /channel/UC…).
    lavori: list[tuple[tuple[str, str], dict, dict]] = []
    visti_handle: set[tuple[str, str]] = set()
    id_in_catalogo: set[str] = set()
    for voce in voci:
        for canale_voce in voce["channels"]:
            if canale_voce["type"] != "youtube":
                continue
            fonte = canale_voce.get("followers_source", "")
            id_fonte = (urllib.parse.parse_qs(urllib.parse.urlsplit(fonte).query).get("id", [""])[0]
                        if fonte.startswith(FONTI_API + "?") else "")
            rif = ("id", id_fonte) if ID_CANALE.fullmatch(id_fonte) else riferimento_canale(canale_voce["url"])
            if rif and rif[0] == "id":
                id_in_catalogo.add(rif[1])
            if rif and (rif[0], rif[1] if rif[0] == "id" else rif[1].casefold()) not in visti_handle:
                visti_handle.add((rif[0], rif[1] if rif[0] == "id" else rif[1].casefold()))
                lavori.append((rif, voce, canale_voce))
    riletti_per_voce: dict[str, list[tuple[dict, dict]]] = {}
    nascosti: set[int] = set()  # canali con il contatore degli iscritti nascosto
    illeggibili: set[int] = set()  # canali la cui playlist uploads è assente o vuota
    try:
        for (tipo, handle), voce, canale_voce in sorted(lavori, key=lambda lavoro: lavoro[0]):
            canale = api.canale_per_id(handle) if tipo == "id" else api.canale_per_handle(handle)
            if canale is None:
                motivo_fuori.append({"id": voce["id"], "motivo": f"canale {handle} non trovato alla rilettura"})
                continue
            per_canale_api[canale["id"]] = canale
            statistiche = canale.get("statistics", {})
            if statistiche.get("hiddenSubscriberCount"):
                # Come per i candidati nuovi: contatore nascosto = canale riletto che non passa (numeri vecchi invariati).
                nascosti.add(id(canale_voce))
                riletti_per_voce.setdefault(voce["id"], []).append((canale_voce, canale))
                continue
            playlist = canale.get("contentDetails", {}).get("relatedPlaylists", {}).get("uploads", "")
            ultimo = api.ultimo_contenuto(playlist) if playlist else None
            canale_voce["url"] = url_canale(canale.get("snippet", {}).get("customUrl"), canale["id"])
            canale_voce["followers"] = int(statistiche.get("subscriberCount") or 0)
            canale_voce["followers_source"] = fonte_api(canale["id"])
            canale_voce["followers_checked_on"] = canale.get("_letto_il", oggi.isoformat())
            if ultimo:
                canale_voce["last_content_on"] = ultimo
            else:
                illeggibili.add(id(canale_voce))
            riletti_per_voce.setdefault(voce["id"], []).append((canale_voce, canale))
    except QuotaFinita as errore:
        parziale = True
        motivo_fuori.append({"motivo": "quota del giorno finita durante la rilettura", "errore": str(errore)[:120]})

    for voce in voci:
        riletti = riletti_per_voce.get(voce["id"])
        if not riletti:
            continue
        # I dati della scheda (nome, paese, immagine, descrizione) vengono dal primo canale YouTube della scheda.
        primo = next((c for c in voce["channels"] if c["type"] == "youtube"), None)
        # Si giudicano i canali YouTube riletti (quelli non riletti hanno numeri vecchi): la scheda resta se
        # almeno uno li passa, e i suoi dati (nome, paese, immagine) vengono dal primo che passa, meglio se è il principale.
        riletti.sort(key=lambda coppia: coppia[0] is not primo)
        passano = [(cv, ca) for cv, ca in riletti
                   if id(cv) not in illeggibili and id(cv) not in nascosti and motivo_criteri(cv, limite_attivita) is None]
        if not passano:
            tutti_riletti = all(any(cv is c for cv, _ in riletti) for c in voce["channels"] if c["type"] == "youtube")
            if not tutti_riletti:
                # Un canale non riletto (quota, errore, handle sparito) ha numeri vecchi: la scheda resta com'era.
                motivo_fuori.append({"id": voce["id"], "motivo": "scheda tenuta: un canale YouTube non è stato riletto in questo giro"})
                continue
            cv0 = riletti[0][0]
            motivo = ("contatore nascosto" if id(cv0) in nascosti
                      else "ultimo contenuto non leggibile (playlist assente o vuota)" if id(cv0) in illeggibili
                      else motivo_criteri(cv0, limite_attivita))
            rimuovere.append(voce["id"])
            motivo_fuori.append({"id": voce["id"], "motivo": motivo})
            continue
        canale_voce, canale = passano[0]
        snippet = canale.get("snippet", {})
        if e_azienda(canale):
            rimuovere.append(voce["id"])
            motivo_fuori.append({"id": voce["id"], "motivo": "canale aziendale (non un creator)"})
            continue
        if snippet.get("country"):
            voce["country"] = snippet["country"]
            voce["country_source"] = fonte_api(canale["id"])
        else:
            # Il paese si tiene solo se il canale lo dichiara: se l'API non lo manda più, esce.
            voce["country"] = None
            voce["country_source"] = None
        voce["name"] = snippet.get("title", voce["name"])
        # Le descrizioni assemblate dal giro precedente seguono il template di questo script:
        # si riscrivono con le regole attuali; quelle verificate a mano (#212) non si toccano.
        argomenti_attuali, da_sigla = argomenti_del(canale)
        lingue_attuali, dichiarata = lingua_del(canale, (voce.get("languages") or ["en"])[0])
        if (voce["description"]["it"].startswith(f"{voce['name']}: canale YouTube su ")
                and voce["description"]["en"].startswith(f"{voce['name']}: YouTube channel about ")):
            # Una scheda generata senza una lingua dichiarata o leggibile dal testo esce: la ricerca che l'ha trovata non la afferma.
            if not dichiarata:
                rimuovere.append(voce["id"])
                motivo_fuori.append({"id": voce["id"], "motivo": "lingua non dichiarata né leggibile dal testo"})
                continue
            if not argomenti_attuali:
                rimuovere.append(voce["id"])
                motivo_fuori.append({"id": voce["id"], "motivo": "fuori argomento"})
                continue
            voce["languages"] = lingue_attuali
            voce["description"] = descrizione_da(voce["name"], argomenti_attuali, da_sigla, voce["languages"][0], dichiarata)
        immagine = immagine_da(canale)
        if immagine:
            immagine["checked_on"] = canale.get("_letto_il", oggi.isoformat())
            voce["image"] = immagine
        passati.add(voce["id"])
        riletti_ok += 1

    per_url: dict[str, dict] = {}
    for voce in voci:
        for canale_voce in voce["channels"]:
            if canale_voce["type"] == "youtube":
                per_url[canale_voce["url"].rstrip("/").casefold()] = voce

    # 2) Ricerche per tema e per nome nei paesi scelti.
    piano: list[tuple[str, str, str]] = []
    for lingua, paesi in PAESI.items():
        for paese in paesi:
            if paesi_scelti and paese not in paesi_scelti:
                continue
            for domanda in RICERCHE[lingua]:
                piano.append((paese, lingua, domanda))
    # Le ricerche extra dopo tutte le prime, a giri: se il tetto arriva, i paesi restano pari.
    for giro in range(2):
        for lingua, paesi in PAESI.items():
            for paese in paesi:
                if paesi_scelti and paese not in paesi_scelti:
                    continue
                piano.append((paese, lingua, RICERCHE_EXTRA[lingua][giro]))
    for paese, nomi in PER_NOME.items():
        if paesi_scelti and paese not in paesi_scelti:
            continue
        lingua = next(l for l, ps in PAESI.items() if paese in ps)
        for nome in nomi:
            piano.append((paese, lingua, nome))

    candidati: dict[str, str] = {}
    fonti_per_id: dict[str, set[str]] = {}
    fonti_ricerche: dict[str, str] = {}
    for paese, lingua, domanda in ([] if parziale or (scoperta is not None and not cerca_anche) else piano):
        if api.ricerche_spese >= max_ricerche:
            motivo_fuori.append({"ricerca": domanda, "motivo": "tetto ricerche raggiunto"})
            parziale = True
            break
        try:
            parametri = {
                "part": "snippet", "q": domanda, "type": "channel", "regionCode": paese,
                "relevanceLanguage": {"zh": "zh-Hans", "zh-TW": "zh-Hant"}.get(lingua, lingua),
                "order": "viewCount", "maxResults": "50",
            }
            risultati = api.cerca(**parametri)
        except QuotaFinita as errore:
            # Quota finita lato Google (anche per ricerche di altri): si tengono i candidati già trovati.
            parziale = True
            motivo_fuori.append({"ricerca": domanda, "motivo": "quota ricerche del giorno finita", "errore": str(errore)[:120]})
            break
        fonte = url_api("search", parametri)
        fonti_ricerche[fonte] = api.letta_il
        for voce_ricerca in risultati.get("items", []):
            identificativo = voce_ricerca.get("id", {}).get("channelId")
            if identificativo:
                candidati.setdefault(identificativo, lingua)
                fonti_per_id.setdefault(identificativo, set()).add(fonte)

    # 3) Dati completi dei candidati nuovi. Gli alias vengono uniti per ID ufficiale.
    scoperti = {}
    if scoperta is not None:
        riferimenti, fonti = scoperta
        parziale |= any(f["errore"] == "lettura fallita" for f in fonti.values())
        for (tipo, nome), urls in riferimenti.items():
            if tipo == "id":
                candidati.setdefault(nome, "en")
                fonti_per_id.setdefault(nome, set()).update(urls)
            elif tipo in {"handle", "username"} and not api.quota_finita:
                try:
                    # La Data API distingue @handle e /user/. Non offre un filtro per /c/.
                    canale = (api.canale_per_handle(nome, solo_handle=True) if tipo == "handle"
                              else api.canale_per_username(nome))
                except QuotaFinita:
                    api.quota_finita = True
                    parziale = True
                    motivo_fuori.append({"motivo": "quota finita risolvendo i riferimenti"})
                    continue
                if canale:
                    canale_id = canale["id"]
                    candidati.setdefault(canale_id, "en")
                    scoperti[canale_id] = canale
                    fonti_per_id.setdefault(canale_id, set()).update(urls)

    id_nuovi = [i for i in candidati if i not in id_in_catalogo and i not in per_canale_api and i not in scoperti]
    per_paese_passati: dict[str | None, int] = {}
    try:
        da_valutare = api.canali(id_nuovi)
    except QuotaFinita as errore:
        parziale = True
        da_valutare = []
        motivo_fuori.append({"motivo": "quota del giorno finita leggendo i candidati", "errore": str(errore)[:120]})
    if api.quota_finita:
        parziale = True
        motivo_fuori.append({"motivo": "quota del giorno finita leggendo i candidati (blocchi già letti tenuti)"})
    aggiunti_per_fonte = {}
    fonti_per_scheda = {}
    da_valutare.extend(c for i, c in scoperti.items() if i not in id_in_catalogo and i not in per_canale_api)
    da_valutare.sort(key=lambda c: c["id"] in CANALI_SECONDARI)
    id_catalogati = id_in_catalogo | per_canale_api.keys()
    for canale in da_valutare:
        statistiche = canale.get("statistics", {})
        snippet = canale.get("snippet", {})
        custom_url = snippet.get("customUrl") or ""
        # Per le schede nuove un custom URL legacy non prova che esista il relativo @handle.
        url = url_canale(custom_url if scoperta is None or custom_url.startswith("@") else None, canale["id"])
        if url.rstrip("/").casefold() in per_url:
            # Canale già in catalogo con un'altra URL: niente scheda doppia, resta quella verificata.
            continue
        principale = CANALI_SECONDARI.get(canale["id"])
        if principale in id_catalogati:
            motivo_fuori.append({"canale": snippet.get("title", canale["id"]), "motivo": "canale secondario",
                                 "fonte": fonte_api(principale)})
            continue
        iscritti = int(statistiche.get("subscriberCount") or 0)
        se_non_passa = {}
        if statistiche.get("hiddenSubscriberCount"):
            se_non_passa = {"motivo": "contatore nascosto"}
        elif iscritti <= MIN_SEGUACI:
            se_non_passa = {"motivo": f"sotto la soglia ({iscritti})"}
        else:
            argomenti, da_sigla = argomenti_del(canale)
            if not argomenti:
                se_non_passa = {"motivo": "fuori argomento"}
        if not se_non_passa and e_azienda(canale):
            se_non_passa = {"motivo": "canale aziendale (non un creator)"}
        playlist = canale.get("contentDetails", {}).get("relatedPlaylists", {}).get("uploads", "")
        try:
            ultimo = api.ultimo_contenuto(playlist) if playlist and not se_non_passa else None
        except QuotaFinita as errore:
            parziale = True
            motivo_fuori.append({"motivo": "quota del giorno finita leggendo le attività", "errore": str(errore)[:120]})
            break
        if not se_non_passa and ultimo is None:
            se_non_passa = {"motivo": "ultimo contenuto non leggibile (playlist assente)"}
        elif not se_non_passa and dt.date.fromisoformat(ultimo) < limite_attivita:
            se_non_passa = {"motivo": f"non attivo da 6 mesi (ultimo {ultimo})"}
        if not se_non_passa and not lingua_del(canale, "en")[1]:
            se_non_passa = {"motivo": "lingua non dichiarata né leggibile dal testo"}
        immagine = immagine_da(canale)
        if scoperta is not None and not se_non_passa and not immagine:
            se_non_passa = {"motivo": "immagine ufficiale assente"}
        if se_non_passa:
            motivo_fuori.append({"canale": snippet.get("title", canale["id"]), **se_non_passa})
            continue
        lingua_ricerca = candidati[canale["id"]]
        lingua_codice, lingua_dichiarata = lingua_del(canale, "zh" if lingua_ricerca.startswith("zh") else lingua_ricerca[:2].lower())
        argomenti, da_sigla = argomenti_del(canale)
        nome = snippet.get("title", "")
        base = slug(nome)
        if not re.findall(r"[a-z0-9]+", togli_accenti(nome).lower()):
            # Nome senza parole ascii (per es. tutto cirillico): la coda dell'id canale lo distingue,
            # ripulita dei caratteri che l'id della scheda non ammette (l'id YouTube ha - e _).
            coda = re.sub(r"[^a-z0-9]+", "-", canale["id"][-8:].lower()).strip("-")
            base = f"canale-{coda}" if coda else "canale"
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
                "url": url,
                "followers": iscritti,
                "followers_source": fonte_api(canale["id"]),
                "followers_checked_on": canale.get("_letto_il", oggi.isoformat()),
                "last_content_on": ultimo,
            }],
            "country": snippet.get("country") or None,
            "country_source": fonte_api(canale["id"]) if snippet.get("country") else None,
            "languages": lingua_codice,
            "content_types": ["youtube"],
            "topics": argomenti,
            "level": livello_del(canale),
            "description": descrizione_da(nome, argomenti, da_sigla, lingua_codice[0], lingua_dichiarata),
            "image": None,
        }
        if immagine:
            immagine["checked_on"] = canale.get("_letto_il", oggi.isoformat())
            voce_nuova["image"] = immagine
        fonti_scheda = sorted(fonti_per_id.get(canale["id"], ()))
        if fonti_scheda:
            fonti_per_scheda[identificativo] = fonti_scheda
        for fonte in fonti_scheda:
            aggiunti_per_fonte[fonte] = aggiunti_per_fonte.get(fonte, 0) + 1
        voci.append(voce_nuova)
        id_catalogati.add(canale["id"])
        per_id[identificativo] = voce_nuova
        per_url[voce_nuova["channels"][0]["url"].rstrip("/").casefold()] = voce_nuova
        passati.add(identificativo)
        per_paese_passati[voce_nuova["country"]] = per_paese_passati.get(voce_nuova["country"], 0) + 1

    # 4) Scrittura: stesso ordine sempre (iscritti decrescente, poi nome) e stesso formato, in modo
    # atomico. La data del controllo è di oggi solo se il giro è completo; altrimenti il giro è parziale.
    rimossi = set(rimuovere)
    voci[:] = [voce for voce in voci if voce["id"] not in rimossi]
    doc["entries"] = ordina(voci)
    if not parziale:
        doc["checked_on"] = oggi.isoformat()
    scrivi_atomico(DATI, json.dumps(doc, ensure_ascii=False, indent=2) + "\n")
    per_paese_totale: dict[str, int] = {}
    for voce in doc["entries"]:
        chiave = voce.get("country") or "non dichiarato"
        per_paese_totale[chiave] = per_paese_totale.get(chiave, 0) + 1
    rapporto = {
        "giorno": oggi.isoformat(),
        "completo": not parziale,
        "voci": len(doc["entries"]),
        "riletti": riletti_ok,
        "nuovi": sum(per_paese_passati.values()),
        "rimossi": len(rimossi),
        "per_paese": per_paese_totale,
        "sotto_quota_50": sorted(
            [(p, n) for p, n in per_paese_totale.items() if p != "non dichiarato" and n < CARTELLA_PAESI],
            key=lambda riga: riga[1],
        ),
        "fuori": motivo_fuori,
        "unita": api.unita_spese,
        "ricerche": api.ricerche_spese,
    }
    if scoperta is not None:
        rapporto["scoperta"] = rapporto_fonti(*scoperta)
        rapporto["nuovi_per_fonte"] = dict(sorted(aggiunti_per_fonte.items()))
        rapporto["fonti_per_scheda"] = fonti_per_scheda
        if cerca_anche:
            rapporto["fonti_ricerche"] = fonti_ricerche
    scrivi_atomico(REPORT, json.dumps(rapporto, ensure_ascii=False, indent=2) + "\n")
    print(f"Scritte {len(doc['entries'])} voci ({riletti_ok} rilette, {rapporto['nuovi']} nuove, {rapporto['rimossi']} uscite)"
          f"{' · GIRO PARZIALE (quota o tetto)' if parziale else ''}; "
          f"ricerche {api.ricerche_spese}, unità {api.unita_spese}. Report: {REPORT}")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--piano", action="store_true", help="stampa le ricerche previste")
    parser.add_argument("--check", action="store_true", help="controlla creator.json (ordine e immagini)")
    parser.add_argument("--aggiorna", action="store_true", help="rilegge i canali e riscrive creator.json")
    parser.add_argument("--scopri", action="store_true", help="elenca candidati pubblici senza chiave YouTube")
    parser.add_argument("--da-fonti", action="store_true", help="con --aggiorna, usa le fonti pubbliche invece della ricerca API")
    parser.add_argument("--cerca-anche", action="store_true", help="con --da-fonti, aggiunge la ricerca YouTube nei paesi scelti")
    parser.add_argument("--lista", action="append", default=[], metavar="OWNER/REPO",
                        help="lista GitHub pubblica aggiuntiva, anche trovata su awesome.ecosyste.ms")
    parser.add_argument("--paesi", default="", help="limita --aggiorna a questi paesi (es. IT,DE)")
    parser.add_argument("--max-ricerche", type=int, default=90, help="tetto search.list per giro")
    parser.add_argument("--nocache", action="store_true", help="ignora la cache delle risposte")
    argomenti = parser.parse_args()
    if argomenti.piano:
        comando_piano()
        return 0
    if argomenti.check:
        return comando_check()
    if any(not REPO_GITHUB.fullmatch(nome) or any(p in {".", ".."} for p in nome.split("/"))
           for nome in argomenti.lista):
        parser.error("--lista richiede OWNER/REPO")
    if argomenti.da_fonti and not argomenti.aggiorna:
        parser.error("--da-fonti richiede --aggiorna")
    if argomenti.cerca_anche and not (argomenti.da_fonti and argomenti.paesi):
        parser.error("--cerca-anche richiede --da-fonti e --paesi")
    if argomenti.da_fonti and argomenti.paesi and not argomenti.cerca_anche:
        parser.error("--da-fonti usa --paesi solo con --cerca-anche")
    if argomenti.lista and not (argomenti.scopri or argomenti.da_fonti):
        parser.error("--lista richiede --scopri o --da-fonti")
    if argomenti.scopri:
        print(json.dumps(rapporto_fonti(*scopri_fonti(dt.date.today(), argomenti.lista)), ensure_ascii=False, indent=2))
        return 0
    if argomenti.aggiorna:
        paesi = [p.strip().upper() for p in argomenti.paesi.split(",") if p.strip()]
        oggi = dt.date.today()
        scoperta = (scopri_fonti(oggi, argomenti.lista)
                    if argomenti.da_fonti and os.environ.get("YOUTUBE_API_KEY", "").strip() else None)
        return comando_aggiorna(oggi, paesi, argomenti.max_ricerche, not argomenti.nocache,
                                transport=_leggi_url, scoperta=scoperta, cerca_anche=argomenti.cerca_anche)
    parser.print_help()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
