# Piano: chiave API locale (#14)

Fase 3/9. Specifica: `spec.md` in questa cartella.

## File

| File | Cosa cambia |
|---|---|
| `crates/native/src/automation.rs` | `queue_in(root, &Request)`: stessa pubblicazione di `mcp_catalogo.py` (file temporaneo nella cartella, `fsync`, `hard_link` su `request.json` che non sovrascrive, poi cancella il temporaneo). `published_snapshot_in(root)`: legge `snapshot.json` senza seguire link, un solo link, massimo 1 MiB. Versioni pubbliche `queue` e `published_snapshot` sulla cartella vera. Niente cambia per l'MCP. |
| `apps/shiftanything-tauri-proof/src/local_api/mod.rs` | `LocalApi`: impostazioni (`settings.json`), accensione e spegnimento del server, comandi Tauri (`local_api_state`, `local_api_set_enabled`, `local_api_create_key`, `local_api_revoke_key`). |
| `apps/shiftanything-tauri-proof/src/local_api/keys.rs` | formato della chiave, generazione con `getrandom`, `SecretStore` (portachiavi con `keyring`, memoria per i test), elenco `keys.json` senza segreti, cache in memoria `id → (segreto, permessi)`, confronto con `subtle`. |
| `apps/shiftanything-tauri-proof/src/local_api/server.rs` | server `hyper` http1 su `127.0.0.1:<porta>` in un thread con runtime tokio a un filo; controlli nell'ordine Host → Origin/Sec-Fetch-Site → chiave → permesso → percorso; risposte JSON; spegnimento con un canale. |
| `apps/shiftanything-tauri-proof/src/local_api/audit.rs` | riga JSON per richiesta, rotazione a 1 MiB, lettura delle ultime 10. |
| `apps/shiftanything-tauri-proof/src/main.rs` | registra lo stato e i 4 comandi. |
| `apps/shiftanything-tauri-proof/frontend/settings.js`, `settings.css` | sezione «API locale» nelle Impostazioni. |
| `apps/shiftanything-tauri-proof/Cargo.toml`, `Cargo.lock` | `keyring` 4.2 (v1), `hyper` (server, http1), `hyper-util` (tokio), `http-body-util`, `tokio` (rt, net, sync, macros), `subtle`, `getrandom`. |
| `ATTRIBUTION.md`, `NOTICE` | righe dei crate nuovi se lo standard lo chiede. |
| `docs/local-api.md` | come si usa: accendere, creare la chiave, esempi curl. |

## Ordine

1. `automation.rs` + test (coda atomica, coda occupata, link rifiutato).
2. `keys.rs` + test (formato, revoca, permessi dal portachiavi, chiave mai su disco).
3. `audit.rs` + `server.rs` + test con client TCP grezzo (serve per scrivere `Host` e `Origin` a mano).
4. `mod.rs`, `main.rs`, frontend.
5. Verifiche su AX42 (Linux), Air (Mac), VM Windows.

## Prova dal vivo

Guest Ubuntu dell'AX42 con desktop (Secret Service di GNOME): binario debug, profilo isolato con `--lifecycle`. Mac: Air, avvio normale con dati di prova cancellati a fine lavoro, Keychain Access per vedere la voce. Windows: VM, Gestione credenziali.

Nessuna migrazione: si torna indietro togliendo il commit; i file `local-api/` restano inerti.

## Metriche per l'online

0 test rossi; 0 risultati della chiave in una ricerca su disco; 7 rifiuti attesi su 7 nella prova dal vivo (senza chiave, chiave sbagliata, Host, Origin, permesso, revocata, `open`).
