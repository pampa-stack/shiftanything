# Peso download #324 — la scheda mostra il file che si installa davvero

Ticket #324. La scheda di CodeNomad su Linux diceva «Dimensione download 58,8–213,7 MB»,
ma il launcher installa un file solo (`CodeNomad-Tauri-linux-x64-1.3.0.AppImage`, 213,7 MB).
Dopo #299 (fuori il server) l'intervallo copriva ancora le tre build (Electron, Rune, Tauri).

## Regola

La scelta dell'asset sta in `crates/core` e l'intervallo si calcolava dalle release in
`tools/aggiorna_release.py`: ora il calcolo riusa la stessa scelta, non la rifà (#324).

- `platform::card_variants()` deriva dalle ricevute (`linux_lot`, `linux_receipts`,
  `mac_receipts`) la variante che il launcher installa per app e sistema, con la versione
  mascherata (`CodeNomad-Tauri-linux-x64-*.AppImage`); `platform::card_exact()` elenca i file
  con ricevuta per versione.
- L'example `card_variants` li scrive in `crates/core/card-variants.json`; il watcher legge
  il file e non chiama cargo. Un test fallisce se il file scivola dalle ricevute.
- `github_release(..., app_id)` applica la stessa regola di `platform::card_asset`: prima il
  file con ricevuta presente nella release, poi la variante quando un solo asset la indossa,
  altrimenti resta l'intervallo (scelta non nota). Vale per tutte le app, non solo CodeNomad.

## Controlli

- `python3 -m unittest test_aggiorna_release` (27 test, inclusi i due nuovi con i dati v1.3.0
  del ticket): passa; il test CodeNomad fallisce senza `card-variants.json`.
- `cargo test -p artcraft-launcher-core`: 536 passati; i tre test nuovi
  (`card_weighs_the_installed_variant_not_the_interval`,
  `card_weighs_the_receipted_file`, `card_variants_file_matches_the_receipts`) falliscono
  senza la modifica (su `origin/main` non esistono le funzioni).
- `cargo clippy -p artcraft-launcher-core --locked --all-targets -- -D warnings`: pulito
  (restano solo gli avvisi preesistenti del workspace: campo `repository`, patch inutilizzate).
- `cargo fmt --all --check`: pulito. `cargo xtask wasm`: ok core e web.
- Pagine rigenerate con `export_tauri_proof.py … --catalog-only` (618 app, 460 voci AI);
  `sezioni_tauri.py` non riscrive nulla, `--check` dà `stale: []`; `catalogo_remoto.py build`
  (senza `--release`, l'edizione resta la 34) e `check`: ok. La pagina `it.html` mostra per
  CodeNomad Linux «213,7 MB» singolo, non più l'intervallo.

## Conteggi e note di lettura

`docs/verification/peso-download-324/conta_pesi.py` confronta `origin/main` con il catalogo
di lavoro: **46 schede su 618** cambiano peso, **82 righe** (app/piattaforma).

- 6 schede salgono di versione nel refresh (koharu, mailcraft, solidcraft, solomd,
  texturecraft, wordcraft): i pesi nuovi sono della nuova versione.
- 4 app restano invariate per dati mancanti (`doop`, `ganttproject`, `chainner`,
  `sonic-visualiser`: nessuna release stabile supportata) più `rescuezilla` (peso già singolo).
- `anythingllm`, `koboldcpp`, `beekeeper-studio`, `ueli` si restringono per via esatta
  (versione con ricevuta); il resto per variante, solo dove un solo file la indossa.
- Dove la scelta resta non nota l'intervallo resta (es. CodeNomad su macOS/Windows, non
  verificato lì; `opencode`, fuori dalle tabelle delle ricevute).
- Alcuni intervalli si allargano per file pubblicati a monte dopo l'ultimo refresh,
  non per la regola (che prende un sottoinsieme e non può allargare): `clash-verge-rev`
  windows con i setup `fixed_webview2`, `esearch` macOS/Windows con nuovi asset della
  stessa versione, `zeal` windows con il MSI arm64. Senza variante nota l'intervallo resta.
- Alcune schede guadagnano la piattaforma Linux/macOS assente prima (stessi file con
  ricevuta, es. `wasabi-wallet`, `blinko`, `frpc-desktop`): il refresh precedente non li
  vedeva, ora pesano il file installato.

## Tabella prima/dopo (MB come in scheda)

schede cambiate: 46 su 618
righe cambiate (app/piattaforma): 82

| App | Versione | Piattaforma | Prima (MB) | Dopo (MB) |
|---|---|---|---|---|
| anicraft v0.3.0 | v0.3.0 | linux | 23.2–36.6 | 34.0 |
| anythingllm v1.20.0 | v1.20.0 | linux | 676.3–951.1 | 951.1 |
| beekeeper-studio v6.3.5 | v6.3.5 | linux | 220.7–364.3 | 364.3 |
| blinko 1.8.9 | 1.8.9 | linux | — | 101.4 |
| blinko 1.8.9 | 1.8.9 | macos | — | 14.2 |
| blinko 1.8.9 | 1.8.9 | windows | 13.4 | 11.4–13.4 |
| cadcraft v0.21.0 | v0.21.0 | linux | 58.9–92.9 | 85.7 |
| capptivo v1.0.4 | v1.0.4 | linux | — | 169.2 |
| capptivo v1.0.4 | v1.0.4 | macos | — | 70.6–82.2 |
| capptivo v1.0.4 | v1.0.4 | windows | 82.5 | 59.8–82.5 |
| clash-verge-rev v2.5.10 | v2.5.10 | linux | 99.6–103.7 | 103.4 |
| clash-verge-rev v2.5.10 | v2.5.10 | windows | 53.8–60.0 | 53.8–250.2 |
| clypra v1.9.1 | v1.9.1 | linux | 104.6–176.6 | 176.6 |
| codenomad v1.3.0 | v1.3.0 | linux | 58.8–213.7 | 213.7 |
| craft-anything v0.7.0 | v0.7.0 | linux | 50.2–75.2 | 70.2 |
| dashbeam v0.7.3 | v0.7.3 | linux | 14.6–97.4 | 97.4 |
| deckcraft v0.20.0 | v0.20.0 | linux | 73.8–112.8 | 104.9 |
| deepchat v1.1.5 | v1.1.5 | linux | 343.5–496.3 | 496.3 |
| designcraft v0.22.0 | v0.22.0 | linux | 90.0–140.8 | 130.8 |
| effectcraft v0.26.0 | v0.26.0 | linux | 57.4–103.8 | 93.3 |
| esearch 15.8.0 | 15.8.0 | linux | 127.0–381.3 | 381.3 |
| esearch 15.8.0 | 15.8.0 | macos | 164.5–182.0 | 161.0–182.0 |
| esearch 15.8.0 | 15.8.0 | windows | 157.0–160.7 | 157.0–210.9 |
| figcraft v0.20.0 | v0.20.0 | linux | 81.9–128.6 | 118.1 |
| filmcraft v0.21.1 | v0.21.1 | linux | 83.5–123.2 | 114.8 |
| frpc-desktop v2.1.1 | v2.1.1 | linux | — | 11.5 |
| frpc-desktop v2.1.1 | v2.1.1 | windows | 8.7 | 6.1–8.7 |
| gridcraft v0.20.0 | v0.20.0 | linux | 41.9–64.8 | 60.1 |
| hula v3.0.9 | v3.0.9 | linux | — | 38.4 |
| hula v3.0.9 | v3.0.9 | macos | — | 36.5–37.1 |
| hula v3.0.9 | v3.0.9 | windows | 35.2 | 32.9–35.2 |
| kensaku v1.0.20 | v1.0.20 | linux | — | 103.9 |
| kensaku v1.0.20 | v1.0.20 | macos | — | 41.6 |
| kensaku v1.0.20 | v1.0.20 | windows | 22.0 | 13.8–22.0 |
| koboldcpp v1.126.2 | v1.126.2 | linux | 109.4–668.2 | 109.4 |
| koharu 0.117.3 | 0.117.3 | linux | 168.9–222.0 | 202.3 |
| koharu 0.117.3 | 0.117.3 | macos | 209.0 | 209.0 |
| koharu 0.117.3 | 0.117.3 | windows | 182.3–242.6 | 182.3–242.6 |
| lap v0.4.1 | v0.4.1 | linux | — | 288.7 |
| lap v0.4.1 | v0.4.1 | macos | — | 210.1–225.2 |
| lap v0.4.1 | v0.4.1 | windows | 238.1 | 238.1–268.4 |
| lightcraft v0.22.0 | v0.22.0 | linux | 88.3–134.7 | 125.0 |
| lrcget 2.2.2 | 2.2.2 | linux | — | 148.1 |
| lrcget 2.2.2 | 2.2.2 | macos | — | 80.8–83.3 |
| lrcget 2.2.2 | 2.2.2 | windows | 80.3 | 51.3–80.3 |
| mailcraft v0.17.0 | v0.17.0 | linux | 26.3–46.7 | 49.5 |
| mailcraft v0.17.0 | v0.17.0 | macos | 58.3 | 68.5 |
| mailcraft v0.17.0 | v0.17.0 | windows | 30.2–32.9 | 35.2–38.4 |
| mattermost v6.4.1 | v6.4.1 | linux | 89.3–134.0 | 107.2 |
| mimi v1.7.16 | v1.7.16 | linux | 6.6–85.9 | 85.9 |
| opendeck v2.14.3 | v2.14.3 | linux | — | 39.5 |
| opendeck v2.14.3 | v2.14.3 | macos | — | 35.0–36.1 |
| opendeck v2.14.3 | v2.14.3 | windows | 34.4 | 16.8–34.4 |
| pdfcraft v0.23.2 | v0.23.2 | linux | 104.5–164.4 | 151.3 |
| pdfsam-basic v6.0.11 | v6.0.11 | linux | 99.7–99.8 | 99.8 |
| photocraft v0.24.4 | v0.24.4 | linux | 130.6–208.2 | 191.0 |
| photocraft v0.24.4 | v0.24.4 | macos | 151.4–405.3 | 405.3 |
| readany v1.3.7 | v1.3.7 | linux | — | 101.4 |
| readany v1.3.7 | v1.3.7 | macos | — | 22.2–22.5 |
| readany v1.3.7 | v1.3.7 | windows | 22.2 | 18.1–22.2 |
| rocketchat 4.19.5 | 4.19.5 | linux | 97.9–149.8 | 97.9 |
| solidcraft v0.60.0 | v0.60.0 | linux | 101.0–182.6 | 169.4 |
| solidcraft v0.60.0 | v0.60.0 | macos | 122.5–262.5 | 124.5–267.0 |
| solidcraft v0.60.0 | v0.60.0 | windows | 123.3–138.3 | 125.4–140.3 |
| solomd v5.5.4 | v5.5.4 | linux | 13.8–95.1 | 17.8 |
| solomd v5.5.4 | v5.5.4 | macos | 33.3 | 33.3 |
| solomd v5.5.4 | v5.5.4 | windows | 15.1–15.6 | 15.1–15.6 |
| soundcraft v0.21.0 | v0.21.0 | linux | 17.2–30.3 | 27.7 |
| texturecraft v0.7.3 | v0.7.3 | linux | 45.0–71.7 | 67.1 |
| texturecraft v0.7.3 | v0.7.3 | macos | 136.1 | 137.9 |
| texturecraft v0.7.3 | v0.7.3 | windows | 53.6–58.1 | 54.4–59.0 |
| ueli v9.29.2 | v9.29.2 | linux | 139.6–220.2 | 219.1 |
| vectorcraft v0.25.3 | v0.25.3 | linux | 154.2–253.3 | 231.3 |
| vibe-transcribe v3.4.0 | v3.4.0 | linux | 31.8–36.1 | 36.1 |
| wasabi-wallet v2.8.5 | v2.8.5 | linux | — | 80.6 |
| wasabi-wallet v2.8.5 | v2.8.5 | macos | — | 80.5–87.7 |
| wasabi-wallet v2.8.5 | v2.8.5 | windows | 98.7 | 96.2–98.7 |
| wordcraft v0.21.0 | v0.21.0 | linux | 104.1–173.2 | 161.4 |
| wordcraft v0.21.0 | v0.21.0 | macos | 346.0 | 352.9 |
| wordcraft v0.21.0 | v0.21.0 | windows | 125.4–133.1 | 127.9–136.2 |
| zeal v0.9.2 | v0.9.2 | linux | — | 134.6 |
| zeal v0.9.2 | v0.9.2 | windows | 110.1 | 92.5–110.1 |
