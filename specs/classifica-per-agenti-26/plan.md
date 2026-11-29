# Piano: la classifica dei Kit leggibile dagli agenti (#26)

Pezzo → repo che lo fa già: nessuna, è colla sui nostri dati. Si riusano `shifter::Dataset::confirmed_alternatives`,
`kits::data()`, il server `tools/mcp_catalogo.py` (FastMCP, `mcp==1.30.0`), il modello `shifter_contract`
(Rust esporta, Python verifica), l'harness `egui_kittest` già nei test.

## Passi

1. Core `crates/core/src/classifica.rs`: `report()` costruisce `Report { checked_on, kits_checked_on, confirmed, surveys }`
   da `confirmed_alternatives` e da `kits::data().rankings`; ogni riga ha `position` (1, 2, …).
   La voce del sondaggio porta anche il profilo da confrontare (campo `compare` o nome/alias del prodotto,
   via `profile_named`): è la regola che oggi sta in `ui-egui/src/kits.rs::shifter_profile`.
2. Esempio `crates/core/examples/classifica.rs` stampa il rapporto; `crates/core/classifica.json` è il suo output.
   Test del core: il file è uguale al rapporto calcolato (fallisce con il comando per rigenerarlo).
3. Finestra: `kits.rs` disegna la scheda e i sondaggi da `classifica::report()`; spariscono `confirmed_rows`
   e `shifter_profile`.
4. Tool `kit_rankings(ranking)` (nessuna formattazione: testi `{it, en}` e numeri del file) in `tools/mcp_catalogo.py`, legge `classifica.json`
   (stesso controllo di `shifter.json`: il file deve stare dentro `--automation-read-root`; ogni rigo dice `kind`: `computed` o `published`).
   `ranking` = `confirmed` (predefinito) o l'id di un sondaggio; l'errore elenca gli id validi.
5. `classifica.json` viaggia con gli altri file: `native/src/automation.rs` (`configuration_in`) e
   `tools/verify_tauri_mcp.py`.
6. Test: core (file = calcolo; nomi e alias dei profili unici); finestra alta quanto tutte le righe (nomi accessibili sullo schermo = file, stesso ordine, stesso numero di righe);
   `tools/verify_mcp.py` (chiamata stdio vera = file, set di tool aggiornato).
7. Docs: `docs/mcp.md`.

## Rischi e ritorno indietro

Nessun dato utente. La PR #78 (chiave API) tocca `automation.rs` e `docs/`: possibile conflitto di testo, non di logica.
Ritorno indietro: `git revert` della PR.

## Soglie per l'online

fmt, clippy `-D warnings`, test dei crate toccati, `cargo xtask wasm`, `tools/tests`, `verify_mcp.py` verdi;
revisione Claude in sessione nuova senza problemi gravi; il merge è di Pampa dopo v0.22.0.
