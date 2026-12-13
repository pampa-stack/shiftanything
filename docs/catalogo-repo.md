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
rifiuta duplicati discordanti e ordina per stelle.

Con i dati già revisionati, il responsabile del catalogo può preparare,
firmare e verificare lo stesso file per entrambi i client:

```sh
python3 tools/catalogo_repo.py repo-verificati.jsonl > shift-repo-v1.json &&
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

La prova usa 10.000 progetti inventati per questa prova
e stampa i byte, il tempo da navigazione al primo risultato e cinque misure
per ricerca, scorrimento e cambio pagina. Un server locale serve il feed firmato con una chiave effimera.
Le catture e gli alberi di accessibilità rimangono nella cartella dei risultati.
