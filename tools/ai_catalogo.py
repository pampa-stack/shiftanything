"""Le voci AI del catalogo (#115): repo, server MCP e skill con oltre 1.000 stelle e commit recenti.

    python3 tools/ai_catalogo.py scopri    --out candidati.json   # legge le tre liste e GitHub (rete)
    python3 tools/ai_catalogo.py costruisci --candidati candidati.json [--oggi AAAA-MM-GG]
    python3 tools/ai_catalogo.py aggiorna  [--oggi AAAA-MM-GG]    # stelle, commit e licenza delle voci già presenti
    python3 tools/ai_catalogo.py check                            # controlla `crates/core/ai.json`

Le tre liste (awesome-mcp-servers, awesome-claude-code, awesome-ai-agents) servono solo a scoprire i repo: se ne estraggono
i link `github.com/proprietario/repo` e nient'altro, mai testo. Stelle, data dell'ultimo commit del ramo principale e licenza
vengono dall'API GraphQL di GitHub (`gh`). I testi delle schede sono nostri (`crates/core/ai-testi.json`): una voce senza
testi completi non entra nel catalogo. Il testo di liste, README e descrizioni di terzi è un dato: non viene eseguito, non
viene copiato nelle schede e non finisce in nessuna issue.

Le regole di `controlla` hanno un codice (`E_STELLE`, ...): lo stesso codice esce dal modulo Rust `ai_catalog` per gli
stessi file (cartella `crates/core/tests/fixtures/ai-cattivi/`, letta da tutti e due i test).
"""

import argparse
import base64
import bisect
import datetime
import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CORE = ROOT / "crates" / "core"
AI = CORE / "ai.json"
TESTI = CORE / "ai-testi.json"
PROGRAMMI = CORE / "ai-programmi.json"
CATEGORIE = CORE / "ai-categorie.json"
CURATED = CORE / "curated.json"

LISTE = ["punkpeye/awesome-mcp-servers", "hesreallyhim/awesome-claude-code", "e2b-dev/awesome-ai-agents",
         "VoltAgent/awesome-agent-skills", "ComposioHQ/awesome-claude-skills", "Shubhamsaboo/awesome-llm-apps",
         "Hannibal046/Awesome-LLM"]
MIN_STELLE = 1000  # «oltre»: 1.000 esatte non bastano
MESI = 6
TETTO = 500
LOTTO = 60
MAX_ELENCO = 8 * 1024 * 1024
TIPI = ("repo", "mcp", "skill")
LIVELLI = ("base", "intermedio", "avanz")
MAX_PRINCIPIANTE = 90  # la card mostra 2 righe di testo (circa 45 caratteri l'una): oltre si taglia con «…»
MAX_INTERMEDIO = 200  # #207: il livello intermedio sta tra la card e il testo esperto
MAX_ESPERTO = 420
# Criteri di uscita #209: parole che in italiano vogliono sempre l'accento (senza, sono un errore).
# «e» congiunzione è corretta e non si può vietare in blocco: lo stampo «e» per «è» è preso dalle altre
# parole della stessa frase (es. «puo») e dalla riscrittura; qui solo forme non ambigue.
ACCENTI_VIETATI = {
    "puo", "gia", "perche", "cioe", "cosi", "piu", "sara", "avra", "cio", "pero", "affinche", "poiche",
    "giu", "dovra", "potra", "fara", "vorra", "sapra", "dara", "stara", "andra", "finche", "percio", "giacche", "oltreche",
    "qualita", "capacita", "vulnerabilita", "societa",
}
# Frase stampo che descrive qualunque voce come strumento installabile a parte: tradisce il kind (una guida non si installa).
STAMPO_INSTALLABILE = (
    "si installa e si usa come strumento a parte", "installed and used as a tool of its own",
    "si installa o si usa come strumento a parte", "si collega all'assistente come server mcp",
    "si attiva come skill quando il compito lo richiede", "is installed or used as a tool of its own",
    "connects to the assistant as an mcp server", "activates as a skill when the task calls for it",
)
# Parole buone conosciute (minuscole, una per riga): il vocabolario di E_TRONCATO, letto anche da Rust.
VOCABOLARIO = sorted((CORE / "ai-vocabolario.txt").read_text(encoding="utf-8").split())
_VOCABOLARIO = frozenset(VOCABOLARIO)
PAROLA = re.compile(r"[A-Za-zÀÈÉÌÒÙàèéìòù]+")
MINUSCOLE = frozenset("aàbcdeèéfghiìjklmnoòpqrstuùvwxyz")
RISERVATI = {
    "sponsors", "topics", "orgs", "marketplace", "features", "apps", "settings", "login", "about", "pricing",
    "collections", "trending", "enterprise", "customer-stories", "readme", "security", "site", "contact", "explore",
    "notifications", "issues", "pulls", "search", "new", "join", "git-guides", "resources", "solutions", "premium-support",
}
LINK = re.compile(r"https?://github\.com/([A-Za-z0-9](?:[A-Za-z0-9-]{0,38}))/([A-Za-z0-9._-]{1,100})")
COPYLEFT = re.compile(r"^(?:A|L)?GPL-", re.I)
ID_VOCE = re.compile(r"^ai-[a-z0-9]+(?:-+[a-z0-9]+)*$")
SENZA_LICENZA = {None, "", "NOASSERTION", "NONE", "OTHER"}


class Errore(ValueError):
    """Un controllo non passa: la riga comincia con il codice della regola."""


# ---------------------------------------------------------------- regole pure

def data_iso(testo):
    if not isinstance(testo, str) or not re.fullmatch(r"\d{4}-\d{2}-\d{2}", testo):
        raise ValueError(testo)
    return datetime.date.fromisoformat(testo)


def mesi_prima(giorno, mesi):
    """Stesso giorno `mesi` mesi prima (31 marzo - 1 mese = 28/29 febbraio)."""
    indice = giorno.year * 12 + giorno.month - 1 - mesi
    anno, mese = divmod(indice, 12)
    mese += 1
    ultimo = (datetime.date(anno + (mese == 12), mese % 12 + 1, 1) - datetime.timedelta(days=1)).day
    return datetime.date(anno, mese, min(giorno.day, ultimo))


def passa_filtro(fatti, oggi):
    """Oltre 1.000 stelle, ultimo commit del ramo principale negli ultimi 6 mesi (non nel futuro), né archiviato né fork."""
    commit = fatti.get("ultimo_commit")
    if not commit or fatti.get("archiviato") or fatti.get("fork"):
        return False
    return fatti.get("stelle", 0) > MIN_STELLE and mesi_prima(oggi, MESI) <= data_iso(commit[:10]) <= oggi


def e_copyleft(spdx):
    return bool(spdx) and bool(COPYLEFT.match(spdx))


def licenza_dichiarata(spdx):
    return (spdx or "").upper() not in {"", "NOASSERTION", "NONE", "OTHER"}


def id_voce(nome_completo):
    """`ai-<proprietario>--<repo>` in [a-z0-9-], al massimo 64 caratteri (come APP_ID della sentinella)."""
    proprietario, repo = nome_completo.lower().split("/", 1)

    def norma(parte):
        return re.sub(r"[^a-z0-9]+", "-", parte).strip("-") or "x"

    base = f"ai-{norma(proprietario)}--{norma(repo)}"
    if len(base) <= 64:
        return base
    cifra = hashlib.sha256(nome_completo.lower().encode()).hexdigest()[:8]
    return base[:55].rstrip("-") + "-" + cifra


def estrai_repo(testo):
    """Solo i nomi `proprietario/repo` dei link GitHub. Il resto del testo si butta."""
    trovati = set()
    for proprietario, repo in LINK.findall(testo):
        repo = re.sub(r"(?:\.git)?[.]*$", "", repo)
        if not repo or proprietario.lower() in RISERVATI or repo.startswith("."):
            continue
        trovati.add(f"{proprietario}/{repo}".lower())
    return trovati


def parole(testo):
    return re.findall(r"[a-z0-9àèéìòù]+", testo.lower())


def testo_copiato(testo, fonti, lunghezza=8):
    """Vero se `testo` contiene `lunghezza` parole di fila uguali a una delle `fonti` (descrizione, nome, argomenti)."""
    mio = parole(testo)
    if len(mio) < lunghezza:
        return False
    altrui = set()
    for fonte in fonti:
        sequenza = parole(fonte or "")
        altrui.update(tuple(sequenza[i:i + lunghezza]) for i in range(len(sequenza) - lunghezza + 1))
    return any(tuple(mio[i:i + lunghezza]) in altrui for i in range(len(mio) - lunghezza + 1))


def frasi(testo):
    """Le frasi di un testo: si spezza su . ! ? seguiti da spazio o fine. Un punto dentro «AGPL-3.0» non spezza."""
    return [pezzo.strip() for pezzo in re.split(r"[.!?]+(?:\s+|$)", testo) if pezzo.strip()]


def frase_normale(testo):
    return re.sub(r"\s+", " ", testo.lower()).strip()


LICENZE_SPDX = {
    "mit", "apache-2.0", "gpl-2.0", "gpl-3.0", "agpl-3.0", "lgpl-2.1", "lgpl-3.0",
    "bsd-3-clause", "bsd-2-clause", "cc-by-sa-4.0", "cc-by-4.0", "cc0-1.0",
    "mpl-2.0", "epl-2.0", "epl-1.0", "unlicense", "isc", "zlib", "artistic-2.0",
}

PAROLE_MINIME_OSSATURA = 4


def ossatura(frase, nome):
    """La frase senza nome della voce e senza parole-dato (licenze, numeri): due stampi con dati diversi collassano qui."""
    testo = frase.lower()
    basso = (nome or "").lower()
    if basso:
        testo = testo.replace(basso, " ").replace(basso.replace("-", " ").replace("_", " "), " ")
    tenute = []
    for parola in testo.split():
        pulita = parola.strip(".,;:!?()[]«»\"'’`")
        if not pulita or pulita in LICENZE_SPDX or pulita[0].isdigit():
            continue
        tenute.append(pulita)
    if len(tenute) < PAROLE_MINIME_OSSATURA:
        return ""
    return " ".join(tenute)


# Parole che aprono frase nei nostri testi (difetto sistematico 2026-12-01, verificate senza falsi positivi):
# minuscola/cifra + spazio + una di queste senza punto prima = due frasi incollate.
APERTURE = {
    "Above", "Across", "After", "Against", "Agents", "Aggiorna", "Ai", "Aiuta",
    "Al", "Along", "Although", "Altra", "Altre", "Altri", "Altro", "Among",
    "Amongst", "Anche", "Around", "Attiva", "Automatizza", "Bastano", "Because", "Before",
    "Behind", "Below", "Between", "Beyond", "Blocca", "Built", "Cataloga", "Cattura",
    "Cerca", "Chains", "Che", "Chi", "Col", "Collega", "Compone", "Condivide",
    "Confronta", "Contro", "Controlla", "Converte", "Coordina", "Copre", "Coprono", "Costruisce",
    "Così", "Crea", "Cresce", "Cui", "Dal", "Decompila", "Definisce", "Dei",
    "Del", "Delega", "Della", "Dentro", "Dialogue", "Disegna", "Dispone", "Dopo",
    "Dove", "Dunque", "Durante", "Dà", "Each", "Elabora", "Elenca", "Esegue",
    "Espone", "Estrae", "Every", "Everything", "Evidenzia", "Except", "Fino", "Funziona",
    "Genera", "Gestisce", "Gira", "Gli", "Graphs", "Guarda", "Guida", "He",
    "I", "Il", "Impacchetta", "Impara", "Include", "Indicizza", "Infatti", "Ingerisce",
    "Inoltre", "Insegna", "Instead", "Interroga", "Isola", "It", "Its", "La",
    "Lavora", "Le", "Legge", "Lessons", "Lo", "Mai", "Mappa", "Meant",
    "Memorizza", "Memory", "Mentre", "Messaggia", "Modella", "Modifica", "Monta", "Mostra",
    "Multi", "Multiple", "Muove", "Naviga", "Ne", "Nel", "Offre", "Ogni",
    "Oltre", "Opinionated", "Ora", "Orchestra", "Orchestration", "Orchestrazione", "Ordina", "Osserva",
    "Ottimizza", "Parla", "Pensato", "Per", "Però", "Pianifica", "Pilota", "Plus",
    "Poi", "Porta", "Prima", "Procede", "Produce", "Programma", "Proof", "Quale",
    "Quali", "Quality", "Qualora", "Quando", "Quanto", "Qui", "Quindi", "Raccoglie",
    "Raggiunge", "Ragiona", "Real", "Recipes", "Recupera", "Registra", "Regola", "Revisiona",
    "Richiede", "Riconosce", "Rimodella", "Risponde", "Riutilizza", "Roles", "Scansiona", "Sceglie",
    "Schedula", "Scritto", "Sebbene", "Segue", "Sempre", "Senza", "Serve", "She",
    "Si", "Since", "Sites", "Solo", "Sopra", "Sotto", "Spiega", "Subagents",
    "Sul", "Supporta", "Taglia", "Tale", "Tali", "That", "The", "Them",
    "There", "These", "They", "This", "Those", "Though", "Through", "Toward",
    "Towards", "Trova", "Tuttavia", "Tutto", "Una", "Under", "Unless", "Uno",
    "Until", "Upon", "Usa", "Useful", "Utile", "Valore", "Valuta", "Vede",
    "Verso", "Vincola", "Virtualizza", "We", "Weights", "While", "Whilst", "Within",
    "Without", "Worth", "Written", "You", "È",
}
PUNTO = re.compile(r"(?<![A-Za-zàèéìòù0-9])([a-zàèéìòù0-9][A-Za-zàèéìòù0-9'\-]*) ([A-ZÀÈÉÌÒÙ][A-Za-zàèéìòù]*)")


def punto_mancante(testo):
    """La prima coppia «parola minuscola + apertura di frase» senza punto in mezzo, se c'è."""
    for coppia in PUNTO.finditer(testo):
        destra = coppia.group(2)
        if len(destra) > 1 and destra.isupper():
            continue
        if destra in APERTURE:
            return coppia.group(0)[:60]
    return ""


def parola_tronca(testo):
    """La prima parola tagliata a metà, se c'è: minuscola, di almeno 3 lettere, prima di «,» o di fine
    frase, assente dal vocabolario ma prefisso di una sua parola. Stessa regola in `ai_catalog.rs`."""
    for parola in PAROLA.finditer(testo):
        termine = parola.group(0)
        if termine[0] not in MINUSCOLE or len(termine) < 3:
            continue
        dopo = testo[parola.end():parola.end() + 2]
        if dopo and dopo[0] != "," and not (dopo[0] in ".!?" and (len(dopo) == 1 or dopo[1] in " \t\n")):
            continue
        minuscola = termine.lower()
        if minuscola in _VOCABOLARIO:
            continue
        indice = bisect.bisect_left(VOCABOLARIO, minuscola)
        if indice < len(VOCABOLARIO) and len(VOCABOLARIO[indice]) > len(minuscola) and VOCABOLARIO[indice].startswith(minuscola):
            return termine
    return ""


def compatibili(tipo, programmi):
    """Programmi la cui documentazione ufficiale dice che supportano questo tipo di voce."""
    funzione = {"mcp": "mcp", "skill": "skill"}.get(tipo)
    if not funzione:
        return []
    return [
        {"program": programma["id"], "feature": funzione, "source": programma[funzione]}
        for programma in programmi["programs"] if programma.get(funzione)
    ]


# ---------------------------------------------------------------- controllo

def controlla(ai, programmi, categorie, app_curate):
    """Tutte le regole del file `ai.json`. `app_curate` = [(id, repo)] delle app del catalogo. Fallisce con `Errore`."""
    def no(codice, dettaglio):
        raise Errore(f"{codice}: {dettaglio}")

    if ai.get("format") != 1:
        no("E_FORMATO", "format deve essere 1")
    try:
        oggi = data_iso(ai["checked_on"])
    except (KeyError, ValueError):
        no("E_DATA", "checked_on non è una data AAAA-MM-GG")
    voci = ai.get("entries")
    if not isinstance(voci, list):
        no("E_FORMATO", "entries deve essere una lista")
    if len(voci) > TETTO:
        no("E_TETTO", f"{len(voci)} voci, al massimo {TETTO}")
    id_app = {identificativo for identificativo, _ in app_curate}
    repo_app = {repo.lower().rstrip("/") for _, repo in app_curate}
    ammessi_categoria = {categoria["id"] for categoria in categorie["categories"]}
    ammessi_programma = {programma["id"]: programma for programma in programmi["programs"]}
    visti, repo_visti = set(), set()
    for voce in voci:
        etichetta = voce.get("id", "?")
        if not isinstance(etichetta, str) or not ID_VOCE.match(etichetta) or len(etichetta) > 64:
            no("E_ID", f"{etichetta}: formato non valido")
        if etichetta in visti:
            no("E_ID_DOPPIO", etichetta)
        visti.add(etichetta)
        if etichetta in id_app:
            no("E_ID_APP", f"{etichetta} esiste già tra le app")
        repo = voce.get("repo", "")
        nome_repo = repo.rsplit("/", 1)[-1]
        if not re.fullmatch(r"https://github\.com/[A-Za-z0-9-]+/[A-Za-z0-9._-]+", repo) or nome_repo in (".", "..") or nome_repo.lower().endswith(".git"):
            no("E_REPO", f"{etichetta}: indirizzo non valido")
        if repo.lower() in repo_visti:
            no("E_REPO_DOPPIO", repo)
        repo_visti.add(repo.lower())
        if id_voce(repo.removeprefix("https://github.com/")) != etichetta:
            no("E_ID_REPO", f"{etichetta}: non corrisponde al repo")
        if repo.lower() in repo_app:
            no("E_REPO_APP", f"{etichetta}: il repo è già una app del catalogo")
        if voce.get("kind") not in TIPI:
            no("E_TIPO", etichetta)
        if voce.get("level") not in LIVELLI:
            no("E_LIVELLO", etichetta)
        if voce.get("category") not in ammessi_categoria:
            no("E_CATEGORIA", etichetta)
        stelle = voce.get("stars", {}).get("count")
        if not isinstance(stelle, int) or stelle <= MIN_STELLE:
            no("E_STELLE", f"{etichetta}: {stelle} stelle, ne servono oltre {MIN_STELLE}")
        try:
            commit = data_iso(voce["last_commit"])
        except (KeyError, ValueError):
            no("E_COMMIT", f"{etichetta}: data dell'ultimo commit non valida")
        if commit > oggi:
            no("E_COMMIT", f"{etichetta}: ultimo commit dopo {oggi}")
        if commit < mesi_prima(oggi, MESI):
            no("E_COMMIT_VECCHIO", f"{etichetta}: ultimo commit {commit}, oltre {MESI} mesi prima di {oggi}")
        licenza = voce.get("license", {})
        spdx = licenza.get("spdx")
        if bool(licenza.get("declared")) != licenza_dichiarata(spdx):
            no("E_LICENZA", f"{etichetta}: «declared» non corrisponde a {spdx!r}")
        if bool(voce.get("copyleft")) != e_copyleft(spdx):
            no("E_COPYLEFT", f"{etichetta}: copyleft non segnalato giusto per {spdx!r}")
        if "senza_filtri" in voce and voce["senza_filtri"] is not True:
            no("E_SENZA_FILTRI", f"{etichetta}: senza_filtri, se c'è, deve essere true")
        testi = voce.get("text", {})
        for livello, massimo in (("beginner", MAX_PRINCIPIANTE), ("intermediate", MAX_INTERMEDIO), ("expert", MAX_ESPERTO)):
            for lingua in ("it", "en"):
                valore = testi.get(livello, {}).get(lingua)
                if not isinstance(valore, str) or not valore.strip() or len(valore) > massimo:
                    no("E_TESTO", f"{etichetta}: testo {livello}/{lingua} mancante, vuoto o oltre {massimo} caratteri")
        for lingua in ("it", "en"):
            intermedio = testi["intermediate"][lingua].strip()
            if any(intermedio == testi[altro][lingua].strip() for altro in ("beginner", "expert")):
                no("E_INTERMEDIO_COPIA", f"{etichetta}: intermediate/{lingua} uguale a beginner o expert")
        # Criteri di uscita #209: testi nostri, non stampi.
        nome_basso = voce.get("name", "").lower()
        for lingua in ("it", "en"):
            inizio = testi.get("beginner", {}).get(lingua, "").lower().lstrip()
            if nome_basso and inizio.startswith(nome_basso + ":"):
                no("E_BEGINNER_STAMPO", f"{etichetta}: beginner/{lingua} nella forma «nome: categoria»")
        for livello in ("beginner", "intermediate", "expert"):
            valore_it = testi.get(livello, {}).get("it", "")
            senza_acc = sorted(set(re.findall(r"[a-zàèéìòù]+", valore_it.lower())) & ACCENTI_VIETATI)
            if senza_acc:
                no("E_ACCENTI", f"{etichetta}: {livello}/it parole senza accento: {', '.join(senza_acc)}")
        if voce.get("copyleft") or not licenza.get("declared"):
            for lingua in ("it", "en"):
                if len(frasi(testi.get("expert", {}).get(lingua, ""))) != 1:
                    no("E_ESPERTO_FRASI", f"{etichetta}: expert/{lingua} dev'essere una frase sola (copyleft o licenza assente)")
        tutto = " ".join(testi.get(liv, {}).get(ling, "") for liv in ("beginner", "intermediate", "expert") for ling in ("it", "en")).lower()
        if any(stampo in tutto for stampo in STAMPO_INSTALLABILE):
            no("E_KIND_TESTO", f"{etichetta}: testo stampo che descrive la voce come strumento installabile a parte")
        for livello in ("beginner", "intermediate", "expert"):
            for lingua in ("it", "en"):
                mancante = punto_mancante(testi.get(livello, {}).get(lingua, ""))
                if mancante:
                    no("E_PUNTO", f"{etichetta}: {livello}/{lingua} senza punto prima di «{mancante}»")
                tronca = parola_tronca(testi.get(livello, {}).get(lingua, ""))
                if tronca:
                    no("E_TRONCATO", f"{etichetta}: {livello}/{lingua} parola tronca «{tronca}» (se è legittima, rigenera ai-vocabolario.txt)")
        attesi = compatibili(voce["kind"], programmi)
        if voce.get("compatible") != attesi:
            no("E_PROGRAMMA", f"{etichetta}: i programmi non sono quelli della documentazione ufficiale per «{voce['kind']}»")
        for programma in voce.get("compatible", []):
            if programma["program"] not in ammessi_programma:
                no("E_PROGRAMMA", f"{etichetta}: programma sconosciuto")
    # Nessuna frase (o testo intero) uguale su più di 3 voci: la licenza usa una formula col nome, così varia.
    ripetute = {}
    for voce in voci:
        for livello in ("beginner", "intermediate", "expert"):
            for lingua in ("it", "en"):
                valore = voce["text"][livello][lingua]
                for chiave in {frase_normale(valore)} | {frase_normale(frase) for frase in frasi(valore)}:
                    ripetute.setdefault((livello, lingua, chiave), set()).add(voce["id"])
    for (livello, lingua, chiave), ids in ripetute.items():
        if len(ids) > 3:
            no("E_FRASE_DOPPIA", f"{livello}/{lingua}: «{chiave[:50]}» ripetuta su {len(ids)} voci (al massimo 3)")
    # Stessa ossatura (senza nome e parole-dato) su più di 3 voci: lo stampo con i dati cambiati.
    ossature = {}
    for voce in voci:
        for livello in ("beginner", "intermediate", "expert"):
            for lingua in ("it", "en"):
                for frase in frasi(voce["text"][livello][lingua]):
                    chiave = ossatura(frase, voce.get("name", ""))
                    if chiave:
                        ossature.setdefault((livello, lingua, chiave), set()).add(voce["id"])
    for (livello, lingua, chiave), ids in ossature.items():
        if len(ids) > 3:
            no("E_OSSATURA", f"{livello}/{lingua}: ossatura «{chiave[:60]}» su {len(ids)} voci (al massimo 3)")
    return len(voci)


# ---------------------------------------------------------------- costruzione

def costruisci(candidati, testi, programmi, categorie, app_curate, oggi):
    """Unisce fatti e testi. Ritorna (ai, rapporto); fallisce se una voce da tenere non ha i testi."""
    repo_app = {repo.lower().rstrip("/") for _, repo in app_curate}
    esclusi = testi.get("esclusi", {})
    voci_testo = testi.get("entries", {})
    rapporto = {"esclusi": {}, "gia_nelle_app": [], "da_scrivere": [], "oltre_il_tetto": [], "copyleft": [], "senza_licenza": [], "non_passano": 0}
    ammessi = []
    for nome, fatti in candidati.items():
        if not passa_filtro(fatti, oggi):
            rapporto["non_passano"] += 1
        elif nome.lower() in {chiave.lower() for chiave in esclusi}:
            rapporto["esclusi"][nome] = next(motivo for chiave, motivo in esclusi.items() if chiave.lower() == nome.lower())
        elif f"https://github.com/{nome}".lower() in repo_app:
            rapporto["gia_nelle_app"].append(nome)
        else:
            ammessi.append((nome, fatti))
    ammessi.sort(key=lambda coppia: (-coppia[1]["stelle"], coppia[0].lower()))
    testi_per_nome = {chiave.lower(): valore for chiave, valore in voci_testo.items()}
    quote = testi.get("quote")
    if quote is not None:
        # Selezione editoriale riproducibile (#209): per categoria le voci CON testi, le più stelle fino alla quota.
        # I candidati senza testi non sono un errore: sono la scelta di non tenerli (restano nel rapporto).
        per_categoria = {}
        for nome, fatti in ammessi:
            redazione = testi_per_nome.get(nome.lower())
            if not redazione:
                rapporto["da_scrivere"].append(nome)
                continue
            per_categoria.setdefault(redazione["category"], []).append((nome, fatti, redazione))
        selezionati, oltre_quota = [], []
        for categoria, gruppo in per_categoria.items():
            tetto_categoria = quote.get(categoria, TETTO)
            selezionati.extend(gruppo[:tetto_categoria])
            oltre_quota.extend(nome for nome, _, _ in gruppo[tetto_categoria:])
        rapporto["oltre_quota"] = sorted(oltre_quota)
        selezionati.sort(key=lambda terna: (-terna[1]["stelle"], terna[0].lower()))
        rapporto["oltre_il_tetto"] = [nome for nome, _, _ in selezionati[TETTO:]]
        da_costruire = selezionati[:TETTO]
    else:
        rapporto["oltre_il_tetto"] = [nome for nome, _ in ammessi[TETTO:]]
        da_costruire = []
        for nome, fatti in ammessi[:TETTO]:
            redazione = testi_per_nome.get(nome.lower())
            if not redazione:
                rapporto["da_scrivere"].append(nome)
                continue
            da_costruire.append((nome, fatti, redazione))
    voci = []
    for nome, fatti, redazione in da_costruire:
        spdx = fatti.get("licenza")
        dichiarata = licenza_dichiarata(spdx)
        if not dichiarata:
            rapporto["senza_licenza"].append(nome)
        if e_copyleft(spdx):
            rapporto["copyleft"].append(nome)
        repo = f"https://github.com/{fatti['nome']}"
        voci.append({
            "id": id_voce(fatti["nome"]),
            "name": redazione.get("name") or fatti["nome"].split("/", 1)[1],
            "author": fatti["nome"].split("/", 1)[0],
            "repo": repo,
            "kind": redazione["kind"],
            "category": redazione["category"],
            "level": redazione["level"],
            "lists": sorted(fatti["liste"]),
            "stars": {"count": fatti["stelle"], "date": oggi.isoformat(), "source": f"{repo}/stargazers"},
            "last_commit": fatti["ultimo_commit"][:10],
            "license": {"spdx": spdx if dichiarata else None, "declared": dichiarata},
            "copyleft": e_copyleft(spdx),
            **({"senza_filtri": True} if redazione.get("senza_filtri") else {}),
            "compatible": compatibili(redazione["kind"], programmi),
            "text": redazione["text"],
        })
    copiati = []
    for voce in voci:
        fonti = candidati_fonti(candidati, voce["repo"])
        for livello in ("beginner", "intermediate", "expert"):
            for lingua in ("it", "en"):
                if testo_copiato(voce["text"][livello][lingua], fonti):
                    copiati.append(f"{voce['id']} ({livello}/{lingua})")
    if copiati:
        raise Errore("E_COPIATO: testi che ripetono 8 parole di fila di una fonte di terzi: " + ", ".join(copiati))
    if quote is None and rapporto["da_scrivere"]:
        raise Errore("E_DA_SCRIVERE: mancano i testi di " + ", ".join(rapporto["da_scrivere"]))
    ai = {
        "format": 1,
        "checked_on": oggi.isoformat(),
        "filter": {"min_stars_exclusive": MIN_STELLE, "max_age_months": MESI, "cap": TETTO},
        "sources": LISTE,
        "entries": voci,
    }
    controlla(ai, programmi, categorie, app_curate)
    return ai, rapporto


def candidati_fonti(candidati, repo):
    nome = repo.removeprefix("https://github.com/").lower()
    for chiave, fatti in candidati.items():
        if chiave.lower() == nome:
            return [fatti.get("descrizione"), fatti["nome"], " ".join(fatti.get("argomenti", []))]
    return []


# ---------------------------------------------------------------- rete (gh)

def gh(argomenti, entrata=None):
    risultato = subprocess.run(["gh", *argomenti], input=entrata, capture_output=True, text=True, timeout=180, check=False)
    if risultato.returncode:
        raise Errore("E_RETE: gh " + " ".join(argomenti[:2]) + ": " + risultato.stderr.strip()[:200])
    return risultato.stdout


def gh_graphql(argomenti):
    """Come `gh`, ma un repo cancellato (NOT_FOUND) non è un errore: `gh` esce con 1 e lascia i dati sull'uscita."""
    risultato = subprocess.run(["gh", *argomenti], capture_output=True, text=True, timeout=180, check=False)
    if risultato.returncode:
        try:
            risposta = json.loads(risultato.stdout)
        except ValueError:
            risposta = None
        errori = (risposta or {}).get("errors") or []
        if not risposta or not risposta.get("data") or not errori or any(e.get("type") != "NOT_FOUND" for e in errori):
            raise Errore("E_RETE: gh api graphql: " + risultato.stderr.strip()[:200])
    return risultato.stdout


def leggi_elenco(repo):
    """Il README completo dal blob git: l'API «raw» taglia a 512.000 byte e quello di punkpeye ne ha 1,8 milioni."""
    info = json.loads(gh(["api", "--hostname", "github.com", "-X", "GET", f"repos/{repo}/contents/README.md"]))
    if info.get("size", 0) > MAX_ELENCO:
        raise Errore(f"E_ELENCO: {repo} oltre {MAX_ELENCO} byte")
    blob = json.loads(gh(["api", "--hostname", "github.com", "-X", "GET", f"repos/{repo}/git/blobs/{info['sha']}"]))
    return base64.b64decode(blob["content"]).decode("utf-8", errors="replace")


def query_lotto(nomi):
    parti = []
    for posizione, nome in enumerate(nomi):
        proprietario, repo = nome.split("/", 1)
        parti.append(
            f"r{posizione}: repository(owner:{json.dumps(proprietario)},name:{json.dumps(repo)}){{nameWithOwner stargazerCount "
            "isArchived isFork description licenseInfo{spdxId} repositoryTopics(first:8){nodes{topic{name}}} "
            "defaultBranchRef{target{... on Commit{committedDate}}}}"
        )
    return "query{" + " ".join(parti) + "}"


def fatti_github(nomi, esegui=None):
    """Fatti di ogni repo che esiste ancora. Un lotto che non risponde ferma tutto: niente dati a metà."""
    esegui = esegui or gh_graphql
    risolti = {}
    nomi = sorted(nomi)
    for inizio in range(0, len(nomi), LOTTO):
        lotto = nomi[inizio:inizio + LOTTO]
        risposta = json.loads(esegui(["api", "graphql", "-f", "query=" + query_lotto(lotto)]))
        errori = risposta.get("errors") or []
        if any(errore.get("type") != "NOT_FOUND" for errore in errori):
            raise Errore("E_RETE: errore di GitHub in una risposta")
        non_trovati = {(errore.get("path") or [None])[0] for errore in errori}
        dati = risposta.get("data") or {}
        for posizione, nome in enumerate(lotto):
            repo = dati.get(f"r{posizione}")
            if not repo:
                if f"r{posizione}" not in non_trovati:
                    # Un repo che manca senza «non trovato» è una risposta a metà, non un repo sparito.
                    raise Errore(f"E_RETE: {nome} manca nella risposta di GitHub e non è dato per non trovato")
                continue
            ramo = (repo.get("defaultBranchRef") or {}).get("target") or {}
            licenza = repo.get("licenseInfo") or {}
            risolti[nome] = {
                "nome": repo["nameWithOwner"],
                "stelle": repo["stargazerCount"],
                "archiviato": repo["isArchived"],
                "fork": repo["isFork"],
                "licenza": licenza.get("spdxId"),
                "ultimo_commit": ramo.get("committedDate"),
                "descrizione": repo.get("description") or "",
                "argomenti": [nodo["topic"]["name"] for nodo in repo["repositoryTopics"]["nodes"]],
            }
    return risolti


def scopri(oggi, leggi=leggi_elenco, esegui=None):
    """Legge le tre liste, risolve i repo, tiene chi passa il filtro. Ritorna il file dei candidati."""
    origine = {}
    conteggi = {}
    for lista in LISTE:
        nomi = estrai_repo(leggi(lista))
        conteggi[lista] = len(nomi)
        for nome in nomi:
            origine.setdefault(nome, set()).add(lista.split("/")[1])
    fatti = fatti_github(origine, esegui)
    candidati = {}
    for nome, valori in fatti.items():
        if passa_filtro(valori, oggi):
            canonico = valori["nome"]
            esistente = candidati.get(canonico)
            liste = set(origine[nome]) | (set(esistente["liste"]) if esistente else set())
            candidati[canonico] = {**valori, "liste": sorted(liste)}
    return {"fetched_on": oggi.isoformat(), "link_per_lista": conteggi, "risolti": len(fatti), "candidati": candidati}


def aggiorna(ai, programmi, categorie, app_curate, oggi, esegui=None):
    """Ricarica stelle, commit e licenza delle voci che ci sono. Chi non passa più il filtro esce (e si elenca)."""
    nomi = [voce["repo"].removeprefix("https://github.com/") for voce in ai["entries"]]
    fatti = fatti_github(nomi, esegui)
    nuove, usciti, cambi, rinominati = [], [], [], []
    for voce in ai["entries"]:
        nome = voce["repo"].removeprefix("https://github.com/")
        valori = fatti.get(nome)  # la chiave è il nome chiesto: GitHub segue i rinomini e risponde con il nome nuovo
        if not valori or not passa_filtro(valori, oggi):
            usciti.append(nome)
            continue
        if valori["nome"].lower() != nome.lower():
            rinominati.append({"repo": nome, "nuovo": valori["nome"]})
        spdx = valori["licenza"]
        dichiarata = licenza_dichiarata(spdx)
        if (spdx if dichiarata else None) != voce["license"]["spdx"]:
            cambi.append({"repo": nome, "prima": voce["license"]["spdx"], "dopo": spdx if dichiarata else None})
        nuova = {
            **voce,
            "stars": {**voce["stars"], "count": valori["stelle"], "date": oggi.isoformat()},
            "last_commit": valori["ultimo_commit"][:10],
            "license": {"spdx": spdx if dichiarata else None, "declared": dichiarata},
            "copyleft": e_copyleft(spdx),
        }
        nuove.append(nuova)
    risultato = {**ai, "checked_on": oggi.isoformat(), "entries": nuove}
    controlla(risultato, programmi, categorie, app_curate)
    return risultato, {"usciti": usciti, "licenza_cambiata": cambi, "rinominati": rinominati}


# ---------------------------------------------------------------- sentinella

GIORNI_SCOPERTA = 7


def cambi_sentinella(ai, programmi, categorie, app_curate, testi, oggi, baseline=None, esegui=None, leggi=leggi_elenco):
    """Cosa è cambiato per le voci AI, per la issue della sentinella. Non scrive niente.

    Ogni notte: voci che escono dal filtro (stelle, ultimo commit, archiviato) e licenze cambiate. Una volta ogni 7 giorni
    (data nella baseline) anche la scoperta: repo nuovi sopra la soglia di stelle dell'ultima voce, senza testi nostri.
    Le stelle che cambiano da sole non sono un cambio. Ritorna (cambi, nuova_baseline)."""
    _, rapporto = aggiorna(ai, programmi, categorie, app_curate, oggi, esegui)
    if len(rapporto["usciti"]) >= 10 and len(rapporto["usciti"]) * 5 > len(ai["entries"]):
        raise Errore(f"E_RETE: {len(rapporto['usciti'])} voci su {len(ai['entries'])} escono in una notte: la risposta di GitHub non è affidabile")
    cambi = [
        {"id": id_voce(c["repo"]), "tipo": "rinominato", "repo": f"https://github.com/{c['nuovo']}"} for c in rapporto["rinominati"]
    ]
    cambi += [{"id": id_voce(nome), "tipo": "uscita", "repo": f"https://github.com/{nome}"} for nome in rapporto["usciti"]]
    cambi += [
        {"id": id_voce(c["repo"]), "tipo": "licenza", "prima": c["prima"], "dopo": c["dopo"], "repo": f"https://github.com/{c['repo']}"}
        for c in rapporto["licenza_cambiata"]
    ]
    baseline = dict(baseline or {})
    ultima = baseline.get("last_discovery")
    dovuta = not ultima or (oggi - data_iso(ultima)).days >= GIORNI_SCOPERTA
    if dovuta:
        trovati = scopri(oggi, leggi=leggi, esegui=esegui)
        minimo = min((voce["stars"]["count"] for voce in ai["entries"]), default=MIN_STELLE)
        presenti = {voce["repo"].lower() for voce in ai["entries"]}
        esclusi = {chiave.lower() for chiave in testi.get("esclusi", {})}
        repo_app = {repo.lower().rstrip("/") for _, repo in app_curate}
        ids_usati = {voce["id"] for voce in ai["entries"]}
        for nome, fatti in sorted(trovati["candidati"].items()):
            repo = f"https://github.com/{nome}"
            if repo.lower() in presenti or nome.lower() in esclusi or repo.lower() in repo_app or fatti["stelle"] < minimo:
                continue
            if id_voce(nome) in ids_usati:
                continue  # un id uguale a un altro (a/b.c e a/b-c) non si segnala due volte: lo deciderebbe una persona
            ids_usati.add(id_voce(nome))
            cambi.append({"id": id_voce(nome), "tipo": "nuovo", "repo": repo, "stelle": fatti["stelle"]})
        for lista, quanti in trovati["link_per_lista"].items():
            prima = (baseline.get("link_per_lista") or {}).get(lista)
            if prima and quanti < prima * 0.5:
                raise Errore(f"E_ELENCO: {lista} dà {quanti} link, prima {prima}: la forma dell'elenco è cambiata")
        baseline = {"last_discovery": oggi.isoformat(), "link_per_lista": trovati["link_per_lista"]}
    return cambi, baseline


# ---------------------------------------------------------------- file

def leggi_json(percorso):
    return json.loads(Path(percorso).read_text(encoding="utf-8"))


def scrivi_json(percorso, dati):
    testo = json.dumps(dati, ensure_ascii=False, indent=2) + "\n"
    percorso = Path(percorso)
    if percorso.exists() and percorso.read_text(encoding="utf-8") == testo:
        return False
    percorso.write_text(testo, encoding="utf-8")
    return True


def app_del_catalogo():
    return [(app["id"], app["repo"]) for app in leggi_json(CURATED)]


def oggi_da(testo):
    return data_iso(testo) if testo else datetime.date.today()


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sotto = parser.add_subparsers(dest="comando", required=True)
    scoperta = sotto.add_parser("scopri")
    scoperta.add_argument("--out", required=True)
    scoperta.add_argument("--oggi")
    costruzione = sotto.add_parser("costruisci")
    costruzione.add_argument("--candidati", required=True)
    costruzione.add_argument("--oggi")
    sotto.add_parser("aggiorna").add_argument("--oggi")
    sotto.add_parser("check")
    argomenti = parser.parse_args(argv)
    programmi, categorie = leggi_json(PROGRAMMI), leggi_json(CATEGORIE)
    try:
        if argomenti.comando == "scopri":
            risultato = scopri(oggi_da(argomenti.oggi))
            scrivi_json(argomenti.out, risultato)
            print(f"{risultato['risolti']} repo risolti, {len(risultato['candidati'])} passano il filtro")
        elif argomenti.comando == "costruisci":
            file = leggi_json(argomenti.candidati)
            ai, rapporto = costruisci(file["candidati"], leggi_json(TESTI), programmi, categorie, app_del_catalogo(), oggi_da(argomenti.oggi))
            cambiato = scrivi_json(AI, ai)
            print(json.dumps({**rapporto, "scritto": cambiato, "voci": len(ai["entries"])}, ensure_ascii=False, indent=2))
        elif argomenti.comando == "aggiorna":
            ai, rapporto = aggiorna(leggi_json(AI), programmi, categorie, app_del_catalogo(), oggi_da(argomenti.oggi))
            scrivi_json(AI, ai)
            print(json.dumps(rapporto, ensure_ascii=False, indent=2))
        else:
            numero = controlla(leggi_json(AI), programmi, categorie, app_del_catalogo())
            print(f"ai.json: {numero} voci, tutte le regole rispettate")
    except Errore as errore:
        print(errore, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
