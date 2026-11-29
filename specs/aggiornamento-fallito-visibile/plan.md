# Piano: aggiornamento fallito visibile (#91)

## Pezzo → repo che lo fa già

| Pezzo | Chi lo fa già | Stelle · ultimo commit · licenza | Dove è già |
|---|---|---|---|
| Controllo, errori tipizzati (`Error::Reqwest`, `ReleaseNotFound`, `Minisign`, …) | `tauri-plugin-updater` (tauri-apps/plugins-workspace) | 1.849 · 28 nov 2026 · Apache-2.0 | già in `Cargo.toml` (=2.12.0), sorgente in `~/.cargo/registry` |
| Distinzione rete/risposta dell'errore HTTP (`is_connect`, `is_timeout`, `is_decode`) | `reqwest` (seanmonstar/reqwest) | 11.992 · 23 nov 2026 · Apache-2.0 | già in `Cargo.toml` |
| Ponte verso gli agenti (`snapshot.json`, `get_inventory`, `/v1/inventory`) | nostro, già in `crates/native/src/automation.rs`, `tools/mcp_catalogo.py`, `local_api/server.rs` | — | si aggiunge un campo, non un canale |
| Formato dell'ora | `Intl.DateTimeFormat` (già usato in `catalogLine`) | — | `numbers.js` |

Nostro codice nuovo = solo colla: classificazione in 4 motivi, un campo, una riga di stato. Nessuna repo nuova.

## Pezzi

**A. `crates/core/src/automation.rs`** (puro, wasm-safe)
- `UpdateCheck { outcome: String, reason: Option<String>, at: i64 }`,
  `LauncherUpdate { current, status, error: Option<String>, available_version: Option<String>, last_check: Option<UpdateCheck> }`.
- `Snapshot.launcher_update: Option<LauncherUpdate>` con `#[serde(default, skip_serializing_if = "Option::is_none")]`: file vecchi si leggono, il launcher egui lo lascia vuoto.

**B. `apps/shiftanything-tauri-proof/src/launcher_update.rs` e `launcher_update/signed.rs`**
- `signed::check` restituisce `Err(CheckError { code, reason })`. `check_failed` resta il codice di `error`; il motivo viene da `classify(&tauri_plugin_updater::Error)`
  (errori che `updater.check()` può davvero dare, `updater.rs:432-600`): `Reqwest` con `is_connect/is_timeout/is_request` → `network` (anche il tempo scaduto a metà corpo);
  `Reqwest` di altro tipo (`is_decode`), `ReleaseNotFound` (anche per 404/5xx: lo stato non 2xx non è un errore del plugin), `TargetNotFound(s)`, `Serialization`, `Semver`, `Network` → `server`; il resto → `other`.
  `release_invalid` (firma mancante nel file o indirizzo del pacchetto non fidato) → `release`. «Firma non valida» non è un motivo del controllo (si verifica al download).
  Funzione pura, testata con errori veri (reqwest da una porta chiusa, da un tempo scaduto, da un corpo non JSON).
- `Snapshot` guadagna `last_check: Option<LastCheck>`. Si scrive dove oggi si chiama `change` dopo `signed::check`
  (tre rami: novità, nessuna novità, errore). I rami di `installation_unsupported` e `channel_*` non la scrivono.
  Funzione `record(&mut self, outcome, now)` pura, testata senza `AppHandle`.
- Vista per gli agenti senza globali: `LauncherUpdater::agent_view()` costruisce `core::LauncherUpdate` dallo stato; `native_snapshot` (unico chiamante) la prende prima di bloccare `NativeState`
  (nessun lock annidato) e la passa a `NativeState::snapshot(launcher_update)`, che la mette in `inventory` prima di `publish`.
- Prova dal vivo: `SHIFT_UPDATE_CHECK_PROOF=1`, letta solo con `debug_assertions` (in release non esiste il ramo): `configure` salta `installed_path()`,
  così su un Linux non installato da DEB il controllo gira davvero. L'installazione chiama ancora `installed_path()` e si rifiuta.

**C. Frontend**
- `numbers.js`: `updateCheckLine(update, language)` → `{text, title}`; stringhe it/en con i motivi (`network`, `server`, `release`, `other` senza motivo); il testo non contiene l'ora (non cambia da un controllo riuscito al successivo, così la regione `status` non annuncia ogni ora), l'ora sta nel `title` con `Intl.DateTimeFormat`.
- `native.js`: una `span[data-update-check][role=status]` dopo `catalogInfo`; si aggiorna a ogni `acceptUpdate`. Fascia in alto invariata.
- `nome accessibile`: il testo stesso (è già una frase intera).

**D. Agenti**: `mcp_catalogo.py` rilancia lo snapshot com'è; si aggiunge al testo di `get_inventory` che `launcher_update.last_check` dice se l'ultimo controllo è riuscito. Nessun codice nuovo.

**E. Documenti**: `docs/verification/aggiornamento-fallito-visibile-91/README.md` con le catture; una riga in `docs/` dove si descrive lo snapshot per agenti.

## Prove

Rust: `classify` (4 casi con `reqwest::Error` veri: connessione rifiutata su porta chiusa, tempo scaduto, decodifica; `Minisign`, `ReleaseNotFound`), `record` (3 esiti distinti; l'ultimo vince), serializzazione di `Snapshot` con e senza campo, lettura di JSON vecchio.
JS: `updateCheckLine` (it/en × 4 motivi + riuscito + assenze). Python: `test_verify_mcp_ponte.py` con snapshot nuovo e vecchio.
Dal vivo: build debug con `update-check-proof`, `SHIFT_LAUNCHER_UPDATE_ENDPOINT=https://github.com/pampa-stack/shiftanything/releases/latest/download/latest.json`
`SHIFT_UPDATE_CHECK_PROOF=1` e una chiave pubblica valida (la verifica della firma avviene solo al download), HOME usa e getta non isolata, Xvfb 1440×900.
(a) `unshare -rn` (nessuna interfaccia di rete) → «non riuscito · rete»; (b) rete normale → «nessuna novità» (la 0.22.0 è la più recente); IT e EN; poi `curl /v1/inventory` con la chiave locale.

## Rischi che conosco (da far rompere alla critica)

1. Un motivo sbagliato fa più danno di nessun motivo: ogni ramo di `classify` ha un errore vero nel test; `other` non mostra niente.
2. (superato dalla critica: niente globale, parametro di `snapshot`.)
3. Il plugin segue i reindirizzamenti: un 404 dopo il reindirizzamento è `ReleaseNotFound`, non `Reqwest`: finisce in `server`.
4. (superato dalla critica: l'ora sta nel `title`, il testo resta uguale.)
5. `unshare -rn` può essere negato su VPS2: piano B, un proxy di prova che rifiuta (`HTTPS_PROXY` verso una porta chiusa); se il plugin ignora le variabili, un namespace con `ip`.
