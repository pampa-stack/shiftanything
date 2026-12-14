"""Fonti gratuite per la scheda AI verso 10.000+ voci (0.30, PR 8, #578).

    python3 tools/ai_fonti.py scopri --out candidati-fonti.jsonl [--oggi AAAA-MM-GG] [--min-stelle 100] [--fonti topic,registro,liste,hf]
    python3 tools/ai_fonti.py conta  --in candidati-fonti.jsonl      # voci per fonte e per tipo, doppioni, filtri

Quattro fonti, tutte gratuite: ricerca GitHub per topic (`gh`, già autenticato), registro MCP ufficiale
(registry.modelcontextprotocol.io), liste awesome (link a repo GitHub) e Hugging Face (Space con il tag `mcp-server`).
Ogni candidato ha una chiave unica: `owner/repo` in minuscolo per GitHub (il nome canonico che risponde GitHub, quindi i
rinomini e le maiuscole non fanno doppioni), `registro:<nome>` per un server del registro senza repo GitHub e
`hf:spaces/<owner>/<nome>` per i Space. Una voce trovata da più fonti resta una sola, con tutte le fonti elencate.

Il testo di descrizioni, liste e registri è un dato: non si esegue e non si copia nelle schede (i testi delle schede restano
nostri). Il token di `gh` e `HF_TOKEN` non si stampano mai. Le richieste sono poche e distanziate (`PAUSA_*`).

Questo script non scrive `ai.json`: produce i candidati. Tetto e feed firmato sono la PR 7; il tipo qui è una stima dai
topic e dal nome (`tipo_stimato`), che la PR 4/7 conferma guardando i file del repo.
"""

import argparse
import datetime
import json
import os
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ai_catalogo as base  # noqa: E402

MIN_STELLE_FONTI = 100  # la soglia di ai.json (oltre 1.000) resta per le voci con testi nostri; per i candidati si scende a 100
MESI = base.MESI
PAUSA_RICERCA = 2.6  # secondi: la ricerca GitHub ammette 30 richieste al minuto
PAUSA_REGISTRO = 0.3
PAUSA_HF = 1.5
MAX_RISULTATI_RICERCA = 1000  # tetto della ricerca GitHub per una sola interrogazione
PER_PAGINA = 100
TENTATIVI = 4
TIPI = ("repo", "mcp", "skill")

TOPIC = [
    "mcp", "mcp-server", "mcp-client", "model-context-protocol", "claude-code", "claude-skills", "agent-skills",
    "agent-skill", "claude-code-skills", "ai-agents", "ai-agent", "agents", "llm-agent", "llm", "llm-apps", "rag",
    "langchain", "llamaindex", "openai", "chatgpt", "ollama", "generative-ai", "autonomous-agents", "multi-agent",
    "agentic-ai", "agentic-workflow", "prompt-engineering", "copilot", "cursor", "codex", "gemini", "anthropic",
    "claude", "ai-tools", "local-llm", "llama", "ai-assistant", "chatbot", "vector-database", "embeddings",
]
LISTE_EXTRA = [
    "wong2/awesome-mcp-servers", "travisvn/awesome-claude-skills", "jamesmurdza/awesome-ai-devtools",
    "Prat011/awesome-llm-skills", "tolkonepiu/best-of-mcp-servers",
]
LISTE = list(dict.fromkeys(base.LISTE + LISTE_EXTRA))
# Indizio di tipo dal nome dell'elenco (solo se topic e nome non dicono altro).
TIPO_LISTA = {"awesome-mcp-servers": "mcp", "best-of-mcp-servers": "mcp", "awesome-agent-skills": "skill",
              "awesome-claude-skills": "skill", "awesome-llm-skills": "skill"}
TOPIC_MCP = {"mcp", "mcp-server", "mcp-servers", "mcp-client", "model-context-protocol"}
TOPIC_SKILL = {"agent-skills", "agent-skill", "claude-skills", "claude-skill", "claude-code-skills", "skills", "anthropic-skills"}
# Segnala (non esclude) i repo che sembrano aggirare una piattaforma o copiare altrui: li decide una persona, PR 7.
DA_RIVEDERE = re.compile(r"watermark|captcha|anti-?bot|bypass|paywall|scraper|crack|jailbreak|uncensored|abliterat", re.I)
GITHUB_URL = re.compile(r"^https?://github\.com/([A-Za-z0-9][A-Za-z0-9-]{0,38})/([A-Za-z0-9._-]{1,100}?)(?:\.git)?/?(?:[#?].*)?$")


class Errore(base.Errore):
    pass


# ---------------------------------------------------------------- regole pure

def chiave_github(nome):
    return nome.strip().lower()


def nome_da_url(url):
    """`owner/repo` da un indirizzo GitHub (anche con .git, slash finale, sottocartella ignorata), altrimenti None."""
    if not isinstance(url, str):
        return None
    corrisp = GITHUB_URL.match(url.strip().split("/tree/")[0].split("/blob/")[0])
    if not corrisp:
        return None
    proprietario, repo = corrisp.groups()
    if proprietario.lower() in base.RISERVATI or repo.startswith("."):
        return None
    return f"{proprietario}/{repo}"


def tipo_stimato(argomenti, nome, indizio=None):
    topic = {a.lower() for a in argomenti}
    basso = nome.lower()
    if topic & TOPIC_MCP or re.search(r"(^|[-_/])mcp([-_]|$)", basso):
        return "mcp"
    if topic & TOPIC_SKILL or re.search(r"skills?($|[-_])", basso.split("/")[-1]):
        return "skill"
    return indizio if indizio in TIPI else "repo"


def passa(fatti, oggi, min_stelle):
    """Stelle ≥ soglia, ultimo commit negli ultimi 6 mesi (non nel futuro), né archiviato né fork."""
    commit = fatti.get("ultimo_commit")
    if not commit or fatti.get("archiviato") or fatti.get("fork"):
        return False
    try:
        giorno = base.data_iso(commit[:10])
    except ValueError:
        return False
    return fatti.get("stelle", 0) >= min_stelle and base.mesi_prima(oggi, MESI) <= giorno <= oggi


def unisci(archivio, candidato):
    """Aggiunge il candidato all'archivio (chiave → voce) senza doppioni: le fonti si sommano, il tipo più specifico vince."""
    chiave = candidato["chiave"]
    esistente = archivio.get(chiave)
    if not esistente:
        archivio[chiave] = {**candidato, "fonti": sorted(set(candidato["fonti"]))}
        return archivio[chiave]
    esistente["fonti"] = sorted(set(esistente["fonti"]) | set(candidato["fonti"]))
    if esistente["tipo_stimato"] == "repo" and candidato["tipo_stimato"] != "repo":
        esistente["tipo_stimato"] = candidato["tipo_stimato"]
    for campo in ("stelle", "ultimo_commit", "licenza", "descrizione_fonte", "argomenti", "github"):
        if not esistente.get(campo) and candidato.get(campo):
            esistente[campo] = candidato[campo]
    return esistente


def da_fatti_github(fatti, fonte, indizio=None):
    nome = fatti["nome"]
    return {
        "chiave": chiave_github(nome), "github": nome, "url": f"https://github.com/{nome}", "fonti": [fonte],
        "tipo_stimato": tipo_stimato(fatti.get("argomenti", []), nome, indizio),
        "stelle": fatti["stelle"], "ultimo_commit": (fatti.get("ultimo_commit") or "")[:10], "licenza": fatti.get("licenza"),
        "argomenti": fatti.get("argomenti", []), "da_rivedere": bool(DA_RIVEDERE.search(
            nome + " " + " ".join(fatti.get("argomenti", [])) + " " + (fatti.get("descrizione") or ""))),
    }


# ---------------------------------------------------------------- rete

def _pausa(secondi):
    time.sleep(secondi)


def gh_json(argomenti, pausa=_pausa):
    """`gh api` con nuovi tentativi se GitHub chiede di rallentare. Non stampa mai il token."""
    ultimo = ""
    for tentativo in range(TENTATIVI):
        try:
            return json.loads(base.gh(argomenti))
        except base.Errore as errore:
            ultimo = str(errore)
            if not re.search(r"rate limit|403|429|abuse|secondary", ultimo, re.I):
                raise
            pausa(30 * (tentativo + 1))
    raise Errore(f"E_RETE: GitHub continua a chiedere di rallentare ({ultimo[:120]})")


def http_json(url, intestazioni=None, pausa=_pausa):
    """GET JSON con rispetto di `retryAfter`/`Retry-After`; HF_TOKEN, se c'è, va solo nell'intestazione."""
    richiesta = urllib.request.Request(url, headers={"User-Agent": "ShiftAnything-fonti/0.30", "Accept": "application/json", **(intestazioni or {})})
    for tentativo in range(TENTATIVI):
        try:
            with urllib.request.urlopen(richiesta, timeout=60) as risposta:
                return json.loads(risposta.read().decode("utf-8")), dict(risposta.headers)
        except urllib.error.HTTPError as errore:
            if errore.code not in (429, 503) or tentativo == TENTATIVI - 1:
                raise Errore(f"E_RETE: {urllib.parse.urlsplit(url).netloc} risponde {errore.code}")
            attesa = errore.headers.get("Retry-After")
            pausa(min(int(attesa), 120) + 1 if attesa and attesa.isdigit() else 30 * (tentativo + 1))
        except (urllib.error.URLError, TimeoutError, ValueError):
            if tentativo == TENTATIVI - 1:
                raise Errore(f"E_RETE: {urllib.parse.urlsplit(url).netloc} non risponde")
            pausa(10 * (tentativo + 1))
    raise Errore("E_RETE: irraggiungibile")


def graphql_con_riprova(argomenti, pausa=_pausa):
    """`gh api graphql` che riprova su 502/503/504 e sui limiti di GitHub (un lotto su 90 non deve buttare 30 minuti di lavoro)."""
    ultimo = ""
    for tentativo in range(TENTATIVI + 2):
        try:
            return base.gh_graphql(argomenti)
        except base.Errore as errore:
            ultimo = str(errore)
            if not re.search(r"50[234]|rate limit|403|429|timeout|timed out", ultimo, re.I):
                raise
            pausa(20 * (tentativo + 1))
    raise Errore(f"E_RETE: GraphQL non risponde dopo {TENTATIVI + 2} tentativi ({ultimo[:120]})")


# ---------------------------------------------------------------- fonte 1: GitHub per topic

def interrogazione(topic, da_stelle, a_stelle, dal):
    tetto = "*" if a_stelle is None else str(a_stelle)
    return f"topic:{topic} stars:{da_stelle}..{tetto} pushed:>={dal} fork:false archived:false"


def ricerca_topic(topic, min_stelle, oggi, cerca=None, pausa=_pausa):
    """Tutti i repo di un topic sopra soglia. La ricerca GitHub dà al massimo 1.000 risultati per interrogazione:
    se una fascia di stelle ne ha di più si divide a metà finché ogni fascia sta sotto il tetto."""
    cerca = cerca or (lambda q, pagina: gh_json(["api", "-X", "GET", "search/repositories", "-f", f"q={q}", "-f", f"per_page={PER_PAGINA}",
                                                 "-f", f"page={pagina}", "-f", "sort=stars"]))
    dal = base.mesi_prima(oggi, MESI).isoformat()
    trovati = {}

    def fascia(da_stelle, a_stelle):
        q = interrogazione(topic, da_stelle, a_stelle, dal)
        prima = cerca(q, 1)
        pausa(PAUSA_RICERCA)
        totale = prima.get("total_count", 0)
        if totale > MAX_RISULTATI_RICERCA and (a_stelle is None or a_stelle > da_stelle):
            alto = a_stelle if a_stelle is not None else max((i["stargazers_count"] for i in prima.get("items", [])), default=da_stelle)
            meta = (da_stelle + alto) // 2
            if meta >= da_stelle and meta < alto:
                fascia(meta + 1, a_stelle)
                fascia(da_stelle, meta)
                return
        pagina, items = 1, prima.get("items", [])
        while items:
            for item in items:
                trovati[item["full_name"]] = item
            if pagina * PER_PAGINA >= min(totale, MAX_RISULTATI_RICERCA):
                break
            pagina += 1
            items = cerca(q, pagina).get("items", [])
            pausa(PAUSA_RICERCA)

    fascia(min_stelle, None)
    return list(trovati.values())


def fatti_da_item(item):
    return {
        "nome": item["full_name"], "stelle": item["stargazers_count"], "archiviato": item.get("archived", False),
        "fork": item.get("fork", False), "licenza": (item.get("license") or {}).get("spdx_id"),
        "ultimo_commit": item.get("pushed_at"), "descrizione": item.get("description") or "", "argomenti": item.get("topics", []),
    }


def fonte_topic(archivio, oggi, min_stelle, topics=None, cerca=None, pausa=_pausa, avanzamento=None):
    quanti = {}
    for topic in topics or TOPIC:
        trovati = ricerca_topic(topic, min_stelle, oggi, cerca, pausa)
        quanti[topic] = len(trovati)
        for item in trovati:
            fatti = fatti_da_item(item)
            if passa(fatti, oggi, min_stelle):
                unisci(archivio, da_fatti_github(fatti, "github-topic"))
        if avanzamento:
            avanzamento(f"topic {topic}: {len(trovati)} repo, archivio {len(archivio)}")
    return quanti


# ---------------------------------------------------------------- fonte 2: registro MCP ufficiale

REGISTRO = "https://registry.modelcontextprotocol.io/v0/servers"


def fonte_registro(archivio, oggi, leggi=None, pausa=_pausa, avanzamento=None):
    """Server MCP attivi e ultima versione. Con repo GitHub: la voce si fonde con quella di GitHub (stelle da `risolvi_github`).
    Senza repo (solo indirizzo remoto): voce a sé con chiave `registro:<nome>`. Ritorna i conteggi."""
    leggi = leggi or (lambda url: http_json(url, pausa=pausa)[0])
    cursore, visti, conteggio = None, set(), {"server": 0, "con_github": 0, "senza_github": 0, "non_attivi": 0}
    daverificare = {}  # nome github → indizio
    while True:
        url = f"{REGISTRO}?limit=100" + (f"&cursor={urllib.parse.quote(cursore)}" if cursore else "")
        pagina = leggi(url)
        for riga in pagina.get("servers", []):
            server = riga.get("server", {})
            ufficiale = (riga.get("_meta") or {}).get("io.modelcontextprotocol.registry/official", {})
            nome = server.get("name")
            if not nome or nome in visti or ufficiale.get("isLatest") is False:
                continue
            visti.add(nome)
            if ufficiale.get("status", "active") != "active":
                conteggio["non_attivi"] += 1
                continue
            conteggio["server"] += 1
            gh_nome = nome_da_url((server.get("repository") or {}).get("url"))
            if gh_nome:
                conteggio["con_github"] += 1
                daverificare[chiave_github(gh_nome)] = gh_nome
            else:
                conteggio["senza_github"] += 1
                sito = server.get("websiteUrl") or ((server.get("remotes") or [{}])[0].get("url"))
                unisci(archivio, {
                    "chiave": f"registro:{nome.lower()}", "github": None, "url": sito or "", "fonti": ["registro-mcp"],
                    "tipo_stimato": "mcp", "stelle": None, "ultimo_commit": (ufficiale.get("updatedAt") or "")[:10],
                    "licenza": None, "argomenti": [], "da_rivedere": False,
                })
        cursore = (pagina.get("metadata") or {}).get("nextCursor")
        if avanzamento:
            avanzamento(f"registro: {conteggio['server']} server")
        if not cursore or not pagina.get("servers"):
            break
        pausa(PAUSA_REGISTRO)
    return conteggio, daverificare


# ---------------------------------------------------------------- fonte 3: liste awesome

def fonte_liste(liste, leggi=None):
    """Nomi `owner/repo` linkati dalle liste, con l'indizio di tipo della lista. Solo i link, mai il testo."""
    leggi = leggi or base.leggi_elenco
    nomi, conteggi = {}, {}
    for lista in liste:
        try:
            trovati = base.estrai_repo(leggi(lista))
        except base.Errore as errore:
            conteggi[lista] = f"errore: {str(errore)[:80]}"
            continue
        conteggi[lista] = len(trovati)
        indizio = TIPO_LISTA.get(lista.split("/")[1].lower())
        for nome in trovati:
            nomi.setdefault(nome, {"liste": set(), "indizio": indizio})["liste"].add(lista.split("/")[1])
            if indizio and not nomi[nome]["indizio"]:
                nomi[nome]["indizio"] = indizio
    return nomi, conteggi


# ---------------------------------------------------------------- fonte 4: Hugging Face

HF_SPACES = "https://huggingface.co/api/spaces"


def fonte_hf(archivio, oggi, min_like=10, leggi=None, pausa=_pausa, avanzamento=None):
    """Space con il tag `mcp-server` (sono server MCP ospitati), con almeno `min_like` like. Voci non-GitHub: chiave `hf:spaces/...`.
    I modelli non sono voci installabili per i nostri tre tipi e restano fuori."""
    token = os.environ.get("HF_TOKEN")
    intestazioni = {"Authorization": f"Bearer {token}"} if token else {}
    leggi = leggi or (lambda url: http_json(url, intestazioni, pausa))
    url = f"{HF_SPACES}?filter=mcp-server&limit=100&sort=likes&direction=-1&full=true"
    visti, conteggio = 0, {"space": 0, "sotto_soglia": 0, "senza_data": 0}
    while url:
        risposta, testate = leggi(url)
        for space in risposta:
            visti += 1
            nome = space.get("id")
            if not nome:
                continue
            if space.get("likes", 0) < min_like:
                conteggio["sotto_soglia"] += 1
                continue
            data = (space.get("lastModified") or "")[:10]
            if not data:
                conteggio["senza_data"] += 1
                continue
            if not (base.mesi_prima(oggi, MESI) <= base.data_iso(data) <= oggi):
                continue
            conteggio["space"] += 1
            unisci(archivio, {
                "chiave": f"hf:spaces/{nome.lower()}", "github": None, "url": f"https://huggingface.co/spaces/{nome}",
                "fonti": ["hugging-face"], "tipo_stimato": "mcp", "stelle": space.get("likes", 0), "ultimo_commit": data,
                "licenza": None, "argomenti": [], "da_rivedere": False,
            })
        url = _link_successivo(testate)
        if avanzamento:
            avanzamento(f"hugging face: {visti} space letti")
        if url:
            pausa(PAUSA_HF)
    return conteggio


def _link_successivo(testate):
    for chiave, valore in (testate or {}).items():
        if chiave.lower() == "link":
            corrisp = re.search(r'<([^>]+)>\s*;\s*rel="next"', valore)
            if corrisp:
                return corrisp.group(1)
    return None


# ---------------------------------------------------------------- conteggi e controlli

def conteggi(archivio):
    per_fonte, per_tipo, per_fonte_tipo = {}, {}, {}
    for voce in archivio.values():
        per_tipo[voce["tipo_stimato"]] = per_tipo.get(voce["tipo_stimato"], 0) + 1
        for fonte in voce["fonti"]:
            per_fonte[fonte] = per_fonte.get(fonte, 0) + 1
            per_fonte_tipo.setdefault(fonte, {})
            per_fonte_tipo[fonte][voce["tipo_stimato"]] = per_fonte_tipo[fonte].get(voce["tipo_stimato"], 0) + 1
    solo = {}
    for voce in archivio.values():
        if len(voce["fonti"]) == 1:
            solo[voce["fonti"][0]] = solo.get(voce["fonti"][0], 0) + 1
    return {
        "totale": len(archivio), "per_tipo": dict(sorted(per_tipo.items())), "per_fonte": dict(sorted(per_fonte.items())),
        "per_fonte_e_tipo": {k: dict(sorted(v.items())) for k, v in sorted(per_fonte_tipo.items())},
        "trovate_solo_da": dict(sorted(solo.items())), "su_piu_fonti": sum(1 for v in archivio.values() if len(v["fonti"]) > 1),
        "da_rivedere": sum(1 for v in archivio.values() if v.get("da_rivedere")),
        "con_github": sum(1 for v in archivio.values() if v.get("github")),
    }


def doppioni(voci):
    """Chiavi ripetute, e voci GitHub e non-GitHub che puntano allo stesso repo. Vuoto = nessun doppione."""
    viste, ripetute = set(), []
    github = {}
    for voce in voci:
        if voce["chiave"] in viste:
            ripetute.append(voce["chiave"])
        viste.add(voce["chiave"])
        if voce.get("github"):
            if chiave_github(voce["github"]) != voce["chiave"]:
                ripetute.append(f"{voce['chiave']} (chiave diversa dal repo {voce['github']})")
            github.setdefault(chiave_github(voce["github"]), []).append(voce["chiave"])
    ripetute += [f"{repo} ×{len(chiavi)}" for repo, chiavi in github.items() if len(chiavi) > 1]
    return sorted(set(ripetute))


def scrivi(archivio, percorso):
    voci = sorted(archivio.values(), key=lambda v: (-(v["stelle"] or 0), v["chiave"]))
    testo = "".join(json.dumps(v, ensure_ascii=False, sort_keys=True) + "\n" for v in voci)
    Path(percorso).write_text(testo, encoding="utf-8")
    return len(voci)


def leggi_candidati(percorso):
    return [json.loads(riga) for riga in Path(percorso).read_text(encoding="utf-8").splitlines() if riga.strip()]


def scopri(oggi, min_stelle=MIN_STELLE_FONTI, fonti=("topic", "registro", "liste", "hf"), avanzamento=lambda t: print(t, flush=True), punto=None):
    """`punto` = percorso di un file di ripresa: dopo ogni fonte lunga si salva, e una nuova esecuzione riparte da lì."""
    archivio, rapporto = {}, {"fonti_usate": list(fonti)}
    if punto and Path(punto).exists():
        salvato = json.loads(Path(punto).read_text(encoding="utf-8"))
        if salvato.get("oggi") == oggi.isoformat() and salvato.get("min_stelle") == min_stelle:
            archivio, rapporto = salvato["archivio"], salvato["rapporto"]
            avanzamento(f"ripresa: {len(archivio)} voci già raccolte")

    def salva():
        if punto:
            Path(punto).write_text(json.dumps({"oggi": oggi.isoformat(), "min_stelle": min_stelle, "archivio": archivio, "rapporto": rapporto},
                                              ensure_ascii=False), encoding="utf-8")

    if "topic" in fonti and "topic" not in rapporto:
        rapporto["topic"] = fonte_topic(archivio, oggi, min_stelle, avanzamento=avanzamento)
        salva()
    da_risolvere, indizi = {}, {}
    if "registro" in fonti:
        rapporto["registro"], nomi_registro = fonte_registro(archivio, oggi, avanzamento=avanzamento)
        for chiave, nome in nomi_registro.items():
            da_risolvere[chiave] = nome
            indizi[nome] = "mcp"
    if "liste" in fonti:
        nomi_liste, rapporto["liste"] = fonte_liste(LISTE)
        for nome, info in nomi_liste.items():
            da_risolvere.setdefault(nome.lower(), nome)
            if info["indizio"]:
                indizi.setdefault(nome, info["indizio"])
        rapporto["liste_link_unici"] = len(nomi_liste)
    # I nomi del registro e delle liste si risolvono insieme: una sola interrogazione per repo, fonti attribuite dopo.
    if da_risolvere:
        nomi = sorted(da_risolvere.values())
        fatti = base.fatti_github(nomi, graphql_con_riprova)
        rapporto["risolti_github"] = len(fatti)
        in_registro = {chiave_github(n) for n in (nomi_registro if "registro" in fonti else {})}
        in_liste = {n.lower() for n in (nomi_liste if "liste" in fonti else {})}
        for nome, valori in fatti.items():
            if not passa(valori, oggi, min_stelle):
                continue
            fonti_voce = []
            if chiave_github(nome) in in_registro:
                fonti_voce.append("registro-mcp")
            if chiave_github(nome) in in_liste:
                fonti_voce.append("liste-awesome")
            voce = da_fatti_github(valori, fonti_voce[0] if fonti_voce else "liste-awesome", indizi.get(nome))
            voce["fonti"] = fonti_voce or ["liste-awesome"]
            unisci(archivio, voce)
    if "hf" in fonti:
        rapporto["hf"] = fonte_hf(archivio, oggi, avanzamento=avanzamento)
    salva()
    return archivio, rapporto


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sotto = parser.add_subparsers(dest="comando", required=True)
    s = sotto.add_parser("scopri")
    s.add_argument("--out", required=True)
    s.add_argument("--oggi")
    s.add_argument("--min-stelle", type=int, default=MIN_STELLE_FONTI)
    s.add_argument("--fonti", default="topic,registro,liste,hf")
    s.add_argument("--ripresa", help="file dove salvare i risultati parziali e da cui riprendere")
    c = sotto.add_parser("conta")
    c.add_argument("--in", dest="ingresso", required=True)
    argomenti = parser.parse_args(argv)
    try:
        if argomenti.comando == "scopri":
            archivio, rapporto = scopri(base.oggi_da(argomenti.oggi), argomenti.min_stelle, tuple(argomenti.fonti.split(",")), punto=argomenti.ripresa)
            scrivi(archivio, argomenti.out)
            print(json.dumps({"rapporto": rapporto, "conteggi": conteggi(archivio), "doppioni": doppioni(archivio.values())},
                             ensure_ascii=False, indent=2))
        else:
            voci = leggi_candidati(argomenti.ingresso)
            archivio = {v["chiave"]: v for v in voci}
            print(json.dumps({"conteggi": conteggi(archivio), "doppioni": doppioni(voci)}, ensure_ascii=False, indent=2))
    except base.Errore as errore:
        print(errore, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
