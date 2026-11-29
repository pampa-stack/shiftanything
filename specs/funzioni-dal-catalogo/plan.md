# Piano: SHIFTER, Trova app e Kit generati dal catalogo (#15)

Pezzo → repo che lo fa già: nessuna. È colla sui nostri dati. Si riusano `tools/shifter.py`
(normalize), `tools/agente_schema.py` (stile dei validatori), `tools/tests/` (unittest + node),
`export_tauri_proof.py` (pagine Tauri: si aggiunge solo il tag script nuovo), i test Rust esistenti.

## Passi

1. `tools/funzioni_catalogo.py` (Python 3.11, solo libreria standard). Tre comandi:
   - `migra --from-git REV`: legge i tre file a mano a quel commit e scrive `functions` su tutte le 591
     schede + `crates/core/funzioni.json`. Idempotente. Non tocca `agent` né `release` (test: gli
     altri campi restano identici byte per byte).
   - `genera`: scrive i tre file con la formattazione di oggi (indent 2, ensure_ascii False, newline finale).
   - `verifica`: esce 1 se un file generato differisce.
2. Mappa fase→funzioni (`steps[].phase`) scritta una volta in `funzioni.json` per i 60 casi con profilo a più funzioni.
3. Rust core: struct `Functions` in `curated.rs` (serde default); `Profile::confirms_in(app, &[feature])`;
   test «ogni app in ogni funzione» in un modulo nuovo che ricalcola le regole dal catalogo in Rust
   (seconda implementazione, indipendente dal Python) e confronta con i tre file.
   Il test `kits` passa da «almeno una funzione» a «funzione della fase».
4. `find-match.js` (+ tag script nelle 3 pagine e in `export_tauri_proof.py`); `discoveries.js` lo usa e
   aggiunge la ricerca per nome dopo i risultati delle domande (`search()`).
5. Test: `tools/tests/test_funzioni_catalogo.py` (idempotenza, verifica, campi intoccati),
   `tools/tests/test_find_match.mjs` (591 schede, 76 domande invariate), Rust.
6. Docs: `docs/aggiornare-catalogo-shifter.md` (come si aggiunge una app a una funzione).
7. Prima/dopo: confronto semantico dei tre file (set di coppie, evidenze, testi) → numeri in PR.
8. Catture Tauri su VPS2, prima (a 93556617) e dopo, stesse ricerche.

## Rischi e ritorno indietro

Nessuna migrazione di dati utente. Ritorno indietro: `git revert` della PR; i tre file tornano scritti a mano.
`aggiorna_release.py` continua a leggere/scrivere lo `shifter.json` generato come snapshot.

## Soglie per l'online

Test e catture verdi; revisione Claude senza problemi gravi; il merge è di Pampa.
