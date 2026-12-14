"""Misura l'errore delle categorie decise (#680): 200 schede a caso, giudicate da un modello di un'altra famiglia.

Il campione si pesca con un seme scritto da schede mai viste mentre si scrivevano i prompt e le categorie (`--escludi`). Il
giudice vede descrizione, argomenti e linguaggio di GitHub, la categoria e il pubblico decisi, e l'elenco delle categorie:
per ognuna risponde «giusta / sbagliata / dubbia» con una riga di motivo, per la categoria e per il pubblico. Una scheda è
sbagliata se lo è la categoria o il pubblico. Una scheda con più categorie accettabili non è sbagliata in nessuna delle due.
"""

import argparse
import json
import random
import re
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
from pathlib import Path

import categorie_decise
import decidi_categorie_repo as decidi
import decisioni_repo

ENDPOINT = "https://openrouter.ai/api/v1/chat/completions"
CHIAVE = Path("~/.config/opencode/openrouter.key")
GIUDICE = "qwen/qwen3.8-27b"
PREZZO = (0.45e-6, 3e-6)  # dollari per token: entrata, uscita (OpenRouter, 14 dic 2026)
TETTO_DOLLARI = 1.0
ESITI = ("giusta", "sbagliata", "dubbia")
LOTTO = 10
SEME = 6802


def campione(decise, seme=SEME, quante=200, escludi=()):
    """I repo del campione: ordinati per nome in minuscolo, poi pescati con `random.Random(seme).sample`."""
    esclusi = {decisioni_repo.repo_di(r) for r in escludi}
    universo = sorted(r for r in decise if r not in esclusi)
    return random.Random(seme).sample(universo, min(quante, len(universo)))


def fissati(decise, percorso):
    """I repo del file (uno per riga), solo quelli che hanno una riga: il campione di un giro già misurato."""
    voluti = {decisioni_repo.repo_di(r) for r in percorso.read_text().split()}
    return sorted(r for r in decise if r in voluti)


def istruzioni(categorie, pubblici):
    elenco = "\n".join(f"- {chiave}: {scopo}" for chiave, (scopo, _) in categorie.items())
    return f"""Sei un revisore indipendente di un catalogo di programmi open source per piccole imprese italiane.
Ogni scheda ha una CATEGORIA e un PUBBLICO decisi da altri. Giudica solo da descrizione, argomenti e linguaggio di GitHub.

Criterio per la categoria: è SBAGLIATA se l'etichetta non descrive lo scopo principale del progetto. Se più etichette si adattano
altrettanto bene, la scheda ha più categorie accettabili e quella data è GIUSTA. DUBBIA solo se i dati non bastano a decidere.
Criterio per il pubblico: la frase deve descrivere chi userebbe davvero il progetto; è SBAGLIATA se indica un'altra attività o un
altro mestiere. Una frase generica ma vera è GIUSTA.

Le categorie possibili (chiave: a cosa serve):
{elenco}

Rispondi SOLO con un oggetto JSON: la chiave è il nome del repository, il valore è un array di quattro stringhe
[esito categoria, esito pubblico, motivo breve in italiano (una riga), categoria che sceglieresti]; gli esiti sono
«giusta», «sbagliata» o «dubbia». Un valore per ogni repository, nessuno in più."""


def richiesta(lotto):
    righe = []
    for nome, (voce, categoria, pubblico) in lotto.items():
        righe.append(json.dumps({"repo": nome, "descrizione": " ".join(voce["descrizione"].split())[:decidi.DESCRIZIONE_MAX],
                                 "argomenti": voce["argomenti"][:decidi.ARGOMENTI_MAX], "linguaggio": voce["linguaggio"],
                                 "categoria_data": categoria, "pubblico_dato": pubblico}, ensure_ascii=False))
    return "\n".join(righe)


def leggi(testo, attesi):
    """{repo: (esito categoria, esito pubblico, motivo, categoria del giudice)} per le righe valide; il resto manca."""
    pulito = re.sub(r"^```(?:json)?\s*|\s*```$", "", testo.strip())
    try:
        dati = json.loads(pulito)
    except ValueError:
        return {}
    righe = {}
    for nome in attesi:
        valore = dati.get(nome) if isinstance(dati, dict) else None
        if isinstance(valore, list) and len(valore) == 4 and all(isinstance(v, str) for v in valore) \
                and valore[0] in ESITI and valore[1] in ESITI:
            righe[nome] = tuple(valore)
    return righe


class TettoDollari(Exception):
    """La prossima chiamata, nel caso peggiore, supererebbe il tetto di spesa."""


class Giudice:
    def __init__(self, nome=GIUDICE, chiave=CHIAVE, url=ENDPOINT, tetto=TETTO_DOLLARI, prezzo=PREZZO):
        self.nome, self.url, self.chiave = nome, url, Path(chiave).expanduser()
        self.tetto, self.prezzo, self.spesa = tetto, prezzo, 0.0

    def chiedi(self, sistema, utente, massimo):
        peggio = len(sistema + utente) / 3 * self.prezzo[0] + massimo * self.prezzo[1]
        if self.spesa + peggio > self.tetto:
            raise TettoDollari(f"spesa {self.spesa:.4f} $, la prossima chiamata può costare {peggio:.4f} $: tetto {self.tetto} $")
        corpo = {"model": self.nome, "max_tokens": massimo, "temperature": 0,
                 "messages": [{"role": "system", "content": sistema}, {"role": "user", "content": utente}]}
        richiesta_http = urllib.request.Request(self.url, data=json.dumps(corpo).encode(), headers={
            "Authorization": "Bearer " + self.chiave.read_text(encoding="utf-8").strip(), "Content-Type": "application/json"})
        try:
            with urllib.request.urlopen(richiesta_http, timeout=240) as risposta:
                dati = json.loads(risposta.read())
        except urllib.error.HTTPError as errore:
            raise RuntimeError(f"il giudice ha risposto {errore.code}: {errore.read().decode(errors='replace')[:300]}") from None
        usati = dati.get("usage") or {}
        self.spesa += (usati.get("prompt_tokens") or 0) * self.prezzo[0] + (usati.get("completion_tokens") or 0) * self.prezzo[1]
        return dati["choices"][0]["message"].get("content") or "", usati.get("total_tokens") or 0


class GiudiceCodex:
    """Il giudice di un'altra famiglia (OpenAI) con la CLI Codex del piano, in sola lettura; senza costo a dollari.
    Una chiamata che cade si ripete: una misura di 200 schede non si perde per un inciampo solo."""

    nome, spesa = "codex", 0.0
    TENTATIVI = 3
    PAUSA = 30

    def __init__(self, tentativi=TENTATIVI, pausa=PAUSA):
        self.tentativi, self.pausa = tentativi, pausa

    def chiedi(self, sistema, utente, massimo):
        for prova in range(self.tentativi):
            with tempfile.TemporaryDirectory() as cartella:
                uscita = Path(cartella) / "risposta.txt"
                fatto = subprocess.run(["codex", "exec", "--skip-git-repo-check", "-s", "read-only", "--output-last-message", str(uscita), "-"],
                                        input=sistema + "\n\nSCHEDE:\n" + utente, capture_output=True, text=True, timeout=600,
                                        check=False, cwd=cartella)
                if uscita.exists():
                    return uscita.read_text(encoding="utf-8"), 0
            time.sleep(self.pausa * (prova + 1))
        raise RuntimeError(f"codex non ha risposto: {(fatto.stderr or fatto.stdout or 'nessun output')[-300:]}")


def giudica(nomi, voci, decise, giudice, *, lotto=LOTTO, categorie=None, pubblici=None, avanza=print):
    """Ogni scheda del campione, giudicata; una risposta non valida si ripete una volta, poi la scheda resta senza giudizio."""
    categorie = categorie_decise.categorie() if categorie is None else categorie
    pubblici = categorie_decise.pubblici() if pubblici is None else pubblici
    sistema = istruzioni(categorie, pubblici)
    esiti, token = {}, 0
    for inizio in range(0, len(nomi), lotto):
        gruppo = {n: (voci[n], decise[n.lower()][0], pubblici[decise[n.lower()][1]][0]) for n in nomi[inizio:inizio + lotto]}
        mancano = dict(gruppo)
        for _ in (1, 2):
            testo, usati = giudice.chiedi(sistema, richiesta(mancano), 300 * len(mancano) + 500)
            token += usati
            esiti.update(trovati := leggi(testo, list(mancano)))
            mancano = {n: v for n, v in mancano.items() if n not in trovati}
            if not mancano:
                break
        avanza(f"giudicate {len(esiti)} su {min(inizio + lotto, len(nomi))}; token {token}")
    return esiti, token


def riepilogo(esiti, nomi):
    conta = {"giusta": 0, "sbagliata": 0, "dubbia": 0}
    for nome in nomi:
        if nome in esiti:
            categoria, pubblico = esiti[nome][:2]
            conta["sbagliata" if "sbagliata" in (categoria, pubblico) else "dubbia" if "dubbia" in (categoria, pubblico) else "giusta"] += 1
    return conta


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--metadati", required=True, type=Path)
    parser.add_argument("--decise", type=Path, default=categorie_decise.DECISE)
    parser.add_argument("--escludi", type=Path, help="file con i repo visti mentre si scrivevano prompt e categorie")
    parser.add_argument("--fissati", type=Path, help="file con un repo per riga: giudica quelle schede invece di pescare un campione")
    parser.add_argument("--seme", type=int, default=SEME)
    parser.add_argument("--quante", type=int, default=200)
    parser.add_argument("--giudice", default=GIUDICE)
    parser.add_argument("--uscita", required=True, type=Path)
    args = parser.parse_args()
    decise = categorie_decise.carica(args.decise)
    if args.fissati:
        scelti = fissati(decise, args.fissati)
    else:
        scelti = campione(decise, args.seme, args.quante, args.escludi.read_text().split() if args.escludi else ())
    scritti = {decisioni_repo.repo_di(s["repo"]): s["repo"].removeprefix("https://github.com/") for s in decidi.schede().values()}
    nomi = [scritti[r] for r in scelti]
    voci = decidi.metadati(nomi, args.metadati)
    nomi = [n for n in nomi if n in voci]
    giudice = GiudiceCodex() if args.giudice == "codex" else Giudice(args.giudice)
    try:
        esiti, token = giudica(nomi, voci, decise, giudice)
    except TettoDollari as fermo:
        sys.exit(f"STOP: {fermo}")
    righe = ["# repo\tcategoria decisa\tpubblico deciso\tgiudizio categoria\tgiudizio pubblico\tmotivo\tcategoria del giudice\n"]
    for nome in nomi:
        categoria, pubblico = decise[nome.lower()][:2]
        righe.append("\t".join((nome, categoria, pubblico, *esiti.get(nome, ("non giudicata", "non giudicata", "", "")))) + "\n")
    args.uscita.write_text("".join(righe), encoding="utf-8")
    print(json.dumps({"seme": None if args.fissati else args.seme, "schede": len(nomi), "giudizi": riepilogo(esiti, nomi),
                      "token": token, "spesa_dollari": round(giudice.spesa, 4)}, ensure_ascii=False))


if __name__ == "__main__":
    sys.exit(main())
