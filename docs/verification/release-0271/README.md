# Release 0.27.1 — 9 dicembre 2026

[v0.27.1](https://github.com/pampa-stack/shiftanything/releases/tag/v0.27.1) pubblicata come **Latest** alle 10:22:43 UTC. Le tre build vengono dal commit di main `40d15932ca5fece38317101e40ec1c26df9df2bb`, merge della [PR #479](https://github.com/pampa-stack/shiftanything/pull/479). Il tag creato dalla release GitHub risolve allo stesso commit; nessun tag pubblicato da git. Firmata solo con la chiave degli aggiornamenti `9BEADA6A1F5971CC`.

Contenuto: il motivo scritto sotto «Installa» (#472), barra e filtro che contano le app come il tasto (#475, #476), note e app che contano le stesse app (#478, e nella #479 le note contano anche le ricette di consenso del Mac: Mac 233).

## Prima delle build

- **Edizione del catalogo 34** (v2 `2026120901`), la stessa della 0.27.0: `tools/catalogo_remoto.py check --release` passa sui dati del commit, quindi nessun nuovo elenco firmato.
- **Note di rilascio**: `release-notes.py 40d15932 --changes …` dal checkout pulito del commit, senza `--previous` come RELEASE.md chiede per una correzione del launcher (con `--previous v0.27.0` lo script chiede 20 app di catalogo in più). «Si installano con un clic: Mac 233, Linux 364, Windows 243». Nessuna parola «verificata» ([note pubblicate](release-notes.md)).

## Build e chiave compilata

- **Mac arm64:** `cargo build --locked --release` solo sull'Air, da un clone del commit (HEAD e albero pulito controllati); binario `ed0aa97d…` portato sul Pro con lo stesso hash. Sul Pro `release-dmg.sh` dal checkout pulito del commit: firma Developer ID con runtime rinforzato, Apple ha accettato app (`18f9f34c…`) e DMG (`200dfa2c…`); Gatekeeper `Notarized Developer ID`. Nessuna build Rust sul Pro.
- **Linux amd64:** clone del commit sull'AX42, `cargo build --locked --release` in uno scope `MemoryMax=16G`, DEB da `local-deb.sh`.
- **Windows x64:** job nella VM A dell'AX42 ([build-nsis-job.ps1](windows/build-nsis-job.ps1)) da un `git bundle` del commit, `release-nsis.ps1 -Authenticode off`. Setup non firmato Authenticode.
- In tutti e tre i binari la chiave pubblica nuova compare una volta e la vecchia zero. Hash e identificativi in [builds.json](builds.json).

Tempi dal via (merge della #479 alle 08:32 UTC): Linux 4 min (pronto 08:37), Windows 9 min (pronto 08:40). L'Air era spenta: la build Mac è partita quando è tornata online, 10:04-10:07; notarizzazione 10:08-10:10, firma e manifest 1 min, caricamento dei file Mac 2 min (DEB e setup erano già nella bozza dalle 08:44).

## Firme degli aggiornamenti

`package-tauri-updater.sh` lanciato con `op run --env-file` (solo riferimenti 1Password), `SHIFT_TAURI_CLI`, `SHIFT_RELEASE_COMMIT` e `APPLE_TEAM_ID`. Lo script ha controllato che DMG e DEB incorporino l'elenco del commit, l'identità del setup NSIS e la ricevuta Windows; poi ha verificato con OpenSSL le tre firme: chiave `9BEADA6A1F5971CC`, versione legata `0.27.1` ([risultati](signatures.txt)). Nel registro dello script non c'è niente della chiave. [Manifest pubblicato](latest.json): `darwin-aarch64`, `linux-x86_64-deb`, `windows-x86_64`. Un solo [SHA256SUMS.txt](SHA256SUMS.txt) con i nove file, DMG compreso.

## Bozza e download anonimi

La bozza aveva i 10 file; riscaricati, coincidono con `SHA256SUMS.txt`; target giusto, note uguali a quelle generate a meno di una riga vuota finale. Dopo la pubblicazione `releases/latest/download/latest.json` risponde `0.27.1` con le tre piattaforme e i nove file scaricati in forma anonima coincidono con `SHA256SUMS.txt`.

## Updater Ubuntu: 0.27.0 pubblicata → 0.27.1 pubblica

Contenitore Docker usa e getta `shift-upd-0271` sull'AX42 (Ubuntu 24.04, nessuna porta, non privilegiato), con il DEB 0.27.0 ufficiale (`c4da4a2a…`, uguale alla release), `pkexec`, `polkitd`, D-Bus di sistema e Xvfb. Una regola polkit temporanea ([testo](linux/updater-polkit.rules)) autorizzava solo `/usr/bin/shiftanything --install-update-deb /tmp/.tmp…/shiftanything.deb <sha256> 0.27.1` per l'utente di prova; la prova non verifica il dialogo di autenticazione interattivo.

[Prima](linux/before.txt): `current=0.27.0`, `available_version=0.27.1`; letta la finestra con il banner «Aggiornamento Sh*ftAnything 0.27.1 · Versione in uso: 0.27.0» (cattura dello schermo intero di Xvfb, non inclusa). Un solo click con xdotool su **Installa** alle 10:33:06 UTC ([azione](linux/action.txt)); alle 10:33:12 il DEB era installato e l'app riavviata (PID 5705 → 6678). [Dopo](linux/after.txt): CLI e `dpkg-query` 0.27.1, binario `54e67e4c…` uguale alla build, snapshot `current=0.27.1`, `idle`, `up_to_date`. Letta la [finestra dopo](linux/after.png): banner sparito, barra in basso «364 app per Linux» (con la 0.27.0 era 351). App chiusa a fine prova.

## Updater Windows: 0.27.0 → 0.27.1 pubblica

VM A Windows 11 x64 dell'AX42, con la 0.27.0 installata. Il job di preparazione si è fermato senza output nel runner nascosto della VM (ticket #486), quindi le catture Windows di questo giro mancano. Il click su **Installa** l'ha fatto il MAIN con la tavoletta QMP alle 10:43:02 UTC, ora dell'host; alle 10:43:23 ha letto sullo schermo il banner sparito, l'app riaperta con la frase introdotta dalla 0.27.1 (#472) e nessun dialogo di sistema ([azione](windows/action.txt)).

Dopo il riavvio del solo runner, un job corto ([script](windows/rel0271-upd-read.ps1), nessun avvio dell'app, nessuna ricerca) ha letto ([log](windows/after.log)): eseguibile 0.27.1, `DisplayVersion` 0.27.1 nella voce di disinstallazione dell'utente, processo avviato alle 10:43:14 UTC dal percorso installato, snapshot `current=0.27.1`, `idle`, `up_to_date`. L'orologio della VM è avanti di circa 9 ore: le ore nei log Windows sono quelle del guest. L'eseguibile installato differisce da quello della build solo per 3 byte, il marcatore che Tauri scrive nel pacchetto (`UNK` → `NSS`) ([confronto](windows/exe-diff.log)).

## Updater Mac: 0.27.0 pubblicata → 0.27.1 pubblica

Air, solo ricevute a testo: nessuna cattura del Mac. L'elenco delle finestre a schermo (`CGWindowListCopyWindowInfo`, sola lettura) non ha mai mostrato dialoghi di sistema: prima dell'avvio, prima e dopo il click e alla pulizia.

L'archivio ufficiale `ShiftAnything-0.27.0-macos-arm64.app.tar.gz` è stato scaricato in forma anonima e verificato contro il `SHA256SUMS.txt` di v0.27.0; `codesign` valido, Gatekeeper `Notarized Developer ID`, nessuna chiave di permesso nell'`Info.plist` ([prima](mac/prep.txt)). Avvio con `open -n --env HOME=<profilo di prova>`. [Stato iniziale](mac/before.txt): `current=0.27.0`, `available_version=0.27.1`; il [banner letto con Accessibilità](mac/before-ax.txt) dice «Aggiornamento Sh*ftAnything 0.27.1» e «Versione in uso: 0.27.0».

Una sola azione di Accessibilità (`AXPress`) sul pulsante **Installa** del banner alle 10:42:12 UTC ([azione](mac/action.txt), [strumento](mac/ax-install.swift)). Alle 10:43:34 `Info.plist` 0.27.1 e nuovo processo (29597 → 31130). [Dopo](mac/after.txt): CLI 0.27.1, `codesign` valido, Gatekeeper `Notarized Developer ID`, binario installato `5fffce50…` identico a quello del DMG 0.27.1 pubblicato (montato in sola lettura sul Pro), snapshot `current=0.27.1`, `up_to_date`. Processo chiuso, profilo, app e download di prova rimossi ([pulizia](mac/cleanup.txt)).

## Note

- Le catture sono solo finestre Linux, aperte e lette prima del commit ([provenienza](media-provenance.json)); per il Mac solo ricevute a testo; per Windows nessuna in questo giro.
