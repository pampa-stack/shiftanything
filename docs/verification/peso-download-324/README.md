# Peso download #324 — la scheda mostra il file che si installa davvero

Ticket #324. La scheda di CodeNomad su Linux diceva «Dimensione download 58,8–213,7 MB»
per tre build (Electron, Rune, Tauri) più il server (fuori dopo #299). Ma senza ricevuta
per la v1.3.0 il launcher non installa nulla di quella release: la scheda tiene
l'intervallo e pesa solo il file con ricevuta, che Install installa davvero (revisione #533).

## Regola

La scelta dell'asset sta in `crates/core` e l'intervallo si calcolava dalle release in
`tools/aggiorna_release.py`: ora il calcolo riusa la stessa scelta, non la rifà (#324).

- `platform::card_exact()` elenca dalle ricevute (`linux_lot`, `linux_receipts`,
  `mac_receipts`) i file che Install installa per app, sistema e versione.
- Su Windows non esiste una tabella piatta: `release::reviewed_windows_msi_exact(id, tag)`
  verifica la ricetta e interroga direttamente `reviewed_assets_of(repo, tag)` (nessuna
  seconda grammatica, nessuna copia); `card_exact()` lo valuta sui tag reali di
  `curated.json` e di `verified-versions.json`, `card_asset()` su qualunque tag con
  ricevuta. I tag con ricevuta più vecchi di entrambi i file restano fuori dal file
  (follow-up dedicato) ma la scheda a runtime li pesa lo stesso.
- L'example `card_weights` li scrive in `crates/core/card-weights.json`; il watcher legge
  il file e non chiama cargo. Un test fallisce se il file scivola dalle ricevute.
- `github_release(..., app_id)` applica la stessa regola di `platform::card_asset`: solo il
  file con ricevuta presente nella release; senza ricevuta nessun file è installabile e resta
  l'intervallo come prima (revisione #533: la v1.3.0 di CodeNomad senza ricevuta non pesa
  più il Tauri da 213,7 MB). Vale per tutte le app, non solo CodeNomad.

## Controlli

- `python3 -m unittest test_aggiorna_release` (inclusi i nuovi con i dati v1.3.0 e v1.2.0
  del ticket): passa; il test v1.3.0 fallisce senza la modifica (pesa il Tauri).
- `cargo test -p artcraft-launcher-core`: i nuovi test
  (`card_without_receipt_keeps_the_interval`, `card_weighs_the_receipted_codenomad`,
  `card_weighs_the_receipted_file`, `card_weights_file_matches_the_receipts`) passano con la
  modifica; il primo fallisce senza (su `origin/main` non esistono le funzioni).
- `cargo clippy -p artcraft-launcher-core --locked --all-targets -- -D warnings`: pulito
  (restano solo gli avvisi preesistenti del workspace: campo `repository`, patch inutilizzate).
- `cargo fmt --all --check`: pulito. `cargo xtask wasm`: ok core e web.
- Windows (correzione #533): `cargo test -p artcraft-launcher-core` con i nuovi test
  (`card_weighs_the_receipted_windows_msi`,
  `card_without_windows_receipt_keeps_the_interval`); il primo fallisce senza la modifica
  (la scheda non pesa il MSI). Esito VPS1 18:43Z sul diff 01882bef (identico ai file di
  02b173e8): `card_weighs_the_receipted_windows_msi` passato (1/1, resto filtrato).
  Formattazione: unico scarto VPS2 (`platform.rs` catena `release.assets…` su più righe)
  chiuso con il formatter in locale, `rustfmt --check` pulito sui tre file Rust. `test_card_weighs_the_receipted_windows_msi` in
  `tools/tests/test_aggiorna_release.py` fallisce finché `card-weights.json` non viene
  rigenerato con le righe Windows (comando sotto): ora dà l'intervallo 31,0–32,9 MB
  invece dei 32,9 MB esatti di Mailcraft v0.16.0.
- Pagine rigenerate con `export_tauri_proof.py … --catalog-only` (618 app, 460 voci AI);
  `sezioni_tauri.py` non riscrive nulla, `--check` dà `stale: []`; `catalogo_remoto.py build`
  (senza `--release`, l'edizione resta la 34) e `check`: ok. La pagina `it.html` mostra per
  CodeNomad Linux di nuovo l'intervallo 58,8–213,7 MB della v1.3.0 senza ricevuta.

## Conteggi e note di lettura

`docs/verification/peso-download-324/conta_pesi.py` confronta `origin/main` con il catalogo
di lavoro: **36 schede su 618** cambiano peso, **71 righe** (app/piattaforma). Ogni peso
singolo è un file con ricevuta per quella versione, verificato per nome e taglia nella
release; senza ricevuta resta l'intervallo come prima.

- 6 schede salgono di versione nel refresh (koharu, mailcraft, solidcraft, solomd,
  texturecraft, wordcraft): i pesi nuovi sono della nuova versione.
- 4 app restano invariate per dati mancanti (`doop`, `ganttproject`, `chainner`,
  `sonic-visualiser`: nessuna release stabile supportata) più `rescuezilla` (peso già singolo).
- Restringimenti esatti (versione con ricevuta), es. `beekeeper-studio` linux 220,7–364,3
  → 364,3; `anythingllm` linux 676,3–951,1 → 951,1; `koboldcpp` linux 109,4–668,2 → 109,4.
- Dove nessuna versione ha la ricevuta l'intervallo resta (es. CodeNomad v1.3.0 su Linux,
  CodeNomad su macOS/Windows, `opencode` fuori dalle tabelle).
- Alcuni intervalli si allargano per file pubblicati a monte dopo l'ultimo refresh,
  non per la regola (che prende un sottoinsieme e non può allargare): `clash-verge-rev`
  windows con i setup `fixed_webview2`, `esearch` macOS/Windows con nuovi asset della
  stessa versione, `zeal` windows con il MSI arm64.
- Alcune schede guadagnano la piattaforma Linux/macOS assente prima (stessi file con
  ricevuta, es. `wasabi-wallet`, `blinko`, `frpc-desktop`): il refresh precedente non li
  vedeva, ora pesano il file installato.

## Tabella prima/dopo (MB come in scheda)

schede cambiate: 36 su 618
righe cambiate (app/piattaforma): 71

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
| dashbeam v0.7.3 | v0.7.3 | linux | 14.6–97.4 | 97.4 |
| deckcraft v0.20.0 | v0.20.0 | linux | 73.8–112.8 | 104.9 |
| designcraft v0.22.0 | v0.22.0 | linux | 90.0–140.8 | 130.8 |
| effectcraft v0.26.0 | v0.26.0 | linux | 57.4–103.8 | 93.3 |
| esearch 15.8.0 | 15.8.0 | linux | 127.0–381.3 | 381.3 |
| esearch 15.8.0 | 15.8.0 | macos | 164.5–182.0 | 161.0–182.0 |
| esearch 15.8.0 | 15.8.0 | windows | 157.0–160.7 | 157.0–210.9 |
| frpc-desktop v2.1.1 | v2.1.1 | linux | — | 11.5–94.2 |
| frpc-desktop v2.1.1 | v2.1.1 | windows | 8.7 | 6.1–8.7 |
| gridcraft v0.20.0 | v0.20.0 | linux | 41.9–64.8 | 60.1 |
| hula v3.0.9 | v3.0.9 | linux | — | 38.4 |
| hula v3.0.9 | v3.0.9 | macos | — | 36.5–37.1 |
| hula v3.0.9 | v3.0.9 | windows | 35.2 | 32.9–35.2 |
| kensaku v1.0.20 | v1.0.20 | linux | — | 103.9 |
| kensaku v1.0.20 | v1.0.20 | macos | — | 41.6 |
| kensaku v1.0.20 | v1.0.20 | windows | 22.0 | 13.8–22.0 |
| koboldcpp v1.126.2 | v1.126.2 | linux | 109.4–668.2 | 109.4 |
| koharu 0.117.3 | 0.117.3 | linux | 168.9–222.0 | 168.8–221.9 |
| koharu 0.117.3 | 0.117.3 | macos | 209.0 | 209.0 |
| koharu 0.117.3 | 0.117.3 | windows | 182.3–242.6 | 182.3–242.6 |
| lap v0.4.1 | v0.4.1 | linux | — | 288.7 |
| lap v0.4.1 | v0.4.1 | macos | — | 210.1–225.2 |
| lap v0.4.1 | v0.4.1 | windows | 238.1 | 238.1–268.4 |
| lightcraft v0.22.0 | v0.22.0 | linux | 88.3–134.7 | 125.0 |
| lrcget 2.2.2 | 2.2.2 | linux | — | 148.1 |
| lrcget 2.2.2 | 2.2.2 | macos | — | 80.8–83.3 |
| lrcget 2.2.2 | 2.2.2 | windows | 80.3 | 51.3–80.3 |
| mailcraft v0.17.0 | v0.17.0 | linux | 26.3–46.7 | 30.2–54.3 |
| mailcraft v0.17.0 | v0.17.0 | macos | 58.3 | 68.5 |
| mailcraft v0.17.0 | v0.17.0 | windows | 30.2–32.9 | 35.2–38.4 |
| mattermost v6.4.1 | v6.4.1 | linux | 89.3–134.0 | 107.2 |
| mimi v1.7.16 | v1.7.16 | linux | 6.6–85.9 | 85.9 |
| opendeck v2.14.3 | v2.14.3 | linux | — | 39.5 |
| opendeck v2.14.3 | v2.14.3 | macos | — | 35.0–36.1 |
| opendeck v2.14.3 | v2.14.3 | windows | 34.4 | 16.8–34.4 |
| pdfsam-basic v6.0.11 | v6.0.11 | linux | 99.7–99.8 | 99.8 |
| readany v1.3.7 | v1.3.7 | linux | — | 101.4 |
| readany v1.3.7 | v1.3.7 | macos | — | 22.2–22.5 |
| readany v1.3.7 | v1.3.7 | windows | 22.2 | 18.1–22.2 |
| solidcraft v0.60.1 | v0.60.1 | linux | 101.0–182.6 | 102.8–186.2 |
| solidcraft v0.60.1 | v0.60.1 | macos | 122.5–262.5 | 124.7–267.4 |
| solidcraft v0.60.1 | v0.60.1 | windows | 123.3–138.3 | 125.6–140.6 |
| solomd v5.5.4 | v5.5.4 | linux | 13.8–95.1 | 13.8–95.1 |
| solomd v5.5.4 | v5.5.4 | macos | 33.3 | 33.3 |
| solomd v5.5.4 | v5.5.4 | windows | 15.1–15.6 | 15.1–15.6 |
| soundcraft v0.21.0 | v0.21.0 | linux | 17.2–30.3 | 27.7 |
| texturecraft v0.7.3 | v0.7.3 | linux | 45.0–71.7 | 45.5–72.6 |
| texturecraft v0.7.3 | v0.7.3 | macos | 136.1 | 53.6–137.9 |
| texturecraft v0.7.3 | v0.7.3 | windows | 53.6–58.1 | 54.4–59.0 |
| ueli v9.29.2 | v9.29.2 | linux | 139.6–220.2 | 219.1 |
| wasabi-wallet v2.8.5 | v2.8.5 | linux | — | 80.6 |
| wasabi-wallet v2.8.5 | v2.8.5 | macos | — | 80.5–87.7 |
| wasabi-wallet v2.8.5 | v2.8.5 | windows | 98.7 | 96.2–98.7 |
| wordcraft v0.21.0 | v0.21.0 | linux | 104.1–173.2 | 105.3–176.7 |
| wordcraft v0.21.0 | v0.21.0 | macos | 346.0 | 120.4–352.9 |
| wordcraft v0.21.0 | v0.21.0 | windows | 125.4–133.1 | 127.9–136.2 |
| zeal v0.9.2 | v0.9.2 | linux | — | 134.6 |
| zeal v0.9.2 | v0.9.2 | windows | 110.1 | 92.5–110.1 |

## Windows: righe esatte dai tag reali (correzione #533)

La rigenerazione aggiunge **79 righe windows** al file (**41 schede** del catalogo
passano all'esatto, es. `anicraft` v0.3.0 29,5 MB, `capptivo` v1.0.4 82,5 MB,
`gmpublisher` 3.0.0 6,8 MB, `duplicati` v2.4.1.1 110,2 MB): 41 dai tag correnti di
`curated.json`, 38 dai tag provati di `verified-versions.json`. Verifica indipendente:
ognuna delle 79 righe sta per nome e taglia dentro il proprio braccio di
`reviewed_assets` con sha a 64 cifre. **53 candidati** restano intervallo perché il tag
reale non ha ricevuta (es. `mailcraft` v0.17.0, `beekeeper-studio` v6.3.5): corretto,
nessun file installabile. **105 tag storici** con ricevuta restano fuori dal file
(es. `mailcraft` v0.15.0, `lightcraft` v0.21.0): follow-up dedicato; a runtime la scheda
li pesa lo stesso via `card_asset`. Un orfano preesistente (`kovidgoyal/calibre`
v9.19.0: ricevuta senza ricetta, Install non lo prende) resta fuori, fuori scope.

Comandi VPS (regia, `~/lavori/cargo-slot` un comando alla volta, 2 build max; al primo
giro solo `card_weights_file_matches_the_receipts` è rosso — prova che il codice emette
le nuove righe — dopo la rigenerazione tutto verde):

```sh
~/lavori/cargo-slot cargo test -p artcraft-launcher-core --no-fail-fast
~/lavori/cargo-slot cargo clippy -p artcraft-launcher-core --all-targets -- -D warnings
~/lavori/cargo-slot cargo fmt --all --check
~/lavori/cargo-slot cargo run -q -p artcraft-launcher-core --example card_weights > crates/core/card-weights.json
~/lavori/cargo-slot cargo test -p artcraft-launcher-core --no-fail-fast
~/lavori/cargo-slot cargo xtask wasm
python3 tools/sezioni_tauri.py --check
python3 -m unittest tools.tests.test_aggiorna_release
```

Relazione con #552 (sei app Windows, ramo separato): questa correzione non tocca
`reviewed_assets` né l'elenco dei test MSI, quindi `git apply --check` del diff #552 su
questo ramo resta pulito; le sue 6 righe atterrano nel `match` e nei test esistenti senza
conflitti di merge sulla parte pesi. Nessuna risoluzione automatica: se #552 entra prima,
le sue righe restano dovute anche qui per i nuovi tag.
