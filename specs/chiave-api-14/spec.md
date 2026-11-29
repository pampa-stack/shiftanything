# Specifica: Sh*ftAnything si comanda con una chiave API (#14)

Fase 2/9, 29 novembre 2026. Mandato di SHIFTANYTHING - MAIN, issue #14. Base: `f/pro-371-next-verification` (6e1b03a). Ramo: `f/chiave-api-14`.

## Pezzo → repo che lo fa già

| Pezzo | Repo o libreria | Stelle · ultimo commit · licenza | Dove è già |
|---|---|---|---|
| Chiave nel portachiavi (Mac Keychain, Windows Credential Manager, Secret Service su Linux) | `keyring` 4.2.0, feature `v1` (open-source-cooperative/keyring-rs) | 787 · 26 nov 2026 · MIT OR Apache-2.0 · eccezione alle 1.000 stelle approvata da Pampa il 28 nov | nuova |
| Server HTTP locale | `hyper` 1.x, `server` + `http1` (hyperium/hyper) con `hyper-util` e `http-body-util` | 16.489 · 23 nov 2026 · MIT | già nel `Cargo.lock` (client di Tauri e reqwest) |
| Esecuzione asincrona del server | `tokio` 1.54 (tokio-rs/tokio) | già nel lock, la usa Tauri | già nel lock |
| Confronto della chiave a tempo costante | `subtle` 2.6 (dalek-cryptography/subtle) | BSD-3-Clause | già nel lock |
| Numeri casuali per chiave e id | `getrandom` 0.3 | MIT OR Apache-2.0 | già dipendenza di `crates/native` |
| Schema di comportamento: chiave generata dall'app, header `Authorization: Bearer`, solo localhost | coddingtonbear/obsidian-local-rest-api | 3.211 · 27 nov 2026 · MIT | solo come riferimento di comportamento, nessun codice copiato |
| Coda verso l'app e controlli sullo stato | `crates/native/src/automation.rs` (`request.json`, `snapshot.json`) e `Request::validate_state` in `crates/core/src/automation.rs` | nostro | è il ponte che usa già `tools/mcp_catalogo.py` |

Scartati: `tiny_http` (1.144 stelle, ultimo commit agosto 2024: oltre 6 mesi); `axum` (aggiunge un router che per 5 indirizzi non serve). Joplin Web Clipper (AGPL): sorgente mai letto.

Il codice nostro è solo colla: controllo di Host, Origin, chiave e permesso, e l'aggancio al ponte.

## Cosa fa

Un agente esterno (curl, uno script, un coding agent) parla con l'app su `http://127.0.0.1:47615` con una chiave. L'API è spenta di base.

### Chiavi

1. **Creazione** dalle Impostazioni dell'app Tauri: nome e permessi scelti con caselle. L'app genera 32 byte casuali. Formato: `sfa_<id di 16 caratteri esadecimali>_<segreto di 64 caratteri esadecimali>`. La chiave intera si mostra una volta sola, con il pulsante Copia.
2. **Dove sta:** il segreto e i permessi stanno solo nel portachiavi del sistema (servizio `ShiftAnything local API`, account = id della chiave). Su disco (`<dati>/local-api/keys.json`) c'è solo l'elenco per la finestra: id, nome, permessi, data di creazione. I permessi che contano sono quelli del portachiavi.
3. **Revoca:** toglie la chiave dalla memoria e dall'elenco, poi dal portachiavi; la richiesta successiva è rifiutata subito, anche se il portachiavi non risponde.
4. **Lettura del portachiavi:** solo all'accensione dell'API e alla creazione, mai durante una richiesta (un avviso del sistema non deve bloccare il server).
5. **Mai in chiaro:** la chiave non va mai in file, log, registro delle azioni, messaggi d'errore o output di `eprintln!`. Il registro scrive solo l'id.

### Permessi (scelti alla creazione, almeno uno)

| Permesso | Cosa apre |
|---|---|
| `read` | catalogo, scheda di un'app, inventario, stato di una richiesta |
| `install` | operazione `install` |
| `update` | operazioni `update` e `update_all` |
| `remove` | operazione `remove` |

`cancel` è permesso a chi ha almeno uno tra `install`, `update`, `remove`. `open` non passa dall'API (non è nei 4 permessi della issue): risposta 403.

### Indirizzi

| Metodo e percorso | Permesso | Risposta |
|---|---|---|
| `GET /v1/catalog?q=<testo>` | `read` | app del catalogo curato (lo stesso `curated.json` dell'MCP), filtrate per id o nome |
| `GET /v1/apps/<id>` | `read` | la scheda dell'app, 404 se non c'è |
| `GET /v1/inventory` | `read` | lo `snapshot.json` del ponte, con `stale: true` se ha più di 10 secondi |
| `POST /v1/requests` con `{"operation": "...", "apps": ["..."]}` | secondo l'operazione | 202 con `request_id` e `"queued; explicit UI approval required"` |
| `GET /v1/requests/<id>` | `read` | stato come `get_request_status` dell'MCP |

### Stessa strada dell'MCP

`POST /v1/requests` fa esattamente ciò che fa `request_action` in `tools/mcp_catalogo.py`: legge `snapshot.json`, rifiuta se manca o è vecchio, controlla con `Request::validate_state` (il controllo Rust che l'MCP rispecchia), poi pubblica `request.json` nella stessa cartella del ponte con un collegamento atomico che non sovrascrive mai una richiesta in coda (`approval_queue_busy`). L'app la prende con `automation::take_request`, la ricontrolla e chiede **l'approvazione esplicita nella finestra**, come per l'MCP. L'API non installa niente da sola.

### Difese

1. Ascolto solo su `127.0.0.1` (indirizzo scritto nel codice, nessuna opzione per cambiarlo).
2. Header `Host` deve essere esattamente `127.0.0.1:47615` o `localhost:47615`: altrimenti 421 (difesa contro il DNS rebinding).
3. Una richiesta con `Origin` o con `Sec-Fetch-Site` diverso da `none` è rifiutata con 403: vengono da un browser. Nessuna risposta ha mai header CORS; `OPTIONS` riceve 405.
4. `POST` accetta solo `Content-Type: application/json` e corpo fino a 8 KiB.
5. Chiave mancante, malformata, sconosciuta o revocata: 401. Confronto a tempo costante.
6. Permesso mancante: 403 con il nome del permesso che serve.

### Registro delle azioni

Ogni richiesta aggiunge una riga JSON: ora, id della chiave (o niente), metodo, percorso senza query e senza pezzi a forma di chiave, stato HTTP, motivo, `request_id` se c'è. Le richieste con chiave valida vanno in `<dati>/local-api/audit.jsonl`, i rifiuti senza chiave valida in `refused.jsonl`, così un'inondazione dal browser non cancella le azioni vere. Oltre 1 MiB ogni file passa a `.1` (uno solo). Le Impostazioni mostrano le ultime 10 azioni.

### Interruttore

Nelle Impostazioni dell'app Tauri, una sezione «API locale»: interruttore (spento di base, salvato in `<dati>/local-api/settings.json`), stato (accesa, porta occupata, portachiavi non disponibile), elenco chiavi con Revoca, creazione chiave, ultime azioni. Funziona solo con il ciclo di vita attivo (come l'MCP). Se la porta è occupata l'interruttore resta acceso, mostra il motivo e riprova a ogni apertura delle Impostazioni e a ogni avvio; prima di un riavvio dell'app il server si ferma.

## Criteri di finito

1. Test che **falliscono senza il controllo** (ognuno provato togliendo il controllo):
   - chiave sbagliata e chiave assente → 401;
   - `Host` diverso (`evil.example`, `127.0.0.1:1`) con chiave valida → esattamente 421;
   - `Origin: https://evil.example` o `Sec-Fetch-Site: cross-site` con chiave valida → esattamente 403;
   - chiave con solo `read` che chiede `install` → 403; con `install` → 202 e `request.json` letto da `take_request_in`;
   - il server è legato a un indirizzo di loopback (`local_addr().ip().is_loopback()`), e una connessione all'indirizzo di rete della macchina, se esiste, è rifiutata;
   - chiave revocata → 401.
   - nel registro e in tutti i file della cartella dati la chiave non compare (0 risultati).
2. `cargo fmt --all --check`, `clippy -D warnings` e test con `--no-fail-fast` dei crate toccati verdi; `cargo xtask wasm` se tocco `core`.
3. Prova dal vivo su Linux (AX42), Mac (Air) e Windows (VM AX42, quando libera): accendo l'API, creo una chiave con `read`, curl legge il catalogo, prova un'installazione → 403; la chiave si vede nel portachiavi del sistema e una ricerca sul disco dà 0 risultati; revoca → 401. Catture lette. Con una chiave `install`+`remove`: installo e tolgo un'app approvando nella finestra (guest Linux).
4. Licenza di ogni crate nuovo nel lock controllata con `standards/licences.md`; righe in `ATTRIBUTION.md` e `NOTICE` se servono.

## Fuori da questo lavoro

Interfaccia egui (la beta è l'app Tauri). HTTPS locale (la chiave viaggia in loopback come in obsidian-local-rest-api in modalità http). Approvazione automatica senza finestra: resta l'approvazione esplicita, come per l'MCP; toglierla è una decisione da prendere a parte.
