# Release 0.26.0 — 8 dicembre 2026 (ponte verso la chiave nuova)

[v0.26.0](https://github.com/pampa-stack/shiftanything/releases/tag/v0.26.0) pubblicata come **Latest** alle 05:16:40 UTC, dopo il controllo del MAIN sulla bozza. Le tre build vengono dal commit di main `a13ec7cff636c11155df18c54a5ef611637948c8`, merge della [PR #368](https://github.com/pampa-stack/shiftanything/pull/368). Il tag creato dalla release GitHub risolve allo stesso commit; nessun tag pubblicato da git.

## Perché è un ponte

La chiave che firma gli aggiornamenti cambia ([packaging/RELEASE.md](../../../packaging/RELEASE.md#chiave-degli-aggiornamenti)). La 0.26.0 compila la chiave pubblica nuova `9BEADA6A1F5971CC` e i suoi aggiornamenti sono firmati con la vecchia `2507AFA05790C9FB`, così i launcher dalla 0.22 alla 0.25 la installano. Questo referto prova solo il passaggio 0.25.0 → 0.26.0 su Mac, Ubuntu e Windows: per i launcher 0.22, 0.23 e 0.24 l'installazione è attesa, perché si fidano della stessa chiave e leggono lo stesso manifest, ma non è stata provata. Dalla 0.27.0 firma solo la chiave nuova. Una prima serie di pacchetti dal commit `72ad5684` (con la chiave pubblica vecchia compilata) è stata scartata e non è mai stata pubblicata.

## Build e chiave compilata

- **Mac arm64:** compilazione solo sull'Air da un archivio `git archive` del commit; bundle trasferito sul Pro con lo stesso hash, firmato Developer ID con runtime rinforzato e notarizzato con `release-dmg.sh --resume`, senza ricompilare. Apple ha accettato app e DMG; Gatekeeper `Notarized Developer ID`. Nel binario del DMG la chiave pubblica nuova compare una volta, la vecchia zero; `--version` 0.26.0.
- **Linux amd64:** clone pulito del commit sull'AX42, `cargo build --locked --release`, DEB da `local-deb.sh`. Nel binario del DEB chiave nuova 1, vecchia 0.
- **Windows x64:** job nella VM dell'AX42 ([build-nsis-job.ps1](windows/build-nsis-job.ps1)) da un `git bundle` del commit, `release-nsis.ps1 -Authenticode off`. Il job controlla nell'eseguibile che la chiave nuova ci sia e la vecchia no. Setup non firmato Authenticode.
- `build.rs` ferma una build che compila una chiave diversa da `packaging/updater-public-key.txt`. Hash e identificativi in [builds.json](builds.json).

## Firme degli aggiornamenti

`package-tauri-updater.sh` con `SHIFT_LAUNCHER_UPDATE_PUBKEY` = chiave nuova e `SHIFT_UPDATER_SIGNING_PUBKEY` = chiave vecchia. La chiave privata è stata letta in un file `600` dentro una cartella temporanea, cancellata alla fine con ricevuta di assenza. Verifica crittografica indipendente con openssl: tre firme valide della chiave `2507AFA05790C9FB`, ciascuna vincolata a `version:0.26.0` ([risultati](signatures.txt)). [Manifest pubblicato](latest.json): `darwin-aarch64`, `linux-x86_64-deb`, `windows-x86_64`. Il manifest ha offerto l'aggiornamento Mac (`darwin-aarch64`) dalla pubblicazione; la prova dell'updater sul Mac è arrivata dopo, alle 12:08 UTC, ed è riuscita (vedi sotto).

## Download anonimi

Dopo la pubblicazione il manifest anonimo `releases/latest/download/latest.json` risponde `0.26.0` con le tre piattaforme. Scaricati anonimamente i dieci file: i nove payload coincidono con l'unico [SHA256SUMS.txt](SHA256SUMS.txt). I link `latest/download` di DMG, DEB e setup rispondono 200. Prima della pubblicazione la bozza era stata riscaricata con lo stesso esito.

## Updater Ubuntu: 0.25.0 pubblicata → 0.26.0 pubblica

Guest Ubuntu 24.04 x64 dell'AX42 con la 0.25.0 ufficiale installata (binario `6e02e9e7…`, uguale alla build della 0.25.0). Una regola polkit temporanea ([testo](linux/updater-polkit.rules)) autorizzava solo `/usr/bin/shiftanything --install-update-deb /tmp/.tmp…/shiftanything.deb <sha256> 0.26.0` per l'utente di prova; la prova non verifica il dialogo di autenticazione interattivo.

Avvio normale con HOME/XDG separati su Xvfb. [Stato iniziale](linux/before.json): `current=0.25.0`, `available_version=0.26.0`; letta la [finestra prima](linux/before.png) con il banner «Aggiornamento Sh*ftAnything 0.26.0». Un solo click con xdotool su **Installa** alle 05:21:51 UTC ([azione](linux/action.txt)). L'updater ha scaricato il pacchetto firmato con la chiave vecchia, installato il DEB e riavviato da PID 5494 a 6805. [Dopo](linux/after.txt): CLI e `dpkg-query` 0.26.0, binario `b2e27757…` uguale alla build, snapshot `current=0.26.0`, `idle`, `up_to_date`. Letta la [finestra dopo](linux/after.png): banner sparito, 334 app Linux. Rimossi processi, profilo e regola polkit ([pulizia](linux/cleanup.txt)); il guest resta acceso con la 0.26.0.

## Updater Windows: 0.25.0 pubblicata → 0.26.0 pubblica

VM Windows 11 x64 dell'AX42. Il setup 0.25.0 ufficiale (SHA-256 `61c638ac…`, uguale alla release) è stato reinstallato in silenzio, uscita zero; registro ed eseguibile 0.25.0. Il runner della VM conservava variabili d'ambiente di job precedenti: il [job](windows/rel026b-upd-prep.ps1) ripristina le cartelle utente vere e toglie le variabili `SHIFT_*`, `TAURI_*`, `XDG_*` prima di avviare l'app ([log](windows/prep.log)). Stato: `current=0.25.0`, `available_version=0.26.0`; letta la [finestra prima](windows/before.png).

Un solo click su **Installa** con la tavoletta QMP alle 05:28:40 UTC, ora dell'host AX42 ([azione](windows/action.txt)). L'orologio della VM è avanti di circa 9 ore: le righe `UTC=` e `UTC_GUEST=` dei log Windows (14:28 e 14:29) sono l'ora del guest, non l'UTC reale; i log e le ore di questo referto seguono l'host. [Dopo](windows/after.log): registro ed eseguibile 0.26.0, processo con finestra, snapshot `current=0.26.0`, `idle`, `up_to_date`; nell'eseguibile installato la chiave nuova c'è e la vecchia no. L'eseguibile installato differisce da quello della cartella di build solo per 3 byte, il marcatore che Tauri scrive nel pacchetto (`__TAURI_BUNDLE_TYPE_VAR_UNK` → `NSS`) ([confronto](windows/exe-diff.log)). Letta la [finestra dopo](windows/after.png): banner sparito.

## Updater Mac: 0.25.0 pubblicata → 0.26.0 pubblica

Air, solo ricevute a testo: nessuna cattura del Mac. Prima di partire, alle 12:05 UTC, l'elenco delle finestre a schermo (`CGWindowListCopyWindowInfo`, sola lettura) non mostrava nessun dialogo di sistema; lo stesso controllo è stato ripetuto prima e dopo il click e alla pulizia, sempre senza dialoghi. Il dialogo di Accessibilità rimasto aperto da un ciclo precedente aveva fermato la prova al primo tentativo: non è stato toccato.

L'archivio ufficiale `ShiftAnything-0.25.0-macos-arm64.app.tar.gz` è stato scaricato in forma anonima dalla release v0.25.0 e verificato contro il suo `SHA256SUMS.txt` (SHA-256 `022a4a86…`); app estratta in una cartella di prova, `codesign` valido, Gatekeeper `accepted`, `Notarized Developer ID`, nessuna chiave di permesso nell'`Info.plist`. Le stesse ricevute, con URL e hash per intero, sono state ripetute sul Pro sullo stesso file pubblico ([prima](mac/before.txt)). Avvio normale con `open -n --env HOME=<profilo di prova>`, quindi dati e stato in un profilo separato.

[Stato iniziale](mac/before.txt): banner «Aggiornamento Sh*ftAnything 0.26.0», «Versione in uso: 0.25.0», pulsante **Installa**; snapshot `current=0.25.0`, `available_version=0.26.0`. Una sola azione di Accessibilità (`AXPress`) sul pulsante **Installa** del banner alle 12:08:00 UTC ([azione](mac/action.txt), [strumento](mac/ax-install.swift): chiede solo `AXIsProcessTrusted()`, senza aprire richieste di permesso, e preme solo quel pulsante dopo aver letto versione offerta e versione in uso).

L'updater ha scaricato l'archivio firmato con la chiave vecchia, sostituito l'app e riavviato da PID 35151 a 38825. [Dopo](mac/after.txt), alle 12:08:35 UTC: CLI e `Info.plist` 0.26.0, `codesign` valido, Gatekeeper `accepted` e `Notarized Developer ID`, snapshot `current=0.26.0`, `idle`, `up_to_date`; il binario installato (`a239fe8b…`) è identico a quello del DMG 0.26.0 pubblicato, scaricato in forma anonima, verificato contro `SHA256SUMS.txt`, montato in sola lettura e smontato sul Pro ([dopo](mac/after.txt)), e contiene la chiave pubblica nuova. Il nome personale del certificato è omesso. Chiuso il solo processo di prova, rimossi profilo, app e download di prova ([pulizia](mac/cleanup.txt)).

## Note

Le [note pubblicate](release-notes.md) vengono da `release-notes.py a13ec7cf --previous v0.25.0`: release del catalogo con 43 nuove verifiche (Mac 179, Linux 334, Windows 108; 618 schede), con in testa la riga sull'aggiornamento di sicurezza e l'invito ad aggiornare.

Le catture sono solo finestre Linux e Windows, aperte e lette prima del commit ([provenienza](media-provenance.json)); per il Mac solo ricevute a testo, nessuna immagine.
