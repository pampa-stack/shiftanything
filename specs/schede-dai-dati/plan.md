# Piano: schede dai dati (#81)

Tabella «pezzo → repo che lo fa già»: in `spec.md`. Nostro codice nuovo = colla.

## Pezzi

**A. `crates/core/src/shift_catalog.rs`** (puro, wasm-safe)
- `verify` legge anche `format` 2: stessa busta, stessi tetti, stesse regole di `sequence` e
  `counts`; in più `cards` (≤ 2.000, valori JSON) e `card_count`. Un file di formato 1 non porta
  schede; un file di formato 2 non vale come v1 (nome del file fisso e controllo del formato).
- `Catalog` guadagna `cards: Vec<serde_json::Value>`. `Catalog::bundled` resta con `cards` vuote.
- Nuove costanti: `ASSET_URL_V2`, `MAX_CARDS`.
- `CatalogInfo` guadagna `cards: CardsInfo { new, changed, discarded: Vec<Discard> (≤ 20), discarded_total, applied }`.

**B. `crates/core/src/shift_cards.rs`** (nuovo, puro)
- `EDITABLE`: l'elenco scritto dei campi modificabili; `CARD_KEYS`: i campi della scheda.
- `merge(embedded: &[Value], remote: Vec<Value>) -> Merged { cards, new, changed, discarded }`.
  Scheda incorporata: tutto fuori da `EDITABLE` deve essere uguale (come JSON); i campi
  modificabili passano per le regole di testo e di link, con la guardia sulle date. Scheda nuova:
  tutti i campi obbligatori, deserializzata come `App`, regole di forma, testo, link, valori di
  `category/level/delivery` già esistenti, nome e repo non doppi, nessuna parentela con le ricette.
- `link_ok`, `text_ok`: in `core`, usate anche dallo script nei test incrociati.
- Funzione pura, nessun globale: si prova con insiemi piccoli.

**C. `crates/core/src/curated.rs`**
- `bundled() -> &'static [App]` (solo l'incorporato), `apps()` = incorporato + fusione installata,
  `install_remote(Vec<Value>) -> bool` (`OnceLock`; falso se `apps()` è già stata letta),
  `snapshot_values() -> Vec<Value>` (incorporato con le schede della fusione al posto/in fondo).
- `App.remote: bool` (`#[serde(skip)]`, vero per le schede nuove). `automation::Request::validate`
  e `flathub::approved_catalog_identity` rifiutano una scheda `remote` (cintura e bretelle: una
  scheda nuova non ha già un id con ricetta).

**D. `crates/native/src/shift_catalog.rs`**
- `Format { V1, V2 }`: URL, nome della copia salvata, `verify` giusto. L'app usa `V2`.
- Il download gira con un tetto di 20 s nel suo thread; l'attesa dell'avvio resta 3 s. Se il
  risultato arriva dopo l'attesa, il thread lo verifica e lo salva per l'avvio dopo (stesse
  regole: `sequence` che non torna indietro, riscrittura atomica).

**E. App Tauri**
- `catalog_list.rs`: dopo la scelta, `shift_cards::merge`, `curated::install_remote`, JSON delle
  schede per la pagina. `has_recipe` usa `curated::bundled()` (una scheda nuova non ha ricette).
- `main.rs`: `.initialization_script("window.__shiftCards=…")` e `catalog_snapshot` con
  `curated::snapshot_values()`.
- `frontend/cards.js` (nuovo, sincrono, prima di `catalog.js`): `h` (template con escape),
  `renderCell`, `renderRow`, `renderDetail` per `it` e `en`; inserisce o sostituisce nelle tre
  viste; aggiunge l'opzione del filtro «autore» se manca; passa dalle funzioni di `numbers.js`.
- `it.html`, `en.html`, `index.html` e `tools/export_tauri_proof.py`: una riga `<script src="cards.js">`
  prima di `catalog.js`.
- `frontend/numbers.js`: la riga dell'elenco dice schede nuove / cambiate / scartate.

**F. Script** `tools/catalogo_remoto.py`: `build` scrive anche il v2 e aggiorna il blocco `v2` di
`catalog-edition.json`; `sign` e `verify` valgono per entrambi; `check` controlla le schede.
Fixture firmate dallo script con una chiave di prova per i test incrociati Rust/Python.

**G. Documenti**: `docs/catalogo-remoto.md` (elenco dei campi, v2, procedura di pubblicazione).

## Rischi che conosco (da far rompere alla critica)

1. Il v2 può sostituire testi e dati numerici delle schede esistenti: ingannevole, non pericoloso
   per l'installazione. Mitigazioni: elenco corto dei campi, tetti, caratteri vietati, date.
2. `website` libero nelle schede nuove: un clic porta a un sito scelto da chi firma.
3. `OnceLock` di `apps()`: un uso prima dell'installazione perde le schede nuove (non l'avvio).
4. Il disegno nelle pagine duplica la logica del generatore Doop (che non sta su questa macchina):
   il test sulle 591 schede è l'unica rete di sicurezza, e va rilanciato a ogni rigenerazione.
5. 1 MB a ogni avvio dentro 3 secondi: sotto circa 2,7 Mbit/s il file non arriva in tempo (si usa
   la copia salvata o l'incorporato); il salvataggio in ritardo lo recupera all'avvio dopo.
6. `sequence` del v2 e file dell'edizione: ci sono due righe di edizione (v1 e v2) e bisogna
   committare l'edizione prima di firmare (lo script lo ricorda; non lo può verificare).
7. Schede nuove senza dati di SH*FTER/Kit: compaiono nell'elenco ma con confronti vuoti.

## Compiti (ognuno col suo test prima)

1. Spec, piano, critica (questa cartella). Critica di Claude nuova, sola lettura, con occhio di
   sicurezza, incollata nella PR.
2. `shift_cards.rs` + test (criteri 2-5).
3. `shift_catalog.rs` v2 (core) + test (6-8).
4. `curated.rs` insieme unico + test (1, 10).
5. native: formato, salvataggio in ritardo + test (8, 9).
6. Script + fixture + test Python e Rust incrociati (6, 7, 11).
7. `cards.js` + test node contro le 591 schede (11) + test dell'escape (5).
8. App Tauri: iniezione, snapshot, riga di stato, `build.rs` ancora verde.
9. Documenti.
10. Merge della base, generatori, tutti i test (fmt, clippy -D warnings, `cargo test --no-fail-fast`
    dei crate toccati e dell'app, `cargo xtask wasm`, Python, node).
11. Prova dal vivo su Xvfb (12), catture lette.
12. Revisione ufficiale di Claude nuova, sola lettura, con occhio di sicurezza; correzioni;
    di nuovo il compito 10.
