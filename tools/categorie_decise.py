"""Categoria e pubblico di ogni scheda Repo, decisi una volta per repo (#680).

`data/repo/categorie-decise.tsv` dice, repo per repo, in quale categoria sta la scheda e a chi serve. La riga la scrive
`tools/decidi_categorie_repo.py` (un modello sceglie le chiavi da un elenco chiuso) e vale prima delle regole sulle parole di
`schede_repo.py`, che restano solo come segnale per i repo non ancora decisi. Nessun testo del modello entra nelle schede: le
frasi sono quelle di `categorie_repo.tsv` (categoria) e `pubblici_repo.tsv` (pubblico).
"""

from datetime import date
from pathlib import Path

import decisioni_repo

ROOT = Path(__file__).resolve().parents[1]
DECISE = ROOT / "data/repo/categorie-decise.tsv"
INTESTAZIONE = "# repo\tcategoria\tpubblico\tmodello\tdata\n"
# Una scheda con questo avviso di sicurezza lo conserva: nessun modello lo toglie spostandola in un'altra categoria.
AVVISO = "da usare solo su sistemi e reti tuoi o con autorizzazione"
PUBBLICO_AVVISO = "sicurezza-autorizzata"


def _righe(path):
    for riga in path.read_text(encoding="utf-8").splitlines():
        if riga and not riga.startswith("#"):
            yield riga.split("\t")


def categorie(path=None):
    """{chiave: (a cosa serve, cosa fa (it, en))}."""
    path = path or Path(__file__).with_name("categorie_repo.tsv")
    return {chiave: (scopo, (it, en)) for chiave, scopo, it, en in _righe(path)}


def pubblici(path=None):
    """{chiave: (frase it, frase en)}."""
    path = path or Path(__file__).with_name("pubblici_repo.tsv")
    return {chiave: (it, en) for chiave, it, en in _righe(path)}


def ha_avviso(scheda):
    testi = (*scheda["description"].values(), *scheda["audience"].values())
    return any(AVVISO in testo for testo in testi)


def controlla(categoria, pubblico, elenco_categorie=None, elenco_pubblici=None):
    """Solleva ValueError se la coppia non sta negli elenchi chiusi o contraddice l'avviso di sicurezza."""
    elenco_categorie = categorie() if elenco_categorie is None else elenco_categorie
    elenco_pubblici = pubblici() if elenco_pubblici is None else elenco_pubblici
    if categoria not in elenco_categorie:
        raise ValueError(f"categoria fuori elenco: {categoria!r}")
    if pubblico not in elenco_pubblici:
        raise ValueError(f"pubblico fuori elenco: {pubblico!r}")
    if pubblico == PUBBLICO_AVVISO and categoria != "sic":
        raise ValueError("l'avviso sull'uso autorizzato sta solo nella categoria sic")


def carica(path=None, elenco_categorie=None, elenco_pubblici=None):
    """Le decisioni come {repo in minuscolo: (categoria, pubblico, modello, data)}; un file malformato è un errore."""
    path = path or DECISE
    if not path.exists():
        return {}
    elenco_categorie = categorie() if elenco_categorie is None else elenco_categorie
    elenco_pubblici = pubblici() if elenco_pubblici is None else elenco_pubblici
    righe = {}
    for numero, riga in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if not riga or riga.startswith("#"):
            continue
        campi = riga.split("\t")
        if len(campi) != 5 or not all(c.strip() for c in campi):
            raise ValueError(f"{path.name}:{numero}: servono 5 campi: repo, categoria, pubblico, modello, data")
        repo, categoria, pubblico, modello, quando = campi
        if not decisioni_repo.REPO.fullmatch(repo):
            raise ValueError(f"{path.name}:{numero}: repo non valido")
        try:
            controlla(categoria, pubblico, elenco_categorie, elenco_pubblici)
            date.fromisoformat(quando)
        except ValueError as errore:
            raise ValueError(f"{path.name}:{numero}: {errore}") from errore
        if repo.lower() in righe:
            raise ValueError(f"{path.name}:{numero}: decisione doppia per {repo}")
        righe[repo.lower()] = categoria, pubblico, modello, quando
    return righe


def frasi(categoria, pubblico):
    """(cosa fa, a chi serve), ciascuna come (it, en)."""
    return categorie()[categoria][1], pubblici()[pubblico]


def applica(scheda, decise, decisioni_sicurezza=None):
    """La scheda del feed con la categoria e il pubblico decisi; quella di prima se il repo non è deciso.

    Se la categoria cambia, la frase di funzione diventa quella della nuova categoria (la coda sulla gratuità del codice e sulla
    release resta); se non cambia, resta la frase che la scheda aveva. Il pubblico è sempre quello deciso. Una scheda con
    l'avviso sull'uso autorizzato, o che una persona ha messo in `sic` o fuori, non si tocca."""
    scelta = decise.get(decisioni_repo.repo_di(scheda["repo"]))
    if not scelta or ha_avviso(scheda):
        return scheda
    if decisioni_sicurezza and decisioni_sicurezza.get(decisioni_repo.repo_di(scheda["repo"]), (None,))[0] == decisioni_repo.SIC:
        return scheda
    categoria, pubblico = scelta[:2]
    (cosa_it, cosa_en), (chi_it, chi_en) = frasi(categoria, pubblico)
    nuova = {**scheda, "audience": {"it": chi_it, "en": chi_en}}
    if categoria != scheda["category"]:
        coda = decisioni_repo.coda(scheda)
        nuova |= {"category": categoria, "description": {"it": cosa_it + coda["it"], "en": cosa_en + coda["en"]}}
    return nuova


def scrivi(righe, path=None):
    """Riscrive il file in ordine stabile; `righe` è {repo: (categoria, pubblico, modello, data)}."""
    path = path or DECISE
    corpo = [INTESTAZIONE]
    for repo in sorted(righe, key=str.lower):
        corpo.append("\t".join((repo, *righe[repo])) + "\n")
    path.write_text("".join(corpo), encoding="utf-8")
