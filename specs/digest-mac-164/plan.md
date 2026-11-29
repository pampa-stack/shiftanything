# Piano #164

## Pezzo → repo che lo fa già

| Pezzo | Dove è già | Cosa si fa qui |
|---|---|---|
| Scelta del DMG solo con ricevuta (nome+dimensione+digest) | `mac_receipt_repo`, `reviewed_mac_receipt_asset`, `receipted_package` (`release.rs`, `platform.rs`) per GridCraft e le app di #123 | si riusa: due voci in `mac_receipt_repo` (`handy`, `drawio`), nessuna funzione nuova |
| Ricevute di Handy e draw.io | `reviewed_assets` (`release.rs`) | già presenti, non si toccano |
| Ripiego sull'ultima release con pacchetto (#105) | `reviewed_recipe_on` (Mac) legge `mac_receipt_repo` | arriva da sé |
| Guardia di catalogo | `mac_receipts::EXEMPT` e il test che lo legge | si tolgono le due voci |
| `SHA256SUMS.txt` | `Release::sums_asset`, `apply_sums` | non si usa: i due repository non lo pubblicano |
| Ciclo Mac | Air a solo testo | non qui |

## Passi
1. Test rosso (`platform.rs`).
2. `mac_receipt_repo`: `handy`, `drawio`.
3. `EXEMPT`: via le due voci. Fixture di `curated.rs` con la dimensione.
4. Documenti: `install-sources.md`, `perimetro.md`, README di #123.
5. Controlli: fmt, clippy, test di `core` (e dei crate che nominano le due app), `cargo xtask wasm` (tocca `core`), generatori del catalogo.
