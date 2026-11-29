# Piano: Windows x64 da 58 a 73 (lotto AX42)

Spec: `spec.md` in questa cartella.

## Pezzi

| File | Cosa |
|---|---|
| `docs/verification/cicli-windows-lotto-ax42/strumenti/` | Passi del ciclo nella VM: `common-ax42.ps1` (installa, apri, cattura, aggiorna, rimuovi, controllo), un job per app e per fase (`jobs/<app>-a|b|c.ps1`), `probe-ax42.ps1` (misura il MSI, legge come si registra, installa e toglie), `qmpshot-ax42.py` (cattura della sola finestra), `cycle-ax42.sh` (giro sull'AX42), `build-ax42.cmd`. Ripresi da #103 con i nomi dei dati di questo lotto (`ShiftQaAx42`, `C:\sq\wax`) |
| `docs/verification/cicli-windows-lotto-ax42/<app>/` | `cycle.log`, `open-old.png`, `open-new.png` per app; i giri falliti restano come log con il motivo |
| `docs/verification/cicli-windows-lotto-ax42/{candidate-176.tsv,scan-msi.py,hashes-computed.tsv,github-digests.tsv}` | Le 176 candidate fuori dal catalogo con il motivo di scarto, lo script di scansione, hash misurati sull'AX42 e digest di GitHub per ogni MSI |
| `crates/core/src/curated.rs` | Una `CraftApp` per ogni app che non ne ha (Logseq e Mumble, poi le schede nuove) e voce in `COMMUNITY_RECIPES` |
| `crates/core/curated.json` | Una scheda per ogni app nuova: licenza letta, testi nostri, categoria che c'è già, dati dalla repo ufficiale |
| `crates/core/src/release.rs` | `windows_msi_recipe` (nome registrato, editore, eseguibile, quarto numero) e `reviewed_assets` (nome, byte, SHA-256 dei due MSI) per le sole app passate; regola del tag solo se non è `vX.Y.Z` |
| `crates/core/src/platform.rs` | Le app nuove non sono verificate fuori da Windows x64 (come le 4 della #126); `windows_x64_selects_only_reviewed_msi_receipts` copre le nuove |
| `crates/ui-egui/src/i18n/*.tsv` | Le righe delle stringhe nuove nei cataloghi `complete_menus`, se un test le chiede |
| `apps/shiftanything-tauri-proof/{verified-platforms.json,catalog-edition.json}` | 73 voci `windows.x64`; edizione 4 (`tools/catalogo_remoto.py build`) |
| `apps/shiftanything-tauri-proof/frontend/{it,en,index}.html` | `export_tauri_proof.py <design> --catalog-only` per le schede nuove; i test che contano 591 schede passano al numero nuovo |
| `docs/verification/cicli-windows-lotto-ax42/README.md` | Come nei cicli verso 50 e nella #103: tabella, limiti, app provate e non verificate |

## Ordine

1. Sonde nella VM (`probe-ax42.ps1`) sui MSI candidati: come si registrano, dove si installano, se si aprono. Scarto di quelli che non vanno.
2. Ricette e ricevute per le prime app (Logseq, Mumble, Headlamp), compilazione dell'esempio nella VM, cicli, catture lette, rapporto.
3. Schede nuove a gruppi di 5: scheda e ricetta, ciclo, catture, rapporto a MAIN dopo ogni 5 chiuse.
4. Pagine, edizione, 73 voci, test, controlli, revisione con Claude in sessione nuova in sola lettura, PR.

## Prove

- `cargo fmt --all --check`, `cargo clippy -p artcraft-launcher-core -p artcraft-launcher-native --all-targets -- -D warnings`, `cargo test -p artcraft-launcher-core -p artcraft-launcher-native --no-fail-fast`; `cargo xtask wasm` (tocca `core`); `python3 tools/catalogo_remoto.py check`, `python3 tools/funzioni_catalogo.py verifica`, `python3 -m unittest discover -s tools/tests`; test node delle pagine.
- Nella VM: `cargo build --release -p artcraft-launcher-native --example verify_windows_msi` sul codice del ramo (le ricette sono nel motore che il ciclo prova).

## Ritorno indietro

`git revert` della PR: toglie ricette, ricevute, schede e le 15 voci; le app già installate restano dove sono.
