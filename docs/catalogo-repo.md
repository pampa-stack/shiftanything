# Catalogo Repo

La sezione Repo usa un file JSON separato, `data/repo.json`, servito da GitHub Raw
dal ramo `main`. La Tauri avvia il download in background e il web lo avvia
all'apertura della pagina Repo. Il file non entra nei pacchetti desktop o web.
Il client accetta al massimo 10.000 schede e 16 MiB, non segue redirect e tratta
i campi del feed come testo. I link aprono solo pagine HTTPS di repository GitHub.
Il catalogo installabile firmato e il suo formato v2 restano indipendenti.

La selezione delle schede spetta al controllo di installabilità (#576). Il testo
italiano e inglese spetta alla generazione e revisione delle schede (#579).
L'input di `tools/catalogo_repo.py` è il sottoinsieme JSONL già selezionato e
revisionato. Mantiene i campi comuni di #575 (`fonte`, `id_fonte`, `repo`,
`nome`, `licenza`, `stelle`), con i seguenti campi aggiuntivi:

| Campo | Valore |
|---|---|
| `category` | Chiave di una categoria del catalogo, come `sviluppo` |
| `language` | Linguaggio principale del repository |
| `updated` | Data UTC `YYYY-MM-DD` dell'ultimo aggiornamento, oppure `null` |
| `description` | Oggetto `{it, en}` con la descrizione revisionata |
| `audience` | Oggetto `{it, en}` con il pubblico della scheda |

Il comando esclude i repository già in `curated.json`, unifica le righe identiche,
rifiuta duplicati discordanti e ordina per stelle. Per aggiornare il feed,
generare un file di appoggio con `python3 tools/catalogo_repo.py repo-verificati.jsonl > data/repo.json.new`
e sostituire `data/repo.json` solo se il comando termina con successo. La modifica
arriva agli utenti dopo l'integrazione del feed in `main`. Il feed iniziale è
vuoto in attesa di righe selezionate e revisionate.

## Verifica riproducibile

`node --test tools/tests/test_repo.mjs` verifica i filtri combinati, le date
sconosciute e gli indirizzi. `python3 tools/bench_repo.py --captures CARTELLA`
richiede Playwright e Chromium. Usa 10.000 progetti inventati per questa prova
e stampa i byte, il tempo da navigazione al primo risultato e cinque misure
per ricerca, scorrimento e cambio pagina. Il download è simulato in locale.
Le catture e gli alberi di accessibilità rimangono nella cartella dei risultati.
