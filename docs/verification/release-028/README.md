# Release 0.28.0 — 12-13 dicembre 2026

[v0.28.0](https://github.com/pampa-stack/shiftanything/releases/tag/v0.28.0) pubblicata come **Latest** poco dopo le 23:40 UTC del 12 dicembre. Commit `e710cd3c51339d92c03df9ec5985e35e328053e2` (merge della [PR #568](https://github.com/pampa-stack/shiftanything/pull/568)). Il tag `v0.28.0` è stato creato via GraphQL `createRef` sullo stesso commit; nessun tag pubblicato da git. Firmata solo con la chiave degli aggiornamenti `9BEADA6A1F5971CC`.

Prima release senza il cancello delle 20 verifiche nuove (#553): Installa su ogni app che passa il controllo automatico.

## Cosa ha fermato la release e come si è sbloccata

`package-tauri-updater.sh` e il job Windows si fermavano su falsi allarmi di `tools/controllo_percorsi_personali.py`:

- `https://ruffle.rs/` e simili letti come disco (`s:/`) più file sorgente (`.rs`);
- `netbox/users/models/tokens.py` (fonte citata in una scheda) letto come home di una persona;
- `/cargo/registry/src/…/serde-1.0.229/src/private/de.rs`, già rimappato, letto come percorso della macchina;
- il nome sul certificato `Developer ID Application: <nome> (<team>)` nella firma Apple del programma e del DMG;
- `tauri://window-created` attaccato a un percorso Cargo rimappato nel programma Windows.

Correzioni: [PR #567](https://github.com/pampa-stack/shiftanything/pull/567) (6 giri di revisione Codex: i 10 casi di percorsi veri che le prime versioni lasciavano passare sono chiusi, ognuno con un test) e [PR #568](https://github.com/pampa-stack/shiftanything/pull/568) (schemi `tauri`, `asset`, `ipc`). MiniMax era senza quota. Suite Python 1141 test OK su tutte e due le punte. Tag di ritorno `rollback-pre-567-20261212` e `rollback-pre-568-20261212`.

## Build

- **Linux amd64:** AX42, checkout pulito del commit, `cargo build --locked --release` con `packaging/remap-paths.sh`, DEB da `local-deb.sh`. Binario `73c7e58a…`.
- **Mac arm64:** `cargo build --locked --release` solo sull'Air. Il binario di `e710cd3c` è identico byte per byte (`f145a06d…`) a quello di `26a08611` (fra i due commit cambia solo `tools/controllo_percorsi_personali.py` e il suo test). Il DMG firmato Developer ID e notarizzato da Apple (Gatekeeper `Notarized Developer ID`) è quello costruito sul Pro con `release-dmg.sh` dal checkout di `26a08611` con quel binario; non è stato rifatto.
- **Windows x64:** job nella VM A dell'AX42 da un `git bundle` del commit, `release-nsis.ps1 -Authenticode off`, Python incorporato e 7-Zip installati nel job. Ricevuta: commit `e710cd3c`, setup `c3b560f9…`, 50.790.700 byte. Setup non firmato Authenticode.
- In tutti e tre i binari la chiave pubblica compilata è `9BEADA6A1F5971CC`.

## Firme degli aggiornamenti e pubblicazione

`package-tauri-updater.sh` dal checkout pulito di `e710cd3c`, con `op run --env-file` (solo riferimenti 1Password, compreso `SHIFT_NOMI_PERSONE`), `SHIFT_LEGACY_LATEST_JSON` = il `latest.json` della 0.26.0 (SHA-256 `c5be9949…`, ponte #497). Esito: firme verificate con OpenSSL ([risultati](signatures.txt)), nomi fissi coerenti, controllo percorsi e nomi OK su 69 file. Pubblicata con `pubblica-release.sh` (con `GH_REPO=pampa-stack/shiftanything`: senza, `gh` prende il remoto `upstream` e fallisce con un messaggio fuorviante sullo scope `workflow`).

File: [SHA256SUMS.txt](SHA256SUMS.txt), [manifest della chiave nuova](latest-9BEADA6A1F5971CC.json) (0.28.0, `darwin-aarch64`, `linux-x86_64-deb`, `windows-x86_64`), [counts.json](counts.json), [note](release-notes.md). `latest.json` resta il ponte 0.26.0 fino al 23 dicembre (#497).

Download anonimi dopo la pubblicazione (`releases/latest/download/…`): DMG, setup Windows, DEB, `latest-9BEADA6A1F5971CC.json` (0.28.0), `counts.json` e `latest.json` (0.26.0) rispondono 200.

## Conti

Si installano con un clic: Mac 237, Linux 370, Windows 247 (0.27.1: 233, 364, 243). Catalogo 624 schede. Fonte: `tools/controllo_automatico.py counts` sul commit.

## Prove dal vivo

- **#266 (pulsanti Installa vuoti su Mac):** app presa dal DMG della release, profilo isolato sul Mac Pro, finestra in background letta con `orca computer`. Scheda Meetily Community: «INSTALLA» leggibile, testo scuro su fondo chiaro. Cattura letta nella cache locale, non nel repo. Ticket chiuso.
- **Aggiornamento dal vivo da 0.27.1:** non provato. Le copie 0.26-0.27.1 leggono `latest.json`, che fino al 23 dicembre è il ponte 0.26.0 (decisione A della #497): fino ad allora non vedono la 0.28 come aggiornamento, senza errori. Le copie 0.28 leggono `latest-9BEADA6A1F5971CC.json`. La prova da 0.27.1 si fa il 23 dicembre, quando `latest.json` torna alla release corrente.
- La pagina /shiftanything del sito legge versione e conti da `api.github.com/…/releases/latest` e da `counts.json`; l'HTML statico porta ancora 0.27.1 come testo di ripiego.
