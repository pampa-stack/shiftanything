# Piano: Windows x64 da 88 a 98 (terzo lotto AX42)

Spec: `spec.md` in questa cartella. Tabella «pezzo → repo che lo
fa già»: nella spec. Stato e precedenza VM: `rapporti/windows-lotto-3.md`
nel worktree (non committato).

## Pezzi

| File | Cosa |
|---|---|
| `docs/verification/cicli-windows-lotto-ax42-3/strumenti/` | Copia degli strumenti del lotto 2 con `apps-ax42.json` del lotto 3; `make-jobs.py` genera `jobs/<app>-a\|b\|c.ps1` (solo dopo le sonde: niente campi `PENDING-PROBE` nei job) |
| `docs/verification/cicli-windows-lotto-ax42-3/<app>/` | `cycle.log`, `shot.log`, `open-old.png`, `open-new.png`; i giri falliti restano come log col motivo |
| `docs/verification/cicli-windows-lotto-ax42-3/{candidate-fase1.tsv,hashes-computed.tsv,github-digests.tsv,sonde/,ricette-bozza.md,schede-bozza.md,pulizia-elenco.md,README.md}` | Candidate e motivi, hash misurati sull'AX42 contro i digest di GitHub, sonde, bozze, elenco di pulizia scritto prima, tabella dei risultati e limiti |
| `crates/core/src/curated.rs` | Una `CraftApp` per app nuova e voce in `COMMUNITY_RECIPES` (solo app nuove, nel commit del ciclo) |
| `crates/core/curated.json` | Una scheda per app nuova: licenza letta, testi nostri, categoria che c'è già |
| `crates/core/src/release.rs` | `windows_msi_recipe` e `reviewed_assets` (due MSI per app), nel commit del ciclo |
| `crates/core/src/platform.rs` | Le app nuove solo su Windows x64; i due test dei lotti precedenti le coprono (voci negli elenchi del test) |
| `apps/shiftanything-tauri-proof/verified-platforms.json` | 98 voci `windows.x64` (solo cicli passati); edizione con `catalogo_remoto.py build` dopo l'unione col ramo base (firma della regia) |

## Ordine

1. **Fuori dalla VM (mentre vale la precedenza 0.23)**: fase 1
   chiusa a 10 scelte + 2 riserve; pacchetti sull'host con hash
   uguali ai digest; bozze di schede, ricette e `apps-ax42.json`;
   JSON delle release (`releases/tags/<tag>`) pronti da portare
   in VM con `sync-guest.sh`. Fatto per Sniffnet (anche sondata),
   GitHub Desktop e Wealthfolio; restano i controlli release
   delle riserve al rinnovo del budget API.
2. **A «VM libera»**: sonde delle scelte non sondate
   (`probe-ax42.ps1 -Install`); chi installa per utente o lascia
   voci esce con motivo e subentra una riserva sondata.
3. Ricette e schede in un albero a parte; build nella VM
   (`build-ax42.cmd`: `verify_windows_msi` Release
   `x86_64-pc-windows-msvc`, clippy di core e dell'esempio).
4. Cicli a gruppi, ordine di rischio crescente; ogni app chiusa:
   scheda+ricetta+ricevute+voce nello stesso commit, log e due
   catture **lette una a una**, `verdetto.py`, push (prima:
   anti-antenato `5985503d…` deve fallire). Rapporto a MAIN ogni 5.
5. Unione col ramo base `f/pro-371-next-verification`, edizione
   `catalogo_remoto.py build` + `check`, `funzioni_catalogo.py
   verifica`, pagine solo se toccate (`export_tauri_proof` chiede
   l'ambiente di design: su questo host `/mnt/dati/lavori/…` non
   c'è — segnalato in rapporto), test completi.
6. Revisione in sola lettura di un modello di altra famiglia
   (Claude a contesto pulito se nessun altro ha quota), commento
   sulla PR; PR unica con base `f/pro-371-next-verification`
   (`gh` ha il token invalido su questo host: se resta invalido,
   testo in `pr-da-aprire/windows.md` e revisione in
   `pr-da-aprire/windows-revisione.md`).
7. Pulizia da `pulizia-elenco.md`: `cargo clean`, pacchetti e
   sonde host, dati del lotto in VM; dichiarazione di cosa resta.

## Prove

- Host: `cargo fmt --all --check`, `cargo clippy -p
  artcraft-launcher-core -p artcraft-launcher-native
  --all-targets -- -D warnings`, `cargo test -p
  artcraft-launcher-core -p artcraft-launcher-native
  --no-fail-fast`, `cargo xtask wasm` (si tocca `core`),
  `python3 tools/catalogo_remoto.py check`,
  `python3 tools/funzioni_catalogo.py verifica`, test tools
  Python (jsonschema solo da wheel PyPI con sha256 verificato in
  cartella ignorata via `PYTHONPATH`) e node delle pagine se
  toccate. Rust con `CARGO_TARGET_DIR` nel worktree e
  `CARGO_BUILD_JOBS=3`.
- VM (a «VM libera»): build e clippy di `verify_windows_msi`;
  `verdetto.py` 10 su 10; catture lette prima del commit.

## Ritorno indietro

`git revert` della PR: toglie ricette, ricevute, schede e le 10
voci; le app già installate restano dove sono.
