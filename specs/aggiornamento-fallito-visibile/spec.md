# L'app dice quando il controllo aggiornamenti non riesce (#91)

Visto nella prova della 0.22.0 (Windows, VM AX42): se il controllo dell'aggiornamento del launcher
fallisce (`check_failed`), `frontend/native.js` nasconde tutto. Chi usa l'app non sa se il controllo è
andato bene o no.

## Misure di partenza (commit 2f904bfe)

- `launcher_update.rs`: il controllo finisce in `Idle` (nessuna novità) o `Error` con `check_failed`
  (qualunque causa: `signed.rs` fa `map_err(|_| "check_failed")`). `Idle` vale anche per «mai
  controllato»: l'interfaccia non distingue.
- `native.js` `renderUpdate`: `check_failed`, `channel_disabled` e `installation_unsupported` nascondono la
  fascia. Il testo «Versione in uso» compare solo se la fascia è visibile per altri motivi.
- Barra in basso (`.status`): stato, riga dell'elenco verificato (`data-catalog-info`, `role=status`, #10),
  marchio Promptica. Testi it/en in `numbers.js` (`catalogLine`), provati da `tools/tests/test_numeri.mjs`.
- Interfaccia per agenti: il server MCP e `/v1/inventory` rilanciano `snapshot.json`
  (`core::automation::Snapshot`: `updated_at`, `apps`, `results`). Lo stato del launcher non c'è.

## Cosa fa

1. **Ogni controllo lascia un esito**: `last_check { outcome, reason, at }`. `outcome` = `up_to_date`
   (riuscito, nessuna novità), `available` (riuscito, novità) o `failed`. `reason` solo se `failed`:
   `network` (non raggiunge il server: DNS, connessione, tempo scaduto), `release` (il file della release non è valido: firma mancante o pacchetto da un indirizzo non fidato), `server` (il server risponde con un errore, un file che non si legge o senza la
   nostra piattaforma: per noi GitHub), `other`. `at` = secondi Unix. Nessun testo libero né indirizzo:
   solo codici.
2. **Barra in basso**: una riga nuova accanto a quella dell'elenco, `role=status`, senza toccare
   né nascondere le altre.
   - fallito: «Controllo aggiornamenti non riuscito · rete non raggiungibile» (o «risposta di GitHub non valida»,
     «pacchetto non valido», senza motivo per `other`); EN «Update check failed · network unreachable»,
     «invalid response from GitHub», «invalid package».
   - riuscito senza novità: «Aggiornamenti controllati · nessuna novità» / «Update check done · nothing new»; l'ora del controllo sta nel `title` (non nel testo: la regione `status` non annuncia ogni ora).
   - novità disponibile: nessuna riga (c'è già la fascia con «Installa»).
   - mai controllato, controllo in corso la prima volta, canale non attivo o installazione non supportata
     (build di sviluppo, profilo di prova): nessuna riga, perché non c'è niente da dire.
   Un esito resta finché il controllo successivo non ne scrive un altro (ogni ora).
3. **Agenti**: lo stesso stato (`current`, `status`, `error`, versione disponibile, `last_check`) è nel campo
   `launcher_update` dello snapshot pubblicato: lo vedono `get_inventory` (MCP) e `/v1/inventory`.
   Vecchi `snapshot.json` senza il campo si leggono ancora.
4. **Accessibile** (AGENTS.md regola 21): regione `role=status`, nome tradotto, il testo dice lo stato senza
   colore; contrasto del colore tenue già in uso.
5. **Stringhe**: it/en dentro `numbers.js` come `catalogLine`, con test.

## Criteri di finito (ognuno con la sua prova nel rapporto)

1. Test Rust: un errore di rete, uno di firma, uno del server e uno di altro tipo del plugin di aggiornamento
   diventano i 4 motivi; un controllo senza novità e uno fallito producono esiti diversi; lo snapshot
   pubblicato contiene `launcher_update`. Tolta la correzione, falliscono.
2. Test JS (`test_numeri.mjs`): le righe it/en per fallito (4 motivi), riuscito, e nessuna riga negli altri casi.
3. Test Python: il ponte MCP restituisce `launcher_update` da uno `snapshot.json` che lo contiene e
   non si rompe su uno che non lo contiene.
4. Prova dal vivo su Xvfb, app Tauri vera: rete staccata → riga «non riuscito · rete»; rete attiva con
   `latest.json` vero della 0.22.0 → «nessuna novità». Catture lette, IT e EN; stesso stato letto da
   `/v1/inventory`.
5. fmt, clippy `-D warnings`, test `--no-fail-fast` dei crate toccati e dell'app Tauri, test Python e node.
   Dopo l'unione col ramo base: `export_tauri_proof` (se tocco le pagine) e `catalogo_remoto.py check`.
6. Revisione ufficiale: Claude in sessione nuova, sola lettura, commento nella PR.

## Fuori da questo lavoro

- Pulsante «Riprova» nella barra (il controllo riparte da solo ogni ora; la fascia già lo offre per gli altri errori).
- Il launcher egui (`apps/artcraft-launcher`): ha il suo aggiornamento.
- Cambiare la fascia in alto o i suoi errori.
