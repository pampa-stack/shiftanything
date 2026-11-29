# Critica del piano (fase 4)

**Chi ha criticato:** un sub-agent Claude in sola lettura (`codex-consultant`), che ha letto il codice del
piano e il sorgente di `tauri-plugin-updater` 2.12.0. **Codex non ha criticato:** `codex exec` risponde
«usage limit… try again at Dec 3rd, 2026 5:35 PM» (provato il 29 nov 2026). La critica è quindi della stessa
famiglia dell'autore: la revisione di fase 7 è comunque di una sessione Claude nuova (eccezione di Pampa
del 23 nov), e Codex resta da fare quando torna disponibile, se Pampa lo vuole.

| # | Gravità | Rilievo (fonte) | Esito |
|---|---|---|---|
| 1 | Alta | `signature` non nasce dal controllo: `Minisign`/`Base64`/`SignatureUtf8` si producono solo alla verifica del download (`updater.rs:1572, 1752`); `release_invalid` (`signed.rs:106`) è fuori dai 4 motivi | **Accolto.** Motivi del controllo: `network`, `server`, `release` (file o pacchetto non valido: firma mancante o indirizzo del pacchetto non fidato), `other`. «Firma non valida» non compare nella barra: la firma del pacchetto si verifica al download e quell'errore ha già la sua fascia (`download_or_signature_failed`). |
| 2 | Media | 404/5xx → `ReleaseNotFound` → `server`: giusto (`updater.rs:555-574`); ma un tempo scaduto a metà corpo (`res.json()`, `:536`) è `Reqwest` con `is_timeout` → `network` | **Accolto.** Scritto nel piano e provato con un errore vero. |
| 3 | Media | Snapshot vecchio su disco con `last_check` vecchio | **Già coperto:** `get_inventory` e `/v1/inventory` marcano `stale` se `updated_at` ha più di 10 s; `last_check.at` dà l'ora del controllo. Test: il campo viaggia insieme a `updated_at`. |
| 4 | Media | Un valore globale con due scrittori rende i test flaky | **Accolto.** Niente globale: `native_snapshot` (unico chiamante di `NativeState::snapshot`) prende la vista da `LauncherUpdater` prima di bloccare `NativeState` e la passa come parametro. |
| 5 | Media | Feature `update-check-proof` si unifica con `--all-features` | **Accolto.** Variabile `SHIFT_UPDATE_CHECK_PROOF=1`, letta solo con `debug_assertions`; salta soltanto `installed_path()` di `configure`; l'installazione lo richiama e si rifiuta. |
| 6 | Media | La riga con l'ora cambia a ogni controllo: la regione `status` annuncia ogni ora | **Accolto.** Il testo non contiene l'ora (non cambia da un controllo riuscito al successivo); l'ora sta nel `title`. |
| 7 | Media | `export_tauri_proof` va sempre rilanciato | **Accolto**, con `git diff` per vedere se cambia qualcosa. |
| 8 | Bassa | `unshare -rn` negato; il piano B non copre DNS | Si prova prima `unshare`; il test del motivo asserisce `is_connect`. |
| 9 | Bassa | Il test di `signed.rs` che legge il testo di `check` si rompe a ogni cambio | Si adatta e, se serve, si riscrive come test di comportamento. |
