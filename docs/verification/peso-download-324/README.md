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
  `curated.json` e di `verified-versions.json`, più ogni coppia dell'indice condiviso
  `WINDOWS_MSI_RECEIPTS` (lo stesso che il test di selezione usa): così il file porta
  anche 85 tag storici con ricevuta (es. MailCraft v0.15.0). Correzione al referto
  precedente: `card_asset` non ha chiamanti in produzione (solo test) — la scheda legge
  il catalogo, quindi i tag storici pesano solo grazie alle righe nel file. Restano fuori
  dal file e dall'indice 20 coppie con ricevuta più vecchie (anki 26.09.3, atomic-chat
  v2.4.7, audacity Audacity-4.0.1/4.0.2, drawpile 2.3.0, flameshot v14.0.0, jasp
  v0.98.8/v0.99.0, locally-uncensored v3.1.2/v3.1.3, musescore v4.7.6, nomacs 3.22.4,
  openpencil v0.16.0/v0.17.0, pdfarranger 1.13.0, pdfsam-basic v6.0.10, qalculate
  v5.11.0/v5.12.0, qownnotes v26.11.15, screentogif 2.43.1): per indicizzarne una basta
  aggiungere la riga all'indice condiviso, il test di selezione la verifica.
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
  chiuso con il formatter in locale, `rustfmt --check` pulito sui tre file Rust. Riesame:
  nuovi test Rust (`card_exact_contains_the_historic_windows_receipt`) e Python
  (`..._for_anicraft`, `..._a_historic_receipted_windows_msi`) per MSI corrente, tag
  storico v0.15.0 e negativo CodeNomad; discriminanti osservate in rosso prima della
  correzione. Eseguiti via `~/lavori/cargo-slot` (`--locked --offline -j1`, 11 dic 2026
  ~01:23-01:24 UTC): `cargo run --example card_weights` (file 288 righe, SHA-256
  `454af933…adb49d72`), `cargo test -p artcraft-launcher-core platform::tests::card`
  (7/7), `platform::tests::windows_x64_selects_only_reviewed_msi_receipts` (1/1),
  `rustfmt --check` pulito; `python3 -m unittest tools.tests.test_aggiorna_release`
  31/31; pagine rigenerate con il comando attestato, `sezioni_tauri.py --check`
  `stale: []`.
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

## Windows: indice condiviso e percorso scheda (riesame #533)

Il file porta **164 righe windows** (288 totali, SHA-256
`454af933ca95ee250b582beb7e52e07691d889fef2876ee3ea87b073adb49d72`): 79 dai tag
reali di catalogo e versioni provate più 85 tag storici dall'indice condiviso
`WINDOWS_MSI_RECEIPTS` (lo stesso del test di selezione; es. `mailcraft` v0.15.0
29,9 MB, `lightcraft` v0.21.0). Verifica indipendente: ognuna delle 164 righe sta per
nome e taglia dentro il proprio braccio di `reviewed_assets` con sha a 64 cifre.
**53 candidati** restano intervallo perché il tag reale non ha ricevuta (es. `mailcraft`
v0.17.0, `beekeeper-studio` v6.3.5): corretto, nessun file installabile. Un orfano
preesistente (`kovidgoyal/calibre` v9.19.0: ricevuta senza ricetta, Install non lo
prende) resta fuori, fuori scope.

Percorso scheda AniCraft v0.3.0 (MEDIO del riesame): l'indice aveva la riga
(`anicraft-0.3.0-windows-x64.msi`, 29470720) ma catalogo e pagine mostravano
26,7–29,5 MB perché il refresh girava con l'indice senza Windows. Correzione senza
refresh provider: pacchetto windows del catalogo a 29470720=29470720 (la ricevuta fissa
nome e taglia, il massimo del refresh originale prova che la release porta un file di
quella taglia, tag v0.3.0 invariato) e pagine rigenerate con il generatore esistente
sugli ingressi validati (`doop_build.py 85cbf832…`, `doop_catalogo.py 010db000…`,
`doop_catalogo.js ee14b6b7…`, identici alla provenance di #533):
`PYTHONHASHSEED=3 PYTHONDONTWRITEBYTECODE=1 python3 tools/export_tauri_proof.py
~/doop-design-09dbec27 --catalog-only` → solo la riga AniCraft cambia nelle tre pagine
(29,5 MB · Windows), `sezioni_tauri.py --check` dà `stale: []`. Nessun peso senza
ricevuta toccato.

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

Relazione con #552 (sei app Windows, ramo separato): `reviewed_assets`,
`curated.rs` e `curated.json` accettano il diff senza conflitti; da quando l'elenco MSI è
diventato l'indice condiviso, solo la sua coda in `platform.rs` confligge (le 6 righe
vanno spostate in `WINDOWS_MSI_RECEIPTS`, il test di selezione fa da guardiano).
Nessuna risoluzione automatica da parte mia, nessuna riga #552 incorporata qui.

## Guardia indipendente + 20 coppie residue (proposta v2, 11 dic 2026)

La guardia `every_reviewed_msi_receipt_is_weighed` non ricostruisce i corpi dei bracci:
legge solo le chiavi degli arm di `reviewed_assets` (sorgente) e risolve nomi, taglie e
ammissibilità con i selettori compilati (`reviewed_windows_msi_repo`,
`reviewed_windows_msi_exact`, `reviewed_assets_of` per gli orfani). Forme esplicite:
504 chiavi letterali `("repo", "tag")`, 2 chiavi Godot con repo dalla costante compilata
`GODOT_RELEASES_REPO`, 1 braccio dinamico Zotero (tabella `ZOTERO_DMG_RECEIPTS`
dimostrata senza msi via stringa, zero pesi per costruzione), più il catch-all vuoto
(`_ => &[]`, ogni `=>` contato: una forma nuova lascia un resto e fallisce).
Prova rossa sulla base senza le 20 righe: `receipted pairs missing from the card
weights` con esattamente 20 coppie, prima `("anki", "26.09.3",
"anki-26.09.3-win-x64.msi", 201261056)`; include `audacity` `Audacity-4.0.1` (tag
senza v). Dopo le 20 righe in `WINDOWS_MSI_RECEIPTS` e la rigenerazione con lo
strumento del repo, il file passa da 288/164 a 308/184 righe Windows, solo aggiunte.
Verde: guardia ok, `platform::tests` 83/83, Python `test_aggiorna_release` 31/31,
`rustfmt --check` pulito. CodeNomad resta intervallo per costruzione: tre asserzioni
pinnate (nessuna ricetta Windows, `exact("codenomad", "v1.3.0")` vuoto, nessuna riga
`codenomad` né generata né a file).
Residuo registrato: `cargo clippy -p artcraft-launcher-core --all-targets` segnala la
nuova guardia con complessità cognitiva 35/30 (unico errore; resta l'avviso
preesistente `unused field repository` nel workspace). Nessun ritocco al buio:
estrarre le fasi in aiutanti è il seguito esplicito, da decidere con la regia.
Perimetro fermato dalla regia (02:29Z): discovery Python intera interrotta, non
rilanciate suite completa, wasm, né nuovo clippy; valgono i mirati di questo giro.

## Chiusura lint + doppia omissione Anki sola (11 dic, commit b2d17406)
La guardia è in quattro aiutanti (`receipt_arm_keys`, `expected_msi_weights`,
`generated_windows_weights`, `filed_windows_weights`), nessuna logica cambiata:
`cargo clippy -p artcraft-launcher-core --all-targets` (offline, slot, nessun cargo
concorrente) non segnala più la complessità 35/30; resta solo il warning preesistente
`unused field repository` del manifest. Prova della doppia omissione della sola Anki
in copia temporanea (`git worktree` da b2d17406, poi rimossa): indice e file senza la
sola riga Anki → guardia rossa con la sola
`("anki", "26.09.3", "anki-26.09.3-win-x64.msi", 201261056)`; file completo →
guardia verde. Si distingue dal rosso precedente (tutte e 20 le coppie mancanti).

## Merge main 986dc601 + fix Zotero + sei #552 (11 dic, ~02:44-03:00 UTC)
Merge ordinario di `origin/main` (`986dc601`) nel ramo, unico conflitto in
`platform.rs` nel test di selezione (elenco inline di main contro indice condiviso):
tenuto l'indice e spostate le sei righe #552 in `WINDOWS_MSI_RECEIPTS`
(nightingale, markflowy, dbx, geolibre, wealthfolio, owncloud-client, nomi e tag
verbatim). CodeNomad resta senza ricetta (verificato: 0 arm). Le sei hanno ricetta e
bracci nel `release.rs` unito; la guardia li copre.
Fix del riesame 71e70770: la guardia bilanciava dalla prima `[` dopo il nome, cioè
dal TIPO `&[(&str, DigestReceipt)]`, e il controllo msi era vacuo. Ora parte
dall'inizializzatore (`= &[`) e due asserzioni pinnano lo span (niente
`DigestReceipt`, presenza di voci `Zotero-*.dmg`). Prova mirata: con la vecchia
chiamata la guardia fallisce a riga 4103; con il fix è verde.
Sei dati: file rigenerato con lo strumento ufficiale da 308/184 a 320/196 (+12
righe esatte, nomi/tag/byte coperti dalla guardia); pagine con le sei già dentro dal
merge, `sezioni_tauri.py --check` dà `stale: []`, nessuna rigenerazione richiesta.
Prove mirate post-merge: `platform::tests` 83/83 (guardia, selezione, storico),
Python `test_aggiorna_release` 31/31, `rustfmt --check` pulito. Limiti: niente
discover/suite/wasm/CI; clippy non rilanciato in questo giro (chiuso a b2d17406).
