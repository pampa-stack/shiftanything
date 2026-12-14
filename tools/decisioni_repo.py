"""Decisioni per repo sugli strumenti che possono colpire altri (#679).

`data/repo/strumenti-esclusi.tsv` decide, repo per repo: `fuori` (colpisce altri: non si pubblica),
`sic` (prova della sicurezza: resta solo in categoria `sic`, con l'avviso sull'uso autorizzato), `avviso` (entra nella
sua categoria, con una frase sui termini d'uso dei servizi AI in descrizione e pubblico) o `dentro` (falso allarme). Le parole e i topic GitHub (`controllo_github.harmful_reason`) non decidono: segnalano, e i
casi segnalati senza decisione finiscono in `data/repo/da-decidere.tsv`, che nessuna pubblicazione scavalca.
"""

import re
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DECISIONI = ROOT / "data/repo/strumenti-esclusi.tsv"
DA_DECIDERE = ROOT / "data/repo/da-decidere.tsv"
FUORI, SIC, DENTRO, AVVISO = "fuori", "sic", "dentro", "avviso"
ELENCO = (FUORI, SIC, DENTRO, AVVISO)
REPO = re.compile(r"[A-Za-z0-9-]{1,39}/[A-Za-z0-9._-]{1,100}")
INTESTAZIONE = "# repo\tdecisione\tmotivo\tdecisa da\tdata\n"
INTESTAZIONE_DA_DECIDERE = "# repo\tsegnale\tdescrizione GitHub\ttopic GitHub\n"
# Scheda di uno strumento di prova della sicurezza: la frase d'uso autorizzato sta in ogni testo della scheda.
SIC_COPIA = (
    ("Offre strumenti e liste per provare la sicurezza di reti e applicazioni: "
     "da usare solo su sistemi e reti tuoi o con autorizzazione.",
     "Offers tools and lists to test the security of networks and applications: "
     "to be used only on systems and networks you own or are authorized to test."),
    ("Chi prova la sicurezza: da usare solo su sistemi e reti tuoi o con autorizzazione.",
     "People testing security: to be used only on systems and networks you own or are authorized to test."),
)
# Scheda di una raccolta di prompt per aggirare le protezioni dei servizi AI: resta nella sua categoria, con questa frase.
AVVISO_COPIA = (
    "Serve ad aggirare le protezioni dei servizi AI: usarla può violare i loro termini d'uso, ne rispondi tu.",
    "It is meant to get around the safeguards of AI services: using it may breach their terms of use, and you are responsible.",
)


def carica(path=None):
    """Le decisioni come {repo in minuscolo: (decisione, motivo, chi, quando)}; un file malformato è un errore."""
    path = path or DECISIONI
    righe = {}
    for numero, riga in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if not riga or riga.startswith("#"):
            continue
        campi = riga.split("\t")
        if len(campi) != 5 or not all(c.strip() for c in campi):
            raise ValueError(f"{path.name}:{numero}: servono 5 campi: repo, decisione, motivo, chi, data")
        repo, decisione, motivo, chi, quando = campi
        if not REPO.fullmatch(repo) or decisione not in ELENCO:
            raise ValueError(f"{path.name}:{numero}: repo o decisione non valida")
        date.fromisoformat(quando)
        if repo.lower() in righe:
            raise ValueError(f"{path.name}:{numero}: decisione doppia per {repo}")
        righe[repo.lower()] = decisione, motivo, chi, quando
    return righe


def repo_di(url_o_nome):
    return url_o_nome.removeprefix("https://github.com/").rstrip("/").lower()


def segnalati(path=None):
    """I repo che le parole hanno segnalato e nessuno ha ancora deciso, dal file da rivedere."""
    path = path or DA_DECIDERE
    if not path.exists():
        return []
    righe = [r.split("\t")[0] for r in path.read_text(encoding="utf-8").splitlines() if r and not r.startswith("#")]
    return [repo for repo in righe if repo]


def senza_decisione(decisioni, path=None):
    return [repo for repo in segnalati(path) if repo.lower() not in decisioni]


def scrivi_da_decidere(casi, path=None, decisioni=None):
    """Unisce i casi {repo: (segnale, descrizione, topic)} del giro a quelli già nel file da rivedere.

    Un caso aperto in un giro precedente resta finché non ha la sua decisione in `decisioni` (repo in minuscolo);
    un caso del giro sostituisce la riga vecchia dello stesso repo. Ordine stabile, nessun doppione.
    """
    path = path or DA_DECIDERE
    decisioni = decisioni or {}
    righe = {}
    commenti = []
    if path.exists():
        for riga in path.read_text(encoding="utf-8").splitlines():
            if riga.startswith("#"):
                commenti.append(riga + "\n")
            elif riga.strip():
                righe[riga.split("\t")[0].lower()] = riga
    for repo, (segnale, descrizione, topic) in casi.items():
        righe[repo.lower()] = "\t".join((repo, segnale, " ".join(descrizione.split()), " ".join(topic)))
    aperti = [righe[chiave] + "\n" for chiave in sorted(righe) if chiave not in decisioni]
    path.write_text("".join(commenti or [INTESTAZIONE_DA_DECIDERE]) + "".join(aperti), encoding="utf-8")


def aggiungi(testo, frase):
    """Il testo con la frase in fondo, una volta sola."""
    return testo if frase in testo else f"{testo} {frase}"


def applica(scheda, decisioni):
    """Applica la decisione a una scheda del feed: None se esce, la scheda corretta se è `sic` o `avviso`, quella di prima altrimenti."""
    scelta = decisioni.get(repo_di(scheda["repo"]))
    if not scelta or scelta[0] == DENTRO:
        return scheda
    if scelta[0] == FUORI:
        return None
    if scelta[0] == AVVISO:
        return {**scheda, **{chiave: {lang: aggiungi(scheda[chiave][lang], frase) for lang, frase in zip(("it", "en"), AVVISO_COPIA)}
                              for chiave in ("description", "audience")}}
    (it, en), (chi_it, chi_en) = SIC_COPIA
    # Le frasi che seguono la funzione (gratuità del codice, release) restano quelle della scheda.
    coda = {lang: scheda["description"][lang][max(scheda["description"][lang].find(marca), 0):] if marca in scheda["description"][lang] else ""
            for lang, marca in (("it", " Il codice è disponibile gratis."), ("en", " The code is available free of charge."))}
    return {**scheda, "category": "sic", "description": {"it": it + coda["it"], "en": en + coda["en"]},
            "audience": {"it": chi_it, "en": chi_en}}
