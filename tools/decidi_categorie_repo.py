"""Decide con un modello, una volta per repo, categoria e pubblico delle schede Repo (#680).

Percorso fisso, il modello fa solo il giudizio: lo script legge le schede, prende da GitHub descrizione, argomenti e linguaggio,
manda al modello lotti di 20-30 repo con l'elenco chiuso di categorie e pubblici, e accetta solo una risposta JSON valida contro
quell'elenco (se no ritenta una volta, poi il repo resta non deciso e segnalato). Nessun testo libero del modello finisce nelle
schede. Il conteggio dei token si ferma prima del tetto. Le righe vanno in `data/repo/categorie-decise.tsv`, che vale prima delle
regole sulle parole.

La chiave del modello si legge da un file (`--chiave`), mai dalla riga di comando e mai stampata.
"""

import argparse
import json
import os
import re
import subprocess
import sys
import time
import urllib.error
import urllib.request
from datetime import date
from pathlib import Path

import categorie_decise
import decisioni_repo

ROOT = Path(__file__).resolve().parents[1]
FILE_SCHEDE = ("data/repo/repo-verificati.jsonl", "data/repo/spostate-da-app.jsonl")
CARTELLA_LOTTI = "data/repo/lotto-3"
NON_DECISE = ROOT / "data/repo/categorie-non-decise.tsv"
ENDPOINT = "https://api.z.ai/api/coding/paas/v4/chat/completions"
MODELLO = "glm-5.3-flash"
CHIAVE = Path("~/.config/glm/auth-token")
TETTO = 3_000_000
LOTTO = 25
DESCRIZIONE_MAX = 300
ARGOMENTI_MAX = 12
RIPROVE_RETE = 2


class TettoRaggiunto(Exception):
    """Il lavoro si ferma prima di superare il tetto di token."""


class QuotaEsaurita(Exception):
    """Il fornitore ha rifiutato per limite di uso: si riprende più tardi, le righe già scritte restano."""


def schede(radice=ROOT):
    """Le schede Repo di main: {repo in minuscolo: scheda}."""
    percorsi = [radice / p for p in FILE_SCHEDE] + sorted((radice / CARTELLA_LOTTI).glob("schede-*.jsonl"))
    trovate = {}
    for percorso in percorsi:
        for riga in percorso.read_text(encoding="utf-8").splitlines():
            if riga.strip():
                scheda = json.loads(riga)
                trovate[decisioni_repo.repo_di(scheda["repo"])] = scheda
    return trovate


# --- metadati GitHub -----------------------------------------------------------------------------------------------

CAMPI = "nameWithOwner description primaryLanguage{name} repositoryTopics(first:20){nodes{topic{name}}}"


def leggi_github(nomi):
    """{nome minuscolo: {descrizione, argomenti, linguaggio}} per i nomi trovati, tramite `gh api graphql` (50 per richiesta)."""
    trovati = {}
    for inizio in range(0, len(nomi), 50):
        gruppo = nomi[inizio:inizio + 50]
        campi = []
        for i, nome in enumerate(gruppo):
            proprietario, repo = map(json.dumps, nome.split("/"))
            campi.append(f"r{i}:repository(owner:{proprietario},name:{repo}){{{CAMPI}}}")
        fatto = subprocess.run(["gh", "api", "graphql", "-f", "query={" + " ".join(campi) + "}"],
                               capture_output=True, text=True, timeout=120, check=False)
        dati = (json.loads(fatto.stdout or "{}").get("data") or {})
        if not dati:
            raise RuntimeError(f"lettura GitHub non riuscita: {(fatto.stderr or fatto.stdout)[:200]}")
        for i, nome in enumerate(gruppo):
            nodo = dati.get(f"r{i}")
            if nodo:
                trovati[nome] = {"descrizione": nodo.get("description") or "",
                                 "argomenti": [r["topic"]["name"] for r in nodo["repositoryTopics"]["nodes"]],
                                 "linguaggio": (nodo.get("primaryLanguage") or {}).get("name") or ""}
    return trovati


def metadati(nomi, cache, leggi=leggi_github):
    """I metadati di ogni nome: dalla cache (JSONL) o da GitHub, che poi la completa. Un repo sparito resta fuori."""
    letti = {}
    if cache.exists():
        for riga in cache.read_text(encoding="utf-8").splitlines():
            if riga.strip():
                voce = json.loads(riga)
                letti[voce.pop("repo")] = voce
    mancano = [n for n in nomi if n not in letti]
    if mancano:
        nuovi = leggi(mancano)
        with cache.open("a", encoding="utf-8") as uscita:
            for nome, voce in nuovi.items():
                uscita.write(json.dumps({"repo": nome, **voce}, ensure_ascii=False) + "\n")
        letti.update(nuovi)
    return {n: letti[n] for n in nomi if n in letti}


# --- chiamata al modello -------------------------------------------------------------------------------------------

class Modello:
    """Il modello del piano a canone, chiamato con l'endpoint del piano. `chiedi` restituisce (testo, token usati)."""

    def __init__(self, nome=MODELLO, chiave=CHIAVE, ragiona=False, url=ENDPOINT):
        self.nome, self.url, self.ragiona = nome, url, ragiona
        self.chiave = Path(chiave).expanduser()

    def chiedi(self, sistema, utente, massimo):
        corpo = {"model": self.nome, "max_tokens": massimo, "temperature": 0,
                 "messages": [{"role": "system", "content": sistema}, {"role": "user", "content": utente}],
                 "thinking": {"type": "enabled" if self.ragiona else "disabled"}}
        richiesta = urllib.request.Request(self.url, data=json.dumps(corpo).encode(), headers={
            "Authorization": "Bearer " + self.chiave.read_text(encoding="utf-8").strip(), "Content-Type": "application/json"})
        for prova in range(RIPROVE_RETE + 1):
            try:
                with urllib.request.urlopen(richiesta, timeout=180) as risposta:
                    dati = json.loads(risposta.read())
                break
            except urllib.error.HTTPError as errore:
                testo = errore.read().decode(errors="replace")[:300]
                if errore.code == 429:
                    raise QuotaEsaurita(testo) from None
                if errore.code < 500 or prova == RIPROVE_RETE:
                    raise RuntimeError(f"il modello ha risposto {errore.code}: {testo}") from None
            except (urllib.error.URLError, TimeoutError) as errore:
                if prova == RIPROVE_RETE:
                    raise RuntimeError(f"il modello non risponde: {errore}") from None
            time.sleep(5 * (prova + 1))
        usati = (dati.get("usage") or {}).get("total_tokens") or 0
        return dati["choices"][0]["message"].get("content") or "", usati


class Contatore:
    """Conta i token usati, anche fra una riga di comando e l'altra (file), e dice di fermarsi prima del tetto."""

    def __init__(self, percorso, tetto=TETTO):
        self.percorso, self.tetto = percorso, tetto
        self.dati = json.loads(percorso.read_text()) if percorso.exists() else {"token": 0, "chiamate": 0}

    @property
    def usati(self):
        return self.dati["token"]

    def prima(self, stima):
        if self.usati + stima > self.tetto:
            raise TettoRaggiunto(f"{self.usati} token usati, la prossima chiamata ne stima {stima}: tetto {self.tetto}")

    def dopo(self, usati):
        self.dati["token"] += usati
        self.dati["chiamate"] += 1
        self.percorso.write_text(json.dumps(self.dati), encoding="utf-8")


# --- il giudizio: richiesta e risposta ------------------------------------------------------------------------------

def sistema(categorie, pubblici):
    elenco_categorie = "\n".join(f"- {chiave}: {scopo}" for chiave, (scopo, _) in categorie.items())
    elenco_pubblici = "\n".join(f"- {chiave}: {it}" for chiave, (it, _) in pubblici.items())
    return f"""Sei il redattore di un catalogo di programmi open source per piccole imprese e professionisti italiani.
Per ogni repository GitHub scegli UNA categoria e UN pubblico, solo dagli elenchi sotto, usando le chiavi esatte.

Come scegliere la categoria:
- Conta lo scopo principale per cui qualcuno usa il progetto, letto dalla descrizione. Il nome del repository e il linguaggio sono indizi.
- Gli argomenti (topic) dicono di solito la tecnologia (docker, react, python), non lo scopo: da soli non decidono.
- Se descrizione e argomenti non bastano, scegli la categoria più vicina allo scopo probabile; non inventare funzioni.
- Una libreria o un componente per chi programma sta in «sviluppo», salvo che sia evidentemente per un'altra attività con una sua categoria.

Come scegliere il pubblico: la persona che trarrebbe vantaggio dal progetto. Il pubblico non è legato alla categoria.
La chiave «sicurezza-autorizzata» vale solo per strumenti con cui si prova la sicurezza di sistemi altrui (categoria «sic»).
Se nessun pubblico dell'elenco descrive davvero quella persona, scegli «generico».

CATEGORIE:
{elenco_categorie}

PUBBLICI:
{elenco_pubblici}

Rispondi SOLO con un oggetto JSON, senza altro testo e senza ```: la chiave è il nome del repository come ti è dato, il valore
è un array di due stringhe [categoria, pubblico]. Un valore per ogni repository, nessuno in più."""


def richiesta(lotto):
    """Il testo per l'utente: una riga JSON per repo, con descrizione e argomenti accorciati."""
    righe = []
    for nome, voce in lotto.items():
        righe.append(json.dumps({"repo": nome, "descrizione": " ".join(voce["descrizione"].split())[:DESCRIZIONE_MAX],
                                 "argomenti": voce["argomenti"][:ARGOMENTI_MAX], "linguaggio": voce["linguaggio"]},
                                ensure_ascii=False))
    return "\n".join(righe)


def _senza_doppioni(coppie):
    chiavi = [k for k, _ in coppie]
    if len(chiavi) != len(set(chiavi)):
        raise ValueError("chiave doppia")
    return dict(coppie)


def leggi_risposta(testo, attesi, elenco_categorie, elenco_pubblici):
    """(righe valide {repo: (categoria, pubblico)}, motivi {repo: perché no}). Un JSON rotto non dà nessuna riga valida."""
    pulito = re.sub(r"^```(?:json)?\s*|\s*```$", "", testo.strip())
    try:
        dati = json.loads(pulito, object_pairs_hook=_senza_doppioni)
    except ValueError as errore:
        return {}, {nome: f"JSON non valido: {errore}"[:120] for nome in attesi}
    if not isinstance(dati, dict):
        return {}, {nome: "la risposta non è un oggetto JSON" for nome in attesi}
    valide, motivi = {}, {}
    for nome in attesi:
        valore = dati.get(nome)
        if valore is None:
            motivi[nome] = "manca nella risposta"
        elif not (isinstance(valore, list) and len(valore) == 2 and all(isinstance(v, str) for v in valore)):
            motivi[nome] = "la riga non è [categoria, pubblico]"
        else:
            try:
                categorie_decise.controlla(*valore, elenco_categorie, elenco_pubblici)
                valide[nome] = tuple(valore)
            except ValueError as errore:
                motivi[nome] = str(errore)
    return valide, motivi


def decidi_lotto(modello, contatore, lotto, categorie, pubblici, intestazione, ragiona=False):
    """Una chiamata, poi (se serve) una sola ripetizione per i repo non validi. Restituisce (valide, motivi dei non decisi)."""
    valide, motivi = {}, {}
    da_fare = dict(lotto)
    for tentativo in (1, 2):
        massimo = 7000 if ragiona else 40 * len(da_fare) + 300
        contatore.prima(len(intestazione + richiesta(da_fare)) // 3 + massimo)
        testo, usati = modello.chiedi(intestazione, richiesta(da_fare), massimo)
        contatore.dopo(usati)
        nuove, motivi = leggi_risposta(testo, list(da_fare), categorie, pubblici)
        valide.update(nuove)
        da_fare = {nome: voce for nome, voce in da_fare.items() if nome not in nuove}
        if not da_fare:
            return valide, {}
    return valide, motivi


def lavora(nomi, voci, modello, contatore, decise, uscita, *, lotto=LOTTO, massimo_lotti=None, nome_modello=MODELLO,
           oggi=None, ragiona=False, categorie=None, pubblici=None, avanza=print, riguardo=(), scritti=None):
    """Decide i repo di `nomi` (come li scrive GitHub) che non hanno ancora una riga, un lotto alla volta, e riscrive `uscita`
    dopo ogni lotto. `decise` sono le righe già decise ({repo in minuscolo: riga}); i repo di `riguardo` (in minuscolo) si
    rifanno anche se hanno già una riga. `scritti` ({repo in minuscolo: nome come lo scrive GitHub}) serve perché anche le
    righe non toccate vengono riscritte, e non devono cambiare maiuscole. Restituisce {repo: motivo} dei non decisi.
    Si ferma (senza perdere nulla) al tetto di token e al limite di uso del fornitore."""
    categorie = categorie_decise.categorie() if categorie is None else categorie
    pubblici = categorie_decise.pubblici() if pubblici is None else pubblici
    oggi = (oggi or date.today()).isoformat()
    intestazione = sistema(categorie, pubblici)
    scritti = {nome.lower(): nome for nome in nomi} if scritti is None else scritti
    righe = {scritti.get(chiave, chiave): riga[:2] + riga[2:] for chiave, riga in decise.items()}
    non_decisi = {}
    da_fare = [n for n in nomi if (n.lower() not in decise or n.lower() in riguardo) and n in voci]
    for numero, inizio in enumerate(range(0, len(da_fare), lotto), 1):
        if massimo_lotti is not None and numero > massimo_lotti:
            break
        gruppo = {n: voci[n] for n in da_fare[inizio:inizio + lotto]}
        try:
            valide, motivi = decidi_lotto(modello, contatore, gruppo, categorie, pubblici, intestazione, ragiona)
        except (TettoRaggiunto, QuotaEsaurita) as fermo:
            avanza(f"STOP: {type(fermo).__name__}: {fermo}")
            break
        for nome, (categoria, pubblico) in valide.items():
            righe[nome] = categoria, pubblico, nome_modello, oggi
        non_decisi.update(motivi)
        categorie_decise.scrivi(righe, uscita)
        avanza(f"lotto {numero}: {len(valide)} decisi, {len(motivi)} no; token usati {contatore.usati}")
    return non_decisi


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--metadati", required=True, type=Path, help="cache JSONL dei metadati GitHub (si completa da sola)")
    parser.add_argument("--contatore", required=True, type=Path, help="file del conteggio dei token (si riprende da lì)")
    parser.add_argument("--uscita", type=Path, default=categorie_decise.DECISE)
    parser.add_argument("--repo", type=Path, help="file con un repo per riga: decide solo quelli (prove)")
    parser.add_argument("--riguarda", type=Path, help="file con un repo per riga: rifà la decisione anche di quelli che hanno già una riga")
    parser.add_argument("--lotto", type=int, default=LOTTO, choices=range(1, 31))
    parser.add_argument("--max-lotti", type=int)
    parser.add_argument("--tetto", type=int, default=TETTO)
    parser.add_argument("--modello", default=MODELLO)
    parser.add_argument("--chiave", type=Path, default=CHIAVE, help="file con la chiave del fornitore")
    parser.add_argument("--ragiona", action="store_true", help="lascia che il modello ragioni prima di rispondere")
    args = parser.parse_args()

    fuori = {r for r, scelta in decisioni_repo.carica().items() if scelta[0] == decisioni_repo.FUORI}
    # Una scheda con l'avviso sull'uso autorizzato lo conserva: non si decide.
    schede_repo = schede()
    nomi = sorted((s["repo"].removeprefix("https://github.com/") for s in schede_repo.values() if not categorie_decise.ha_avviso(s)),
                  key=str.lower)
    nomi = [n for n in nomi if n.lower() not in fuori]
    if args.repo:
        voluti = {decisioni_repo.repo_di(r) for r in args.repo.read_text().split()}
        nomi = [n for n in nomi if n.lower() in voluti]
    riguardo = set()
    if args.riguarda:
        riguardo = {decisioni_repo.repo_di(r) for r in args.riguarda.read_text().split()}
        nomi = [n for n in nomi if n.lower() in riguardo]
    voci = metadati(nomi, args.metadati)
    contatore = Contatore(args.contatore, args.tetto)
    modello = Modello(args.modello, args.chiave, args.ragiona)
    scritti = {decisioni_repo.repo_di(s["repo"]): s["repo"].removeprefix("https://github.com/") for s in schede_repo.values()}
    non_decisi = lavora(nomi, voci, modello, contatore, categorie_decise.carica(args.uscita), args.uscita, lotto=args.lotto,
                        massimo_lotti=args.max_lotti, nome_modello=args.modello, ragiona=args.ragiona, riguardo=riguardo,
                        scritti=scritti)
    mancano = {**{n: "non trovato su GitHub" for n in nomi if n not in voci}, **non_decisi}
    if not (args.repo or args.riguarda):
        decisi = categorie_decise.carica(args.uscita)
        mancano |= {n: "non ancora deciso (lavoro interrotto)" for n in nomi if n.lower() not in decisi and n not in mancano}
        if mancano:
            NON_DECISE.write_text("# repo\tmotivo\n" + "".join(f"{r}\t{m}\n" for r, m in sorted(mancano.items(), key=lambda x: x[0].lower())),
                                  encoding="utf-8")
        elif NON_DECISE.exists():
            NON_DECISE.unlink()
    print(f"decisi in file: {len(categorie_decise.carica(args.uscita))}; non decisi in questo giro: {len(mancano)}; "
          f"token usati in tutto: {contatore.usati} su {args.tetto}")
    return 1 if mancano else 0


if __name__ == "__main__":
    sys.exit(main())
