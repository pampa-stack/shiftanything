# Piano: schede dai dati (#81), versione 2 (dopo la critica)

Tabella «pezzo → repo che lo fa già»: in `spec.md`. Nostro codice nuovo = colla.

## Pezzi

**A. `crates/core/src/shift_cards.rs`** (nuovo, puro, wasm-safe, nessun globale)
- `EDITABLE`, `CARD_KEYS`, tetti: costanti con nome.
- `link_ok(url, &Policy)`, `text_ok`, `name_key` (NFKC) e le regole di forma.
- `merge(embedded: &[Value], remote: Vec<Value>, ctx: &Context) -> Merged`, con
  `Context { today, native_ids, flathub_ids, hosted_ids, categories, levels, deliveries }` (tutto
  ciò che serve a decidere, passato dal chiamante: la funzione si prova con insiemi piccoli).
- `Merged { patches: Vec<Patch>, new: Vec<Value>, discarded: Vec<Discard> }`; `Discard { id, code, field }`.
  Un percorso modificabile cambiato produce un `Patch`; la scheda fusa per `apps()` si ricostruisce da
  `embedded + patch` (funzione `apply`), così la fusione e la pagina usano la stessa cosa.

**B. `crates/core/src/shift_catalog.rs`**
- `verify` legge anche `format` 2 (`verify_v2`): stessa busta, tetti, `sequence`, `counts`; in più
  `cards` (≤ 2.000), `card_count`, `sequence` = `AAAAMMGGnn` coerente con `date`, `date` ≤ oggi + 1.
  `Catalog.cards: Vec<Value>`. Formato 1 non porta schede; formato 2 non vale come v1.
- `ASSET_URL_V2`, nuovi `Reject`: `FutureDate`, `SequenceDateMismatch`.
- `CatalogInfo.cards: CardsInfo { new, changed, discarded: Vec<Discard> (≤ 20), discarded_total, applied }`.
- La baseline v2 incorporata: `sequence` del blocco `v2` di `catalog-edition.json`; le schede si
  applicano solo se la `sequence` del file è maggiore.

**C. `crates/core/src/curated.rs`**
- `bundled()` (solo incorporato), `apps()` (incorporato + fusione installata), `install_remote(…) -> bool`
  (`OnceLock`; falso se `apps()` è già stata letta), `snapshot_values()` (valori JSON con le patch e le
  schede nuove, queste con `"remote": true`).
- `automation::Request::validate` e `flathub::approved_catalog_identity` leggono solo `bundled()`;
  `App.remote` (`#[serde(skip)]`) come seconda cintura.
- Un solo test su `install_remote`, in un binario a parte (`apps/…/tests/it`).

**D. `crates/native`**
- `shift_catalog`: `Format { V1, V2 }` (URL, nome della copia salvata); l'app usa `V2`; download in
  ritardo (20 s nel thread, attesa 3 s) che verifica e salva per l'avvio dopo; `Http` invariato.
- `favorites` vive nell'app Tauri: vedi E.

**E. App Tauri**
- `catalog_list.rs`: dopo la scelta, `merge` con il `Context` vero, `install_remote`, JSON per la pagina
  (nuove complete + patch); `has_recipe` su `bundled()`.
- `main.rs`: `initialization_script("window.__shiftCards=…")`; `catalog_snapshot` e `local_api` con
  `snapshot_values()`.
- `favorites.rs`: tiene gli id validi sconosciuti, tetto 64 KiB.
- `frontend/cards.js` (sincrono, prima di `catalog.js`): `drawNew` (tre viste, `el()`), `patchOld`
  (testo, alternative, stelle, uscita, `data-search`), `try` per scheda, `window.__shiftCardsDrawn`.
  `native.js`: confronto degli id che tiene conto di `__shiftCardsDrawn`; per le schede `remote`
  `projectGuide`/`manualDownload` non usano `website`; segno «Aggiunta online». `numbers.js`: la riga dice
  schede nuove / cambiate / scartate.
- `it.html`, `en.html`, `index.html`, `tools/export_tauri_proof.py`: una riga `<script src="cards.js">`.
- Il filtro «autore» riceve la voce nuova se manca.

**F. Script** `tools/catalogo_remoto.py`: v2 (`build`, `sign`, `verify`, `check`, `check --release`),
chiavi doppie rifiutate, `object_pairs_hook`. `tools/catalogo_prova_locale.py`: file di prova v2
(scheda nuova, cambiata, scartata, ostile). Fixture firmata dallo script con una chiave di prova per
il test incrociato Rust/Python.

**G. Documenti**: `docs/catalogo-remoto.md` (elenco dei campi, tetti, v2, `sequence`, procedura),
`docs/catalogo-remoto.md` (v2 prima dell'uscita, `check --release`).

## Rischi che conosco

1. Testi ingannevoli e `website` di una scheda nuova con chiave rubata: ridotti (link secondario,
   segno «aggiunta online», solo caratteri latini, tetti) ma non azzerati. Scritto nella spec.
2. `OnceLock` di `apps()`: un uso prima dell'installazione perde le schede nuove (non l'avvio).
3. Le pagine scritte restano di Doop: `patchOld` dipende dalla loro forma (selettori). Se una
   rigenerazione li cambia, `patchOld` non trova il nodo e salta senza rompere (ogni campo in un
   suo `try`); un test node controlla ogni selettore su `it.html` e `en.html`.
4. 1 MB a ogni avvio dentro 3 secondi: il salvataggio in ritardo lo recupera all'avvio dopo.
5. Windows e macOS non provati (stesso codice, prova dal vivo solo su Linux).
6. I test node non girano in CI: lo dichiaro nella PR.

## Compiti (ognuno col suo test prima)

1. Spec, piano, critica (fatti). Critica nella PR (fatto).
2. `shift_cards.rs` + test (criteri 2-5).
3. `shift_catalog.rs` v2 + test (7, 8).
4. `curated.rs`, `validate`/`approved_catalog_identity` su `bundled()` + test (1, 5).
5. native: formato, download in ritardo + test (8, 10).
6. Script + fixture + test Python e Rust incrociati (7, 8, 9).
7. `cards.js` + test node con una pagina vera (`it.html`) e prova nel motore (3, 6, 11).
8. App Tauri: iniezione, snapshot, `local_api`, preferiti, riga di stato.
9. Documenti.
10. Merge della base, tutti i generatori, tutti i test (fmt, clippy -D warnings, `cargo test --no-fail-fast`
    dei crate toccati e dell'app, `cargo xtask wasm`, Python, node).
11. Prova dal vivo su Xvfb (13), catture lette.
12. Revisione ufficiale di Claude nuova, sola lettura, con occhio di sicurezza, incollata nella PR;
    correzioni; di nuovo il compito 10.
