#!/usr/bin/env python3
"""Esce 1 se un commento o una revisione GitHub sulla testa della PR ha gravi aperti; 2 se lo strumento non può decidere.
uso: controlla_gravi.py SHA_TESTA DATA_COMMIT_ISO < pr.json   (gh pr view N --json comments,reviews)
Un testo conta se nomina la testa (primi 7 caratteri) oppure è stato scritto o modificato dopo il commit della testa.
Contano TUTTI i commenti e le revisioni formali (reviews), tranne i commenti delle prove che iniziano con
«## Prove per l'unione» e sono scritti da un account ammesso a pubblicarle (li pubblica tools/unisci_pr.sh):
un commento uguale di chiunque altro conta, così non si può silenziare un referto copiando il prefisso.
Regola autore esplicita (#731): gli account ammessi stanno in CONTROLLA_GRAVI_UNIONE_AUTORI (separati da spazi,
default «pampa-stack») e il confronto non guarda le maiuscole («Pampa-Stack» vale come «pampa-stack»).
Così un «Gravi aperti: 2» scritto senza «Revisore:» ferma.
Ferma (uscita 1): il numero dopo l'ULTIMO «gravi» maggiore di zero («Gravi aperti: 1», «GRAVI: 2»); un «grave»/«gravi»
come parola intera scritto senza la riga numerica in un referto (commento con «Revisore:» o revisione formale);
una revisione CHANGES_REQUESTED, a meno che dopo ci sia una APPROVED dello stesso autore.
Nel dubbio lo script non unisce: input non valido o date illeggibili danno uscita 2, mai un traceback."""
import json, os, re, sys
from datetime import datetime, timezone

GRAVI = re.compile(r"gravi(?:\s+aperti)?\W{0,6}(\d+)", re.I)
PAROLA_GRAVE = re.compile(r"\bgrav[ei]\b", re.I)
PROVE = "## Prove per l'unione"
UNIONE_ACCOUNT = "pampa-stack"
UNIONE_AUTORI_ENV = "CONTROLLA_GRAVI_UNIONE_AUTORI"


def autori_unione() -> set:
    """Chi può pubblicare le prove per l'unione: da CONTROLLA_GRAVI_UNIONE_AUTORI, default pampa-stack."""
    return {a.casefold() for a in os.environ.get(UNIONE_AUTORI_ENV, UNIONE_ACCOUNT).split() if a}


def prova_unione_ignorabile(corpo, login) -> bool:
    """Una prova si ignora solo se ha il prefisso E l'autore è ammesso (senza guardare le maiuscole)."""
    return (corpo or "").lstrip().startswith(PROVE) and (login or "").casefold() in autori_unione()

DATE_COMMENTO = ("createdAt", "lastEditedAt", "updatedAt")
DATE_REVISIONE = ("submittedAt", "lastEditedAt", "updatedAt", "createdAt", "publishedAt")


def quando(testo):
    """Data ISO di GitHub o di git (Z, +00:00, millisecondi) in un datetime confrontabile; None se manca.
    Una data senza fuso vale come UTC, così non scatta più TypeError nel confronto."""
    if not testo:
        return None
    dt = datetime.fromisoformat(testo.replace("Z", "+00:00"))
    if dt.tzinfo is None:
        dt = dt.replace(tzinfo=timezone.utc)
    return dt


def quando_sicuro(testo):
    try:
        return quando(testo)
    except (ValueError, TypeError):
        return None


def autore(rev):
    """Chi ha scritto la revisione formale; None se non si capisce (nel dubbio non sblocca nulla)."""
    visto = rev.get("author")
    if isinstance(visto, dict) and visto.get("login"):
        return visto["login"]
    for chiave in ("authorLogin", "user_login", "login"):
        if rev.get(chiave):
            return rev[chiave]
    utente = rev.get("user")
    if isinstance(utente, dict) and utente.get("login"):
        return utente["login"]
    return None


def riguarda_testa(corpo, date, testa, soglia):
    if testa[:7].lower() in (corpo or "").lower():
        return True
    return any(q is not None and q >= soglia for q in (quando_sicuro(d) for d in date))


def data_mostra(date, caduta):
    scelta = None
    scelta_q = None
    for d in date:
        q = quando_sicuro(d)
        if q is None:
            continue
        if scelta_q is None or q > scelta_q:
            scelta, scelta_q = d, q
    return scelta if scelta is not None else (caduta or "?")


def momento_ultimo(date):
    momenti = [q for q in (quando_sicuro(d) for d in date) if q is not None]
    return max(momenti) if momenti else None


def gravi_aperti(pr, testa, data_commit):
    if not isinstance(pr, dict):
        raise TypeError("la PR deve essere un oggetto, non %s" % type(pr).__name__)
    if not isinstance(testa, str) or len(testa) < 7:
        raise ValueError("SHA della testa non valido")
    soglia = quando(data_commit)
    if soglia is None:
        raise ValueError("data del commit non valida")
    bloccanti = []
    richieste = []
    approvati = []
    for c in pr.get("comments") or []:
        corpo = c.get("body") or ""
        if prova_unione_ignorabile(corpo, autore(c)):
            continue
        date = [c.get(k) for k in DATE_COMMENTO if c.get(k)]
        if not riguarda_testa(corpo, date, testa, soglia):
            continue
        numeri = [int(n) for n in GRAVI.findall(corpo)]
        if numeri:
            if numeri[-1] > 0:
                bloccanti.append((data_mostra(date, data_commit), numeri[-1], c.get("url", "")))
        elif "Revisore:" in corpo and PAROLA_GRAVE.search(corpo):
            # La parola senza numero ferma solo nei referti: una nota nostra senza verdetto non blocca.
            bloccanti.append((data_mostra(date, data_commit), "grave senza riga numerica", c.get("url", "")))
    for r in pr.get("reviews") or []:
        corpo = r.get("body") or ""
        date = [r.get(k) for k in DATE_REVISIONE if r.get(k)]
        if not riguarda_testa(corpo, date, testa, soglia):
            continue
        url = r.get("url", "") or "revisione"
        numeri = [int(n) for n in GRAVI.findall(corpo)]
        if numeri:
            if numeri[-1] > 0:
                bloccanti.append((data_mostra(date, data_commit), numeri[-1], url))
        elif PAROLA_GRAVE.search(corpo):
            bloccanti.append((data_mostra(date, data_commit), "grave senza riga numerica", url))
        stato = (r.get("state") or "").upper()
        if stato == "CHANGES_REQUESTED":
            richieste.append((autore(r), momento_ultimo(date), url, data_mostra(date, data_commit)))
        elif stato == "APPROVED":
            approvati.append((autore(r), momento_ultimo(date)))
    for nome, momento, url, mostra in richieste:
        if nome is not None and momento is not None and any(
            n == nome and m is not None and m > momento for n, m in approvati
        ):
            continue
        bloccanti.append((mostra, "CHANGES_REQUESTED senza APPROVED dopo", url))
    return bloccanti


if __name__ == "__main__":
    try:
        testa, data = sys.argv[1], sys.argv[2]
        pr = json.load(sys.stdin)
        b = gravi_aperti(pr, testa, data)
    except Exception as errore:
        print(f"ERRORE DELLO STRUMENTO, non decido: {errore}")
        sys.exit(2)
    for data_testo, n, url in b:
        if isinstance(n, int):
            print(f"FERMO: testo del {data_testo} con {n} gravi aperti sulla testa: {url}")
        else:
            print(f"FERMO: {n} sulla testa, testo del {data_testo}: {url}")
    sys.exit(1 if b else 0)
