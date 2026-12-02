# Piano: correzioni dalla revisione della beta 0.21 (#31)

Fase 3/9. Un commit per punto, push a ogni commit.

## Punto 1 · dati di Umi-OCR (`core/pending.rs`, `native/install/archive_tree.rs`)

- `ArchiveLayout` ottiene `user_folders: &[UserFolder]`; `UserFolder { path, shipped }`: ogni voce direttamente dentro `path` che non è in `shipped` è dell'utente. Umi-OCR: `path = "UmiOCR-data/plugins"`, `shipped = ["linux_x64_PaddleOCR-json_v141"]`. `keep` diventa `.settings`, `.pre_settings`, `themes.json`.
- Aggiornamento (`carry_settings`): per ogni voce utente della copia vecchia, se la copia nuova non ha già quel nome, copia ricorsiva: file con `hard_link` (non segue link; ripiego: copia aprendo con `NOFOLLOW` via `rustix`), cartelle nuove con permessi del proprietario, link ricreati com'erano e mai seguiti. Non si sposta: se lo scambio fallisce la copia vecchia deve restare intera. `shipped` elenca tutti i nomi inclusi nelle versioni con ricevuta: si aggiunge, non si toglie.
- Rimozione (`prune`): una voce che `keep` nomina o che è utente non si tocca e non si scende; il resto va via come oggi.
- Controlli della ricetta: ogni percorso senza `..` né radice, ogni nome di `shipped` è un solo componente.
- Test: aggiornamento e rimozione con `themes.json`, `.pre_settings`, plugin utente con file annidati e link; il plugin incluso si sostituisce e si cancella; una voce utente con lo stesso nome di una nuova dell'archivio non la sovrascrive.
- Documentazione: la riga di `docs/verification/pro-371-beta-021-lot/README.md` e il commento di `pending.rs`.

## Punto 2 · linea lenta (`apps/shiftanything-tauri-proof/src/launcher_update/signed.rs`)

- `read_timeout(30 s)` e `connect_timeout(15 s)` si aggiungono al `configure_client` che c'è già (ha solo `https_only`; lo usa anche lo scaricamento); `update.timeout` da 180 s a 30 minuti, tetto di tempo e non di memoria.
- Funzione `limits(client, idle)`, senza `https_only`, chiamata da `check()` dopo di esso; test con un server locale su `127.0.0.1` (idle 1 s) che manda un pezzo ogni 100 ms per più di un limite totale di 500 ms, e uno che si ferma: il primo passa (e un client con tetto totale di 500 ms fallisce), il secondo fallisce.
- Dipendenza diretta `reqwest` (stessa versione del plugin, nessuna feature) per nominare il tipo del builder; `Cargo.lock` aggiunge solo l'arco.

## Punto 3 · coda dopo l'archivio (`archive_tree.rs`)

- `const MAX_TRAILING_BYTES: u64 = 1 MiB`; `drain_after_end(reader)` legge con `take(limit + 1)` e dà errore se supera; dopo la lettura xz deve comunque uscire con 0.
- Test: archivio con 1 MiB + 1 di zeri dopo la fine → errore e copia installata intatta; la funzione con un lettore infinito non legge più di `limit + 1`; archivio con coda normale (10 KiB) passa.

## Punto 4 · test

- Verifica per mutazione di ogni test dei tre file; quelli che passano anche con il codice rotto si correggono (nome o contenuto).
- Nuovi: `MAX_ENTRIES` e `MAX_UNPACKED_BYTES` (limiti abbassati solo nel test, con un parametro `Limits` che `install` fissa alle costanti), `channel()` positivo con una chiave minisign vera di prova, codici di errore esatti.

## Prove

`cargo fmt --all --check`; `cargo clippy -p artcraft-launcher-core -p artcraft-launcher-native -p shiftanything-tauri-proof --all-targets -- -D warnings`; `cargo test` degli stessi tre; `cargo xtask wasm` (si tocca `core`). Un solo `target/`, cancellato alla fine.
