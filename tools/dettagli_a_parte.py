"""I template di dettaglio (`<template id="app-detail-…">`) stanno fuori dalle pagine (#704).

Le pagine `it.html`, `en.html` e `index.html` pesavano 17,2 MB, di cui 6,7 MB erano 1756 template invisibili finché non si apre
un dettaglio. Ora la pagina porta solo un segnaposto e l'elenco degli id, e i template stanno in 16 lotti per lingua,
`details/<lingua>-<n>.js`, che `details.js` carica alla prima apertura di una scheda del lotto. Un file `.js` e non un JSON
con `fetch`: la CSP dell'app (`connect-src ipc:`) non lascia leggere file con `fetch`, mentre `script-src 'self'` sì.

Tutti gli strumenti che riscrivono le pagine (generatore, etichette, sezioni, tasti AI) lavorano sulla pagina intera:
`leggi` la rimette insieme dai lotti, `scrivi` la separa di nuovo. Così la loro logica non cambia.

    python3 tools/dettagli_a_parte.py            # separa le pagine ancora intere (una sola volta, poi non fa niente)
    python3 tools/dettagli_a_parte.py --check    # esce con 1 se una pagina ha ancora i template dentro o un lotto è vecchio
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FRONTEND = ROOT / "apps/shiftanything-tauri-proof/frontend"
PAGINE = ("it.html", "en.html", "index.html")
LOTTI = 16
CARTELLA = "details"
INIZIO = '<template id="app-detail-'
FINE = "\n<!-- app-detail-templates-end -->"
SEGNAPOSTO = '<div hidden data-detail-templates></div>'
IDS = re.compile(r'<script type="application/json" data-detail-ids>(.*?)</script>', re.S)
TEMPLATE = re.compile(r'<template id="app-detail-([^"]+)">(.*?)</template>', re.S)
ID_VALIDO = re.compile(r"[A-Za-z0-9._-]+")


def lotto(id_):
    """Il lotto di un id. Stessa funzione di `details.js` (`lotOf`): un id è fatto solo di lettere ASCII, cifre, `.`, `_` e `-`."""
    n = 0
    for carattere in id_:
        n = (n * 31 + ord(carattere)) & 0xFFFFFFFF
    return n % LOTTI


def lingua(pagina):
    trovata = re.search(r'<html[^>]*\blang="(it|en)"', pagina)
    assert trovata, "la pagina non dice la sua lingua"
    return trovata[1]


def percorso_lotto(cartella, lingua_, n):
    return Path(cartella) / CARTELLA / f"{lingua_}-{n}.js"


def testo_lotto(n, voci):
    return f"window.shiftDetails.fill({n},{json.dumps(voci, ensure_ascii=False, separators=(',', ':'))});\n"


def stacca(pagina):
    """(pagina senza template, {id: html}) con gli id nell'ordine in cui erano. Si ferma se la pagina non è fatta come ci si aspetta."""
    inizio = pagina.index(INIZIO)
    fine = pagina.index(FINE, inizio)
    blocco = pagina[inizio:fine]
    trovati = list(TEMPLATE.finditer(blocco))
    assert trovati, "nessun template di dettaglio"
    # Il blocco è fatto solo di template, uno dopo l'altro, senza altro in mezzo: altrimenti a rimetterli insieme si perderebbe qualcosa.
    assert trovati[0].start() == 0 and trovati[-1].end() == len(blocco)
    assert all(a.end() == b.start() for a, b in zip(trovati, trovati[1:])), "c'è altro tra i template di dettaglio"
    voci = {}
    for trovato in trovati:
        id_, html = trovato[1], trovato[2]
        assert ID_VALIDO.fullmatch(id_), f"id non ammesso: {id_}"
        assert id_ not in voci, f"template doppio: {id_}"
        assert "<template" not in html, f"template dentro il template {id_}"
        voci[id_] = html
    elenco = json.dumps(list(voci), separators=(",", ":"))
    corpo = f'{SEGNAPOSTO}<script type="application/json" data-detail-ids>{elenco}</script>'
    return pagina[:inizio] + corpo + pagina[fine:], voci


def lotti(voci):
    """{n: {id: html}} per tutti e 16 i lotti, anche quelli vuoti."""
    risultato = {n: {} for n in range(LOTTI)}
    for id_, html in voci.items():
        risultato[lotto(id_)][id_] = html
    return risultato


def scrivi_se_cambia(percorso, testo):
    if not percorso.exists() or percorso.read_text(encoding="utf-8") != testo:
        percorso.write_text(testo, encoding="utf-8")


def scrivi(percorso, pagina):
    """Scrive la pagina e, se ha i template dentro, li mette nei lotti accanto."""
    percorso = Path(percorso)
    if INIZIO not in pagina:
        percorso.write_text(pagina, encoding="utf-8")
        return
    senza, voci = stacca(pagina)
    cartella = percorso.parent / CARTELLA
    cartella.mkdir(exist_ok=True)
    nome = lingua(pagina)
    for n, voci_lotto in lotti(voci).items():
        scrivi_se_cambia(percorso_lotto(percorso.parent, nome, n), testo_lotto(n, voci_lotto))
    percorso.write_text(senza, encoding="utf-8")


def leggi_lotto(cartella, lingua_, n):
    testo = percorso_lotto(cartella, lingua_, n).read_text(encoding="utf-8")
    prefisso, suffisso = f"window.shiftDetails.fill({n},", ");\n"
    assert testo.startswith(prefisso) and testo.endswith(suffisso), f"lotto {lingua_}-{n} non scritto da questo strumento"
    return json.loads(testo[len(prefisso) : -len(suffisso)])


def leggi(percorso):
    """La pagina intera: se i template sono nei lotti, li rimette al loro posto."""
    percorso = Path(percorso)
    pagina = percorso.read_text(encoding="utf-8")
    if SEGNAPOSTO not in pagina:
        return pagina
    elenco = json.loads(IDS.search(pagina)[1])
    nome = lingua(pagina)
    voci = {}
    for n in range(LOTTI):
        voci.update(leggi_lotto(percorso.parent, nome, n))
    assert sorted(voci) == sorted(elenco), f"{percorso.name}: l'elenco degli id e i lotti non dicono le stesse schede"
    blocco = "".join(f'{INIZIO}{id_}">{voci[id_]}</template>' for id_ in elenco)
    inizio = pagina.index(SEGNAPOSTO)
    fine = IDS.search(pagina, inizio).end()
    return pagina[:inizio] + blocco + pagina[fine:]


def main(argomenti):
    controllo = "--check" in argomenti
    vecchi = []
    for nome in PAGINE:
        percorso = FRONTEND / nome
        pagina = percorso.read_text(encoding="utf-8")
        if INIZIO in pagina:
            vecchi.append(nome)
            if not controllo:
                scrivi(percorso, pagina)
        elif controllo and leggi(percorso) and not (FRONTEND / CARTELLA / f"{lingua(pagina)}-0.js").exists():
            vecchi.append(nome)
    if controllo and vecchi:
        print("Pagine con i template ancora dentro o senza lotti:", ", ".join(vecchi))
        return 1
    print("Pagine separate:" if vecchi else "Niente da fare:", ", ".join(vecchi) or "tutte già separate")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
