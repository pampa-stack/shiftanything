# Marchio ufficiale Promptica nei piè di pagina (egui + Tauri) e nel DMG

9 dic 2026, Linux. Il marchio ufficiale del 9 dicembre 2026 (P serif nera attraversata
dalla volpe a inchiostro) sostituisce il `promptica.png` dalla tela Doop (`/a/zdpS6LRqTI.png`,
ritirato). Sorgente: `pampa-stack/promptica-prototipo`, ramo `f/logo-ufficiale`, commit
`8ad64e6bc6c2715041b443b7bbf400412276da29`, scaricato con `gh api` (blob API per i file
oltre 1 MB) in una cartella di staging (non nel repo); regole di fedeltà in `brand/README.md`
e `brand/FEDELTA.md` (la versione scura è l'invertita della chiara; il PNG ad alta risoluzione
resta canonico per l'inchiostro). Nel repo stanno solo le misure servite, ridotte dai canonici
2048 px a 64 px con Pillow LANCZOS (`assets/shiftanything/promptica{,-scuro}.png`, specchiati in
`apps/shiftanything-tauri-proof/frontend/brand/`).

Gli SHA-256 pieni di sorgenti e servite stanno in `media-provenance.json` e in `ATTRIBUTION.md`,
ricalcolati con `sha256sum` sui file scaricati il 9 dic (#516 revisione).

| Caso | Piè di pagina (letto) |
|---|---|
| egui, aspetto scuro ([ritaglio](egui-footer-dark.png)) | marchio a inchiostro bianco, «Powered by Promptica» leggibile |
| egui, aspetto chiaro ([ritaglio](egui-footer-light.png)) | marchio a inchiostro nero, «Powered by Promptica» leggibile |
| Tauri `it.html`, solo scuro ([ritaglio](tauri-footer-dark.png)) | marchio a inchiostro bianco su fondo scuro, P con volpe riconoscibile |

Metodo (secondo giro, scala 3): snapshot `egui_kittest` resi a `pixels_per_point` 3 e screenshot
Chromium headless a `deviceScaleFactor` 3, poi solo ritaglio del blocco piè di pagina, nessun
ridimensionamento. File: egui 1900x210, Tauri 1900x140.

Misura: a 14 px l'inchiostro (51x44 nel PNG da 64) resta una macchia anche a scala 3, la volpe
non si distingue. Il piè di pagina Tauri passa quindi a 18 px con il token di misura esistente
(`.footer-mark{width:var(--space-4);height:var(--space-4)}`, `--space-4: 18px`; attributi img
18x18 inchiodati in `tools/export_tauri_proof.py` così la rigenerazione li mantiene). L'egui era
già a 18 logici (`icon = 18.0` in `crates/ui-egui/src/views.rs`).

Proporzioni: il PNG servito è quadrato (64x64); i riquadri resi sono quadrati (54x54 device a
scala 3) con `object-fit: contain` / `fit_to_exact_size`, e l'inchiostro misurato (Tauri 45x38,
egui 39x36 al cuore) segue le proporzioni del disegno (51x44): nessuno schiacciamento.

La scelta chiaro/scuro segue il token di aspetto esistente (`t.dark` in
`crates/ui-egui/src/views.rs`); il piè di pagina Tauri è solo scuro per costruzione, quindi
inchioda l'inchiostro scuro (`brand/promptica-scuro.png`), e lo sfondo DMG è blu scuro
(`packaging/macos/dmg/generate.py`). Niente colori scritti a mano, niente SVG: la
sorgente canonica sono i PNG. `media-provenance.json` registra le catture e gli SHA-256
delle quattro sorgenti scaricate.

## Cosa non è provato qui

- **Il DMG**: lo script del layout è solo ritoccato nel percorso del file (stesso
  ridimensionamento LANCZOS a 28 px); nessun DMG generato né aperto in questa prova.
- **Il piè di pagina Tauri chiaro**: non esiste, l'interfaccia di prova è solo scura
  (nessun selettore di aspetto in `design.css`).
- **macOS**: nessuna cattura di un Mac nel repo (`tools/controllo_catture.py`); la finestra
  egui dal vivo non è stata aperta, solo gli snapshot `egui_kittest` delle prove esistenti.
- **Il tondo #109**: rinviato, come chiesto (qui solo il marchio ufficiale rettangolare).
