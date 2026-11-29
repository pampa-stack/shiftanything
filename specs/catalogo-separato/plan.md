# Piano: catalogo separato (#10)

## Pezzo → repo che lo fa già

| Pezzo | Chi lo fa già | Stelle · ultimo commit · licenza | Dove è già |
|---|---|---|---|
| Firma e verifica Ed25519 | `check_signature` in `crates/core/src/hosted_catalog.rs` (usa `ed25519-dalek`, dalek-cryptography/curve25519-dalek) | 1.218 · 29 nov 2026 · BSD-3-Clause | già in `crates/core/Cargo.toml` |
| Cache su file, scrittura atomica | `paths::write_atomic` in `crates/native` | codice nostro già testato | `crates/native/src/paths.rs` |
| Download con tetto e senza reindirizzamenti liberi | `Http::get_bytes_with`, `github_release_cdn` in `crates/native/src/http.rs` (usa `ureq`, algesten/ureq) | 2.238 · 24 nov 2026 · Apache-2.0 | già in `crates/native` |
| Chiave pubblica in PEM, firma base64 | formato di `hosted_catalog.rs` | — | stesso formato |
| Firma nello script | `cryptography` (pyca/cryptography) | 7.865 · 28 nov 2026 · Apache-2.0/BSD | già installata su VPS1 e sul Pro (da verificare sul Pro) |

Nostro codice nuovo = solo colla: formato del file, regola «niente ritorno indietro», regola
«identità bloccata», collegamento ai dati dell'app, riga di stato. Nessuna repo nuova.

## Pezzi (versione 2, dopo la critica)

**A. `crates/core/src/shift_catalog.rs`** (puro, wasm-safe, senza rete)
- Costanti: nome file, URL, tetti, `PUBLIC_KEY_PEM` (`include_str!`).
- `verify(file, key, baseline) -> Result<Catalog, Reject>`: ordine fisso: tetto → separa riga firma /
  corpo → `check_signature` (da `hosted_catalog.rs`) → UTF-8 e JSON tipizzato → `format` →
  `sequence` contro la baseline (e hash se uguale) → `date` con `jiff` → tetti e id validi →
  `counts` ricalcolati.
- `Catalog { sequence, date, verified, body_sha256 }`, `Baseline { sequence, body_sha256 }`.
- `Reject`: enum serializzabile (codice breve per l'interfaccia).
- `usable(known)`: tiene solo gli id con ricetta compilata e conta gli scartati.
- `CatalogInfo { source, sequence, date, platform_count, needs_update, age_days, reason }`.

**B. `crates/native`**
- `Http::get_release_asset(url, prefix, max, budget)`: prefisso fisso, un solo salto verso il CDN delle
  release GitHub, tempo globale = budget, tetto.
- `shift_catalog::load_at_startup(...)`: cache riverificata + download in un thread con
  `recv_timeout`; sceglie il più nuovo valido; scrive la cache atomica (stesso formato del file).
  Il download è una funzione passata dal chiamante, così i test non usano la rete.

**C. App Tauri**
- `main`: chiama `load_at_startup` prima di `NativeState::new`, salva l'esito in un `OnceLock`.
- `session.rs`: `verified_installs()` usa l'esito; `Snapshot` guadagna `catalog: CatalogInfo`.
- `frontend/native.js`: riga di stato it/en. Feature `catalog-test-endpoint` solo per le prove
  (vietata in release con `compile_error!`).
- `catalog-edition.json`: sequence, date, `file_sha256` dell'edizione incorporata; test: coincide
  con i conteggi di `verified-platforms.json`.

**D. Script** `tools/catalogo_remoto.py` (+ test): `build`, `check`, `sign`, `verify`.

**E. Documenti**: `docs/catalogo-remoto.md`.

## Rischi che conosco (da far rompere alla critica)

1. La firma non dà freschezza: un file vecchio ma firmato, servito a chi non ha cache e ha
   `sequence` incorporata più bassa, passa. Mitigazione: baseline incorporata, nessuna scadenza.
2. Una chiave compromessa può scegliere quali app mostrare verificate (non cambia cosa si installa:
   ricette, checksum e firme del produttore restano nell'app). Rotazione = nuova uscita.
3. Blocco fino a 3 s all'avvio con rete nera; in cambio un solo stato per tutto il processo.
4. `curated::apps()` ha molti usi con `unwrap()` sugli id: per questo l'insieme degli id è fisso.
5. Le schede non sono nel file (critica punti 2-5): il file non può cambiare link né identità.

## Compiti

1. Script + test (criterio 10): fatto.
2. core: modulo + test (criteri 1-7, 11).
3. native: Http + `load_at_startup` + test (8, 9, 7).
4. Tauri: collegamento + riga di stato + edizione incorporata + feature di prova (12, 13).
5. Documenti e verifica (fmt, clippy -D warnings, test `--no-fail-fast`, `cargo xtask wasm`).
6. Prova dal vivo (Linux, Xvfb) con la feature di prova; catture lette.
