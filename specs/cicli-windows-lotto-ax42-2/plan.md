# Piano: Windows x64 da 73 a 88 (secondo lotto AX42)

Spec: `spec.md` in questa cartella. Tabella «pezzo → repo che lo fa già»: nella spec.

## Pezzi

| File | Cosa |
|---|---|
| `docs/verification/cicli-windows-lotto-ax42-2/strumenti/` | Copia degli strumenti di #145 con `apps-ax42.json` delle 15 app nuove; `make-jobs.py` genera `jobs/<app>-a\|b\|c.ps1` |
| `docs/verification/cicli-windows-lotto-ax42-2/<app>/` | `cycle.log`, `shot.log`, `open-old.png`, `open-new.png`; i giri falliti restano come log col motivo |
| `docs/verification/cicli-windows-lotto-ax42-2/{hashes-computed.tsv,github-digests.tsv,probes.md,README.md}` | Hash misurati sull'AX42 contro i digest di GitHub, esito delle 22 sonde, tabella dei risultati, limiti |
| `crates/core/src/curated.rs` | Una `CraftApp` per app e voce in `COMMUNITY_RECIPES` |
| `crates/core/curated.json` | Una scheda per app: licenza letta, testi nostri, categoria che c'è già |
| `crates/core/src/release.rs` | `windows_msi_recipe` (nome registrato, editore, cartella, eseguibile, quarto numero) e `reviewed_assets` (due MSI per app) |
| `crates/core/src/platform.rs` | Le app nuove non sono verificate fuori da Windows x64; i due test di #145 le coprono |
| `apps/shiftanything-tauri-proof/{verified-platforms.json,catalog-edition.json,frontend/*.html}` | 88 voci `windows.x64`; edizione rigenerata con `catalogo_remoto.py build` dopo l'unione col ramo base; pagine con `export_tauri_proof.py <design> --catalog-only` |
| `tools/tests/test_schede_dai_dati.py` | Il numero di schede delle pagine (603 → 618) |

## Ordine

1. Scansione delle 44 candidate «valida, non provata»: criteri sui dati (stelle, push, licenza, release), sonda nella VM dell'MSI nuovo, hash dei due MSI sull'AX42 contro i digest di GitHub.
2. Un albero di compilazione a parte con le 15 ricette; compilazione nella VM (Release, `x86_64-pc-windows-msvc`) con clippy di `core` e dell'esempio.
3. Cicli a gruppi di 5, nell'ordine di rischio crescente; ogni app chiusa: scheda e ricetta nel ramo, log e due catture lette, commit, push. Rapporto a MAIN ogni 5.
4. Unione col ramo base, edizione, pagine, 88 voci, test, controlli.
5. Revisione di Claude a contesto pulito (GLM senza quota), PR con base `f/pro-371-next-verification`.
6. Pulizia: `cargo clean`, file e dati nella VM (`C:\sq\wax`, `%APPDATA%\ShiftQaAx42`); resta `C:\sq\target`.

## Prove

- `cargo fmt --all --check`, `cargo clippy -p artcraft-launcher-core -p artcraft-launcher-native --all-targets -- -D warnings`, `cargo test -p artcraft-launcher-core -p artcraft-launcher-native --no-fail-fast`; `cargo xtask wasm` (tocca `core`); `python3 tools/catalogo_remoto.py check`, `python3 tools/funzioni_catalogo.py verifica`, `python3 -m unittest discover -s tools/tests`, test node delle pagine.
- Nella VM: `cargo build --release -p artcraft-launcher-native --example verify_windows_msi` e clippy sul codice del lotto (le ricette sono nel motore che il ciclo prova).
- Prima di ogni push: `git merge-base --is-ancestor 5985503dd6012ce5c09af3492381c9230fde0f5c HEAD` deve fallire.

## Ritorno indietro

`git revert` della PR: toglie ricette, ricevute, schede e le 15 voci; le app già installate restano dove sono.
