#!/usr/bin/env python3
"""Rigenera la riserva di promptica.it/shiftanything da una release pubblicata.

Usato da packaging/pubblica-release.sh (sottocomando `sito`) dopo la
pubblicazione: legge i dati della release e di counts.json, riscrive il blocco
di riserva e i testi statici di public/sito/shiftanything.html e la RISERVA di
app/shiftanything/page.tsx. Solo libreria standard, niente rete: i file di
ingresso (release JSON di `gh release view`, counts.json scaricato dalla
release) li passa chi chiama.

Le schermate della pagina statica si copiano da --catture (i 9 file
catalogo/scheda-handy/mie-app a 480/960/1440); senza, restano quelle vecchie e
il corpo della PR lo dice.
"""

import argparse
import datetime
import json
import re
import shutil
import sys
from pathlib import Path

SUFFISSI = {
    "mac": "macos-arm64.dmg",
    "deb": "linux-amd64.deb",
    "portable": "linux-amd64.tar.gz",
    "windows": "windows-x64-setup.exe",
}
# Chiavi della pagina Next, dove il pacchetto portatile si chiama "portatile".
CHIAVI_TSX = {"deb": "linux", "portable": "portatile"}
CHIAVI_CONTEGGI = ("mac", "linux", "windows")
CATTURE = (
    "catalogo-480.webp", "catalogo-960.webp", "catalogo-1440.webp",
    "scheda-handy-480.webp", "scheda-handy-960.webp", "scheda-handy-1440.webp",
    "mie-app-480.webp", "mie-app-960.webp", "mie-app-1440.webp",
)
MESI = ("gennaio", "febbraio", "marzo", "aprile", "maggio", "giugno",
        "luglio", "agosto", "settembre", "ottobre", "novembre", "dicembre")
DEPOSITO = "https://github.com/pampa-stack/shiftanything"

BLOB = re.compile(
    r'<script type="application/json" id="shiftanything-data">.*?</script>', re.DOTALL)


def errore(messaggio):
    print(f"sito-aggiorna: errore: {messaggio}", file=sys.stderr)
    return 2


def data_italiana(data_iso):
    try:
        anno, mese, giorno = (int(parte) for parte in data_iso.split("-"))
        return f"{giorno} {MESI[mese - 1]} {anno}"
    except (ValueError, IndexError):
        return None


def megabyte(byte):
    return f"{byte / 1_000_000:.1f}".replace(".", ",")


def pacchetti_da_release(release):
    # `gh release view --json` usa tagName/publishedAt, le API REST tag_name/published_at.
    tag = release.get("tag_name", release.get("tagName"))
    if not isinstance(tag, str) or not re.fullmatch(r"v\d+\.\d+\.\d+", tag):
        return None, f"tag non valido: {tag!r}"
    versione = tag[1:]
    if release.get("isDraft", release.get("draft")):
        return None, "la release è ancora una bozza: pubblicala prima"
    data = release.get("published_at", release.get("publishedAt", ""))[:10]
    if not re.fullmatch(r"\d{4}-\d{2}-\d{2}", data):
        return None, f"data di pubblicazione non valida: {data!r}"
    nota = release.get("name") or ""
    if not isinstance(nota, str):
        return None, "nome della release non valido"
    trovati = {}
    for chiave, suffisso in SUFFISSI.items():
        nome = f"ShiftAnything-{versione}-{suffisso}"
        candidato = next((a for a in release.get("assets", [])
                          if isinstance(a, dict) and a.get("name") == nome
                          and a.get("state") == "uploaded"), None)
        if (candidato is None or not isinstance(candidato.get("size"), int)
                or candidato["size"] <= 0):
            return None, f"pacchetto mancante o non caricato: {nome}"
        trovati[chiave] = {"url": f"{DEPOSITO}/releases/download/{tag}/{nome}",
                           "bytes": candidato["size"]}
    base = f"{DEPOSITO}/releases/download/{tag}/"
    return {"version": versione, "date": data, "nota": nota,
            "packages": trovati, "checksum": base + "SHA256SUMS.txt",
            "url": f"{DEPOSITO}/releases/tag/{tag}"}, ""


def conteggi_da_counts(counts, versione):
    if counts.get("version") != versione:
        return None, "counts.json è della versione " + repr(counts.get("version"))
    installa = counts.get("install")
    if not isinstance(installa, dict):
        return None, "counts.json senza la mappa install"
    numeri = {}
    for chiave in CHIAVI_CONTEGGI:
        valore = installa.get(chiave)
        if not isinstance(valore, int) or not 0 < valore < 100_000:
            return None, f"conteggio non valido per {chiave}: {valore!r}"
        numeri[chiave] = valore
    catalogo = counts.get("catalog")
    commit = counts.get("commit")
    if not isinstance(catalogo, int) or catalogo <= 0:
        return None, f"catalogo non valido: {catalogo!r}"
    if not isinstance(commit, str) or not re.fullmatch(r"[0-9a-f]{40}", commit):
        return None, "commit di counts.json non valido"
    return {"numeri": numeri, "catalogo": catalogo, "commit": commit}, ""


def main(argv=None):
    parser = argparse.ArgumentParser()
    parser.add_argument("--html", required=True)
    parser.add_argument("--tsx", required=True)
    parser.add_argument("--release-json", required=True)
    parser.add_argument("--counts", required=True)
    parser.add_argument("--catture", default=None)
    parser.add_argument("--corpo", default=None)
    parser.add_argument("--dry-run", action="store_true")
    argomenti = parser.parse_args(argv)

    html_percorso = Path(argomenti.html)
    tsx_percorso = Path(argomenti.tsx)
    try:
        release = json.loads(Path(argomenti.release_json).read_text(encoding="utf-8"))
        counts = json.loads(Path(argomenti.counts).read_text(encoding="utf-8"))
    except (OSError, ValueError) as e:
        return errore(str(e))
    if not html_percorso.is_file() or not tsx_percorso.is_file():
        return errore("manca shiftanything.html o page.tsx nel checkout indicato")

    tag = release.get("tag_name", release.get("tagName", ""))
    versione = tag[1:] if tag.startswith("v") else ""
    nuova, problema = pacchetti_da_release(release)
    if nuova is None:
        return errore(problema)
    conteggi, problema = conteggi_da_counts(counts, versione)
    if conteggi is None:
        return errore(problema)

    html = html_percorso.read_text(encoding="utf-8")
    incontro = BLOB.search(html)
    if not incontro:
        return errore("blocco di riserva non trovato nella pagina")
    try:
        testo_blob = incontro.group(0)
        vecchia = json.loads(testo_blob[testo_blob.index(">") + 1:testo_blob.rindex("<")])
        vecchia_versione = vecchia["release"]["version"]
    except (ValueError, KeyError):
        return errore("riserva esistente illeggibile")
    if vecchia_versione == versione:
        return errore(f"la pagina è già alla {versione}")

    adesso = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%S.%f+00:00")
    fonti = vecchia.get("sources", {})
    blob = {"sources": fonti, "release": nuova,
            "counts": conteggi["numeri"], "builtAt": adesso,
            "catalog": conteggi["catalogo"], "commit": conteggi["commit"]}

    data_testo = data_italiana(nuova["date"])
    if data_testo is None:
        return errore("data della release non valida")
    vecchia_minore = ".".join(vecchia_versione.split(".")[:2])
    nuova_minore = ".".join(versione.split(".")[:2])
    html = BLOB.sub('<script type="application/json" id="shiftanything-data">'
                    + json.dumps(blob, separators=(",", ":")) + "</script>", html, count=1)
    html = html.replace(f"v{vecchia_versione}", f"v{versione}")
    html = html.replace(f"v{vecchia_minore}", f"v{nuova_minore}")
    html = html.replace(vecchia_versione, versione)
    for chiave in SUFFISSI:
        html = re.sub(r'(<span data-shift-size="%s">)[^<]*(</span>)' % chiave,
                      r"\g<1>" + megabyte(nuova["packages"][chiave]["bytes"]) + " MB" + r"\g<2>", html)
    for chiave in CHIAVI_CONTEGGI:
        html = re.sub(r'(<span data-shift-count="%s">)\d+(</span>)' % chiave,
                      r"\g<1>" + str(conteggi["numeri"][chiave]) + r"\g<2>", html)
    html = re.sub(r"(<span data-shift-date>)[^<]*(</span>)",
                  r"\g<1>" + data_testo + r"\g<2>", html)
    if re.search(r"<p data-shift-nota>[^<]*</p>", html):
        html = re.sub(r"<p data-shift-nota>[^<]*</p>",
                      "<p data-shift-nota>" + nuova["nota"] + "</p>", html, count=1)
    else:
        punto = re.search(r"(<p>Scegli il pacchetto per il tuo sistema\. I file sono quelli della release.*?</p>)", html)
        if not punto:
            return errore("punto di inserimento della nota non trovato")
        html = html.replace(punto.group(1), punto.group(1)
                            + "<p data-shift-nota>" + nuova["nota"] + "</p>", 1)
    if vecchia_versione in html:
        return errore(f"resta la versione {vecchia_versione} nella pagina")

    tsx = tsx_percorso.read_text(encoding="utf-8")
    incontro_tsx = re.search(r'RISERVA_VERSIONE = "([^"]+)"', tsx)
    if not incontro_tsx or incontro_tsx.group(1) != vecchia_versione:
        return errore("RISERVA di page.tsx non allineata alla pagina")
    tsx = tsx.replace(f'RISERVA_VERSIONE = "{vecchia_versione}"',
                      f'RISERVA_VERSIONE = "{versione}"', 1)
    for chiave, suffisso in SUFFISSI.items():
        chiave_tsx = CHIAVI_TSX.get(chiave, chiave)
        tsx, cambi = re.subn(r'(%s: \{ formato: "%s", peso: ")[0-9]+(" \})'
                             % (chiave_tsx, suffisso),
                             r"\g<1>" + str(nuova["packages"][chiave]["bytes"]) + r"\g<2>", tsx)
        if cambi != 1:
            return errore(f"peso {chiave} non trovato in page.tsx")
    if vecchia_versione in tsx:
        return errore(f"resta la versione {vecchia_versione} in page.tsx")

    catture = []
    if argomenti.catture:
        origine = Path(argomenti.catture)
        mancanti = [nome for nome in CATTURE if not (origine / nome).is_file()]
        if mancanti:
            return errore("catture mancanti: " + ", ".join(mancanti))
        catture = list(CATTURE)

    if argomenti.dry_run:
        print(f"ramo: auto/shiftanything-{tag}")
        print(f"release: {tag} {nuova['nota']!r} del {data_testo}")
        print("conteggi: " + ", ".join(f"{c} {conteggi['numeri'][c]}" for c in CHIAVI_CONTEGGI))
        print("pesi: " + ", ".join(f"{c} {megabyte(nuova['packages'][c]['bytes'])} MB" for c in SUFFISSI))
        print(f"catture: {len(catture)} file" if catture else "catture: invariate")

    if argomenti.corpo:
        schermate = ("sostituite dalle nuove" if catture
                     else "invariate: rieseguire con le catture della release")
        Path(argomenti.corpo).write_text(
            f"Sh*ftAnything {tag}: riserva e schermate aggiornate.\n\n"
            f"- Release {tag} {nuova['nota']!r} del {data_testo}.\n"
            "- Riserva: public/sito/shiftanything.html (versione, data, pesi, conteggi "
            + ", ".join(f"{c} {conteggi['numeri'][c]}" for c in CHIAVI_CONTEGGI)
            + ", nota) e RISERVA in app/shiftanything/page.tsx.\n"
            f"- Schermate della pagina: {schermate}.\n"
            f"- Pagina Next: aggiungere public/shiftanything/{versione}/ con le 5 schermate "
            "(catalogo, shifter, trova, kit, le-mie-app).\n\n"
            "Apre da sola a ogni release (packaging/pubblica-release.sh, sottocomando sito): "
            "controllare i numeri e unire.\n",
            encoding="utf-8")
    if argomenti.dry_run:
        return 0

    html_percorso.write_text(html, encoding="utf-8")
    tsx_percorso.write_text(tsx, encoding="utf-8")
    if catture:
        destinazione = html_percorso.parent / "arte" / "shiftanything" / "catture"
        destinazione.mkdir(parents=True, exist_ok=True)
        for nome in catture:
            shutil.copyfile(origine / nome, destinazione / nome)

    print(f"pagina aggiornata alla {versione}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
