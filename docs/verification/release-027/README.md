# Release 0.27.0 — 9 dicembre 2026

[v0.27.0](https://github.com/pampa-stack/shiftanything/releases/tag/v0.27.0) pubblicata come **Latest** alle 04:30:24 UTC. Le tre build vengono dal commit di main `3ca474b018320e48cf166684963700504165d145`, merge della [PR #466](https://github.com/pampa-stack/shiftanything/pull/466). Il tag creato dalla release GitHub risolve allo stesso commit; nessun tag pubblicato da git.

È la prima release firmata con la chiave nuova degli aggiornamenti `9BEADA6A1F5971CC` ([packaging/RELEASE.md](../../../packaging/RELEASE.md#chiave-degli-aggiornamenti)); la chiave vecchia `2507AFA05790C9FB` non ha firmato niente.

## Prima delle build

- **Edizione del catalogo 34** (v2 `2026120901`), rigenerata nella PR #466 con `tools/catalogo_remoto.py release` (RELEASE.md, passo 1). Elenco firmato caricato sulla release `catalogo` alle 03:58 UTC con `op run` sulla voce della firma del catalogo: riscaricati in forma anonima, `shift-catalog-v1.signed` `3dbab963…` e `shift-catalog-v2.signed` `4d40ae08…` coincidono con i file firmati, e `verify` passa con la chiave pubblica del repo. Il `latest.json` è rimasto quello della 0.26.0 fino alla pubblicazione.
- **Note di rilascio**: `release-notes.py 3ca474b0 --previous v0.26.0 --changes …` dal checkout pulito del commit. La riga dei numeri viene ora da `tools/controllo_automatico.py counts` (PR #466): «Si installano con un clic: Mac 232, Linux 364, Windows 243». Nessuna parola «verificata» ([note pubblicate](release-notes.md)).

## Build e chiave compilata

- **Mac arm64:** `cargo build --locked --release` solo sull'Air, da un `git archive` del commit (`fabaec51…`); binario `c09a0afd…` portato sul Pro con lo stesso hash. Sul Pro `release-dmg.sh` dal checkout pulito del commit ha creato il bundle, firmato Developer ID con runtime rinforzato e notarizzato: Apple ha accettato app (`d824002d…`) e DMG (`a57eec8e…`); Gatekeeper `Notarized Developer ID`. Nessuna build Rust sul Pro.
- **Linux amd64:** clone del commit sull'AX42 (controllo di HEAD e albero pulito), `cargo build --locked --release`, DEB da `local-deb.sh`.
- **Windows x64:** job nella VM dell'AX42 ([build-nsis-job.ps1](windows/build-nsis-job.ps1)) da un `git bundle` del commit, `release-nsis.ps1 -Authenticode off`. Setup non firmato Authenticode.
- In tutti e tre i binari la chiave pubblica nuova compare una volta e la vecchia zero. Hash e identificativi in [builds.json](builds.json).

Tempi dal via (merge della #466 alle 03:55 UTC): Mac 2 min 39 s sull'Air, Linux 4 min sull'AX42, Windows 13 min nella VM (job in coda alle 03:55:38, setup caricato alle 04:08:37), notarizzazione 6 min, firma e manifest 35 s, caricamento della bozza 17 min.

## Firme degli aggiornamenti

`package-tauri-updater.sh` lanciato con `op run --env-file` (solo riferimenti 1Password), `SHIFT_TAURI_CLI` e `SHIFT_RELEASE_COMMIT`. Lo script ha controllato che DMG e DEB incorporino l'elenco del commit, l'identità del setup NSIS e la ricevuta Windows; poi ha verificato con OpenSSL le tre firme: chiave `9BEADA6A1F5971CC`, versione legata `0.27.0` ([risultati](signatures.txt)). Nel registro dello script non c'è niente della chiave. [Manifest pubblicato](latest.json): `darwin-aarch64`, `linux-x86_64-deb`, `windows-x86_64`. Un solo [SHA256SUMS.txt](SHA256SUMS.txt) con i nove file, DMG compreso.

## Bozza e download anonimi

La bozza aveva i 10 file; riscaricati, coincidono con `SHA256SUMS.txt`; target e note giusti. Dopo la pubblicazione `releases/latest/download/latest.json` risponde `0.27.0` con le tre piattaforme; i nove file scaricati in forma anonima coincidono con `SHA256SUMS.txt`; i link `latest/download` di DMG, DEB e setup rispondono 200.

## Updater Ubuntu: 0.26.0 pubblicata → 0.27.0 pubblica

Contenitore Docker usa e getta `shift-upd-027` sull'AX42 (Ubuntu 24.04, nessuna porta, non privilegiato), con il DEB 0.26.0 ufficiale (SHA-256 uguale a quello della release), `pkexec`, `polkitd`, D-Bus di sistema e Xvfb. Una regola polkit temporanea ([testo](linux/updater-polkit.rules)) autorizzava solo `/usr/bin/shiftanything --install-update-deb /tmp/.tmp…/shiftanything.deb <sha256> 0.27.0` per l'utente di prova; la prova non verifica il dialogo di autenticazione interattivo.

[Prima](linux/before.txt): `current=0.26.0`, `available_version=0.27.0`; letta la [finestra prima](linux/before.png) con il banner «Aggiornamento Sh*ftAnything 0.27.0 · Versione in uso: 0.26.0». Un solo click con xdotool su **Installa** alle 04:36:32 UTC ([azione](linux/action.txt)); alle 04:36:38 il DEB era installato e l'app riavviata (PID 5586 → 6553). [Dopo](linux/after.txt): CLI e `dpkg-query` 0.27.0, binario `2c9f2574…` uguale alla build, snapshot `current=0.27.0`, `idle`, `up_to_date`. Letta la [finestra dopo](linux/after.png): banner sparito, filtro «Si installano qui». App chiusa a fine prova.

## Updater Windows: 0.26.0 pubblicata → 0.27.0 pubblica

VM Windows 11 x64 dell'AX42. Il setup 0.26.0 ufficiale (`a37a0603…`, uguale alla release) è stato riscaricato e reinstallato in silenzio, uscita zero ([job](windows/rel027-upd-prep.ps1), [log](windows/prep.log)); il job toglie le variabili `SHIFT_*`, `TAURI_*`, `XDG_*` rimaste nel runner prima di avviare l'app. Stato: `current=0.26.0`, `available_version=0.27.0`; letta la [finestra prima](windows/before.png).

Un solo click su **Installa** con la tavoletta QMP alle 04:40:58 UTC, ora dell'host ([azione](windows/action.txt)). L'orologio della VM è avanti di circa 9 ore: le righe `UTC=` e `UTC_GUEST=` dei log Windows sono l'ora del guest. [Dopo](windows/after.log): registro ed eseguibile 0.27.0, nuovo processo (1476 → 10156), snapshot `current=0.27.0`, `idle`, `up_to_date`; chiave nuova presente e vecchia assente. L'eseguibile installato differisce da quello della build solo per 3 byte, il marcatore che Tauri scrive nel pacchetto (`UNK` → `NSS`) ([confronto](windows/exe-diff.log)). Letta la [finestra dopo](windows/after.png): banner sparito.

## Updater Mac: 0.26.0 pubblicata → 0.27.0 pubblica

Air, solo ricevute a testo: nessuna cattura del Mac. L'elenco delle finestre a schermo (`CGWindowListCopyWindowInfo`, sola lettura) non ha mai mostrato dialoghi di sistema: prima dell'avvio, prima e dopo il click e alla pulizia.

L'archivio ufficiale `ShiftAnything-0.26.0-macos-arm64.app.tar.gz` è stato scaricato in forma anonima e verificato contro il `SHA256SUMS.txt` di v0.26.0; `codesign` valido, Gatekeeper `Notarized Developer ID`, nessuna chiave di permesso nell'`Info.plist` ([prima](mac/prep.txt)). Avvio con `open -n --env HOME=<profilo di prova>`. [Stato iniziale](mac/before.txt): `current=0.26.0`, `available_version=0.27.0`; il banner letto con Accessibilità dice «Aggiornamento Sh*ftAnything 0.27.0» e «Versione in uso: 0.26.0».

Una sola azione di Accessibilità (`AXPress`) sul pulsante **Installa** del banner alle 04:44:22 UTC ([azione](mac/action.txt), [strumento](mac/ax-install.swift): chiede solo `AXIsProcessTrusted()` e preme solo quel pulsante dopo aver letto versione offerta e versione in uso). Alle 04:44:45 `Info.plist` 0.27.0 e nuovo processo (93984 → 96963). [Dopo](mac/after.txt): CLI 0.27.0, `codesign` valido, Gatekeeper `Notarized Developer ID`, binario installato `d25a169b…` identico a quello del DMG 0.27.0 pubblicato (montato in sola lettura sul Pro), snapshot `current=0.27.0`, `up_to_date`. Processo chiuso, profilo, app e download di prova rimossi ([pulizia](mac/cleanup.txt)).

## Note

- La barra in basso dell'app dice «351 app per Linux» (l'elenco firmato v1), mentre le note dicono Linux 364 con Installa: ticket #468 per la 0.28.
- Le catture sono solo finestre Linux e Windows, aperte e lette prima del commit ([provenienza](media-provenance.json)); per il Mac solo ricevute a testo.
