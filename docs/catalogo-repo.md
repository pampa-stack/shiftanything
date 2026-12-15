# Catalogo Repo

La sezione Repo legge `shift-repo-v1.signed`, un file separato del catalogo remoto.
La Tauri lo scarica in background dalla release `catalogo` con lo stesso client
del catalogo delle app. La pagina web scarica una copia identica dalla propria
directory sul server, perché GitHub Releases non espone l’asset via CORS.
Il file resta fuori dai pacchetti.

Entrambi i client verificano con la chiave Ed25519 del catalogo remoto. La
prima riga contiene la firma Base64 e tutti i byte successivi formano il JSON
firmato, con formato `shift-repo-v1`. I client controllano la firma prima di
leggere il JSON e applicano i tetti di 10.000 schede e 16 MiB di payload.
Il web usa Web Crypto e richiede HTTPS o localhost.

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
rifiuta duplicati discordanti e ordina per utilità stimata. Precedono gli
strumenti per l'ufficio e l'attività quotidiana, seguiti da quelli per il
lavoro creativo e la gestione dei file, poi da quelli per dati e operazioni
e infine da quelli per lo sviluppo specialistico. A parità di fascia contano le stelle
in ordine decrescente e infine l'indirizzo del repository.

Le 3.000 schede pubblicabili si trovano in
[`data/repo/repo-verificati.jsonl`](../data/repo/repo-verificati.jsonl).
Il [referto dei due lotti](../data/repo/README.md) riporta i conteggi, il confronto
con GitHub e le istruzioni per rifare la selezione.

Con i dati già revisionati, il responsabile del catalogo può preparare,
firmare e verificare lo stesso file per entrambi i client:

```sh
python3 tools/catalogo_repo.py data/repo/repo-verificati.jsonl > shift-repo-v1.json &&
python3 tools/catalogo_remoto.py sign --in shift-repo-v1.json --out shift-repo-v1.signed &&
python3 tools/catalogo_remoto.py verify --in shift-repo-v1.signed --public-key crates/core/assets/shift-catalog-public-key.pem
```

Dopo l’autorizzazione alla pubblicazione, usare
`packaging/pubblica-release.sh catalogo shift-repo-v1.signed` e distribuire gli
stessi byte accanto a `repo-en.html` e `repo-it.html` sul server web. La firma usa
la chiave già configurata per il catalogo remoto. Finché l’asset non è disponibile
il pannello mostra lo stato di errore e offre il tasto Riprova.

## Verifica riproducibile

`node --test tools/tests/test_repo.mjs` verifica i filtri combinati, le date
sconosciute e gli indirizzi. `python3 tools/bench_repo.py --captures CARTELLA`
richiede Python con Playwright e cryptography. Per l’Air, eseguire dalla radice del repository:

```sh
python3 -m playwright install webkit
python3 tools/bench_repo.py --browser webkit --captures /tmp/shift578-repo-air
```

La prova usa 10.000 progetti sintetici e un server locale che serve il feed
firmato con una chiave effimera. Misura il tempo dalla navigazione al primo
risultato e rileva cinque tempi per ricerca, scorrimento e cambio pagina.
Salva le catture e gli alberi di accessibilità per il web e il frontend Tauri
servito in locale, in italiano e inglese, a 1440 e 390 px.

Per misurare le schede reali, generare il JSON come sopra e passarlo al
benchmark con `--payload shift-repo-v1.json`. Il benchmark firma una copia
temporanea e riporta il peso del JSON, della busta firmata e della busta
compressa con gzip. Per il frontend Tauri servito in locale riporta anche
il tempo dal primo clic sulla scheda Repo al primo risultato visibile e la
mediana di cinque riaperture con il feed già caricato.

Su Chromium si può anche misurare l'effetto della paginazione:

```sh
python3 tools/bench_repo.py --browser chromium --compare-pagination --captures /tmp/shift578-repo
```

Il confronto usa la pagina web inglese a entrambe le larghezze e cambia solo
la dimensione della pagina nella copia temporanea servita dal benchmark.
Per ogni variante (10.000 o 30 schede) riporta le mediane di tre avvii con
contesti browser nuovi. Il tempo include l'attesa del primo risultato visibile
e di due frame. La memoria riportata è l'heap JavaScript vivo dopo la garbage
collection e copre solo la memoria gestita dal motore JavaScript.
