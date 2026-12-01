# Funzioni dalla documentazione ufficiale (#210)

`tools/aggiorna_funzioni_doc.py` raccoglie le funzioni di un'app dalle sue
**pagine ufficiali** (fonti `agent[].source` in scheda, sito, README del repo).
Context7 e DeepWiki servono solo a trovare pagine: i loro testi non diventano
mai funzioni, e per i repo non GitHub (Kdenlive, LibreOffice) sono saltati.

## Uso

```bash
# una o piu' app
python3 tools/aggiorna_funzioni_doc.py --app ollama --app joplin --output /tmp/ricevute-210

# aggancio alla sentinella: rilegge solo le app con pagina cambiata
python3 tools/aggiorna_funzioni_doc.py --report <snapshot>/release-report.json --output /tmp/ricevute-210
```

La cartella di uscita non deve esistere. Contiene:

- `ricevute-funzioni-doc.json` e `.md`: prima/dopo per app (funzioni in scheda,
  candidate trovate, nuove proposte, scomparse segnalate);
- `proposte-funzioni-doc.json`: funzioni nuove come proposte `unverified`,
  ognuna con `source` (link ufficiale) e `found_on` (data).

## Regole

- Lo script **non scrive mai nel catalogo**: la scheda cambia solo con una PR.
- Una funzione non piu' trovata viene **segnalata, mai cancellata**.
- Titoli da sviluppo (installazione, build, test, API) non sono funzioni utente.
- Deterministico: stessa pagina, stessa ricevuta. Niente agenti, niente modelli.

## Sentinella

Il timer esistente (`tools/aggiorna_release.py --docs-baseline tools/doc-hashes.json`)
segnala già le pagine cambiate in `doc_changes` del `release-report.json`:
passare quel report a questo script è l'aggancio. Nessun timer nuovo.

## Test

```bash
python3 -m unittest tools.tests.test_aggiorna_funzioni_doc
```

Fixture locali in `tools/tests/fixtures/funzioni_doc/`, nessuna rete nei test.
