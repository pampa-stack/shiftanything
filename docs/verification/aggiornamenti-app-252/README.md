# BLOCCO — quale indirizzo Orca raggiunge SHIFTANYTHING - MAIN da VPS1, e dove si trova il rapporto completo della sentinella #252?

Lavoro **incompleto**, revisione da fare dal MAIN. Nessuna scheda, versione, evidenza SHIFTER, voce Trova app/Kit o baseline è stata modificata: la lettura integrale delle fonti non è riuscita. Il referto conserva il risultato parziale del generatore, non un aggiornamento approvato.

Il 7 dicembre 2026 sono stati letti integralmente corpo e commenti del ticket #252 (nessun commento), cercate issue/PR analoghe e verificati i commit recenti di `origin/main`. La base del lavoro è `dffcff8aac54eb16bda907fc25526b3eb3a04bb2`; l'unione di `origin/main` non ha portato modifiche.

## Blocchi riscontrati

- GitHub REST restituisce HTTP 403 per quota API condivisa esaurita (`remaining: 0`, riscontrato alle 15:35:34 UTC). Fermate le chiamate dopo il riscontro. Le risposte fallite del generatore non provano assenza di cambiamenti.
- Il ticket elenca 140 app con release o documentazione cambiata, poi nuove voci AI, e omette altre 90 voci oltre il limite di 200. Lo script giornaliero conserva lo snapshot solo in una directory temporanea eliminata a fine esecuzione: il ticket da solo non permette di ricostruire le righe omesse. Nessuna nuova scoperta AI è stata avviata, per non consumare ulteriormente la quota condivisa.
- Gli invii con `orca orchestration send --to orca_session_id:4c4b6e04-7894-4f08-89f6-347450a4f191 --type status` falliscono con `session_caller_unknown`: la sessione non esiste sull'host raggiunto. Anche il tentativo sul collegamento salvato VPS-BOT non ha consegnato il messaggio. Serve un indirizzo raggiungibile; nessun messaggio è stato inviato a Pampa.

## Risultato parziale e ripresa

`lettura-parziale.json` è il `release-report.json` prodotto da `tools/aggiorna_release.py`, limitato con `--app` alle 140 app e con `--docs-baseline tools/doc-hashes.json`. Non contiene testi delle fonti. Ha letto 13 release (127 saltate), osservato 11 differenze di release/metadati e controllato 67 pagine (73 saltate), con 18 hash diversi. Le voci saltate restano da verificare, anche quando il motivo generico è `release_source_error` o `doc_source_error`.

I dati osservati sono soltanto una ricevuta diagnostica. In particolare gli hash delle pagine di Penpot e Magpie differiscono anche dai valori del ticket: vanno riletti e ne va verificata la stabilità prima di approvarli. Non importare automaticamente questo rapporto nel catalogo.

Alla ripresa: rileggere le fonti di tutte le righe, recuperare anche le voci AI omesse, applicare solo i cambiamenti documentati usando i generatori del repository, confrontare una seconda sentinella con le baseline aggiornate. Quindi unire nuovamente `origin/main`, rilanciare generatori e controlli richiesti e preparare la tabella app → cambiamento per la PR con base `main` e `Closes #252`. Non è stata aperta una PR risolutiva per un lavoro incompleto.

## Controlli eseguiti

- `python3 tools/catalogo_remoto.py check`: riuscito sul catalogo invariato.
- `python3 tools/funzioni_catalogo.py verifica`: riuscito, i tre file coincidono col catalogo.
- Toolchain host individuata in `/home/ubuntu/.cargo/bin` (`rustc 1.99.1`). Nessun crate modificato; fmt, clippy, test Rust, wasm e suite Python/Node non eseguiti in questa fase.
- Dipendenze Python scaricate come wheel PyPI, SHA-256 verificato prima dell'estrazione in `plan/252/python`; non installate globalmente e non usate per dichiarare test riusciti.
- Nessuna immagine, guest, dipendenza di produzione, tag o release creati. Nessun sorgente GPL/LGPL/AGPL letto: la raccolta era limitata a documentazione pubblica e metadati delle release.

La rimozione finale riguarda esclusivamente la directory ignorata `plan/252` di questo worktree, elencata prima della rimozione. Nessun guest da eliminare. `cargo clean` usa il target interno al worktree, con `CARGO_BUILD_JOBS=3`.
