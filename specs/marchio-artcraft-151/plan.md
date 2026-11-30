# Piano #151
1. Ramo `f/marchio-artcraft-151` dal base 47a6e8f7 (contiene #154).
2. Strumenti in `temp/` (ignorata): resvg (`cargo install`), wheel `pillow`, `ds_store`, `mac_alias` con sha256 verificato da PyPI.
3. Test rossi prima: le 4 verifiche del controllo (lista note vuota, hash vietati, manifest, pixel). Si leggono rossi sul codice di oggi.
4. Sostituzioni: `background.svg`→`generate.py`→TIFF e DS_Store; `package.ps1`; `icons.rs`/`dialogs.rs`; nightly del launcher (Pillow) con `SOURCES.json` e `ATTRIBUTION.md`; `packaging/macos/dmg/README.md`.
5. Immagini: ogni immagine generata si apre e si legge (Read); `media-provenance.json` come da `docs/catture-immagini.md` nello stesso commit che porta le immagini; solo le immagini dei pacchetti.
6. Controlli: Python di `tools/tests`, `cargo fmt/clippy/test -p artcraft-launcher-ui-egui`, `cargo xtask wasm`, `shellcheck packaging/*.sh` se si tocca un `.sh`.
7. Domanda sulla licenza di `icon.png` e arte MSI non provata: scritte nel rapporto e nella PR.
8. Revisione GLM, commento nella PR.
Ritorno indietro: revert; i file nuovi sono immagini e un manifest.
