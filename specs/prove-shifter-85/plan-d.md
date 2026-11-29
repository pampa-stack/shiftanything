# Piano (d)

Pezzo → chi lo fa già: nessuna libreria nuova; la formula sta in `crates/core/src/shifter.rs` (`score_evidence`, `sort_scores`) e nella copia `tools/shifter.py` (`_score_apps`); egui `crates/ui-egui/src/shifter.rs` (2 tabelle), Tauri `apps/shiftanything-tauri-proof/frontend/shifter.js` (Rust fa il conto), MCP `tools/mcp_catalogo.py` (usa `sh.compare`).

1. Test rossi in `core` (fixture) e in `tools/tests` (Python). 2. `score_evidence` e `_score_apps`; ordine con spareggio. 3. `default_selection` torna alla base + Python + doc. 4. egui: `{coverage}% · {supported}/{c}` + `Da verificare: {n}`; stringa in 15 cataloghi. 5. Tauri JS (`Da verificare` / `To verify`). 6. `verify_mcp.py`, `verify_shifter.py`, test Tauri `shifter.rs`, test egui adattati con il motivo. 7. `prove_coppie.py conta`: il «prima» usa formula e regola della base, il «dopo» la (d); rigenera `coperture-cambiate.md`. 8. Prova dal vivo Xvfb. 9. Revisione, PR.
Ritorno indietro: un solo commit per la (d); `git revert`.
Rischio: la (d) può far salire app con una sola funzione provata; lo spareggio e «Da verificare» lo mostrano.
