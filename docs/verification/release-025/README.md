# Release 0.25.0 — 7 dicembre 2026

[v0.25.0](https://github.com/pampa-stack/shiftanything/releases/tag/v0.25.0) pubblicata come **Latest** alle 21:13:23 UTC. Le tre build provengono dal commit di main `deb9691aa0243792918417de5bed2242f24c8f59`, merge della [PR versione #301](https://github.com/pampa-stack/shiftanything/pull/301). Il tag creato dalla release GitHub risolve allo stesso commit; nessun tag è stato pubblicato da git.

Questo referto conserva le prove Mac, Ubuntu, Fedora e dei download pubblici. La prova updater/Edge Windows è affidata al lavoro Windows e viene consegnata nella sua PR separata: qui è verificato il pacchetto Windows, senza dichiarare conclusa quella prova dal vivo.

## Build e firme

- **Mac arm64:** compilazione solo sull'Air. Il bundle trasferito è stato firmato Developer ID e notarizzato solo sul Pro, senza ricompilarlo o ricostruirlo. Apple ha accettato app e DMG; staple, Gatekeeper e verifica della copia dal DMG riusciti. Identificativi e hash sono in [builds.json](builds.json).
- **Linux amd64:** `cargo build --locked --release -p shiftanything-tauri-proof`, quattro job, sull'AX42. DEB da `packaging/linux/local-deb.sh`; tar.gz da `packaging/package-tauri-updater.sh`. Il binario installato dalla prova updater coincide con quello della build.
- **Windows x64:** build nella VM dell'AX42 sullo stesso commit, `release-nsis.ps1 -Authenticode off`. Il setup non è firmato Authenticode; ha la firma dell'updater. Hash, dimensione e commit della ricevuta del lavoro Windows sono in [builds.json](builds.json).
- `packaging/package-tauri-updater.sh`, con `SHIFT_LAUNCHER_UPDATE_PUBKEY`, ha prodotto il manifest e le firme dei tre pacchetti updater. Verifica crittografica indipendente con `minisign-verify 0.2.5`: tre firme valide, ciascuna vincolata alla versione `0.25.0` ([risultati](signatures.txt)).

## Download anonimi e landing

Alle 21:14:33 UTC il download anonimo dell'[URL latest del manifest](https://github.com/pampa-stack/shiftanything/releases/latest/download/latest.json) ha restituito `0.25.0`, con `darwin-aarch64`, `linux-x86_64-deb` e `windows-x86_64`. Il suffisso Linux `-deb` è quello richiesto dal client 0.24.0 pubblicato, verificato con `--check-update-channel`.

Scaricati anonimamente tutti i dieci file pubblici: i nove payload coincidono con l'unico [SHA256SUMS.txt](SHA256SUMS.txt); il file dei checksum coincide byte per byte con quello locale. Prima della pubblicazione erano già stati riscaricati e verificati tutti i dieci asset della bozza, insieme al target e alle note. [Ricevuta pubblica con hash e dimensioni](public-downloads.json), [manifest pubblicato](latest.json), [metadati release](release.json).

La landing `https://promptica.it/shiftanything`, ricaricata nel browser, espone i quattro link Mac, Ubuntu, tar.gz e Windows della 0.25.0. Ciascun URL coincide con un file scaricato anonimamente e verificato sopra ([ricevuta](landing.json)). Nessuna modifica alla landing o al DNS.

## Updater Mac: 0.24.0 pubblicata → 0.25.0 pubblica

Air, profilo HOME separato, app ufficiale 0.24.0 estratta dall'archivio pubblico con SHA-256 `b2157f7c68775d7d0a1b5994bcf2028a55bed9e7b736b57d6f6184eb42723004`. Avvio desktop normale, senza opzioni che disabilitano l'updater.

Il banner e lo stato interno indicavano versione in uso 0.24.0 e aggiornamento disponibile 0.25.0 ([prima](mac/before.txt)). Un'unica azione Accessibility sul pulsante **Installa** alle 21:16:21 UTC ([ricevuta](mac/action.txt)); nessuna finestra di permesso di sistema azionata.

Il processo si è riavviato da PID 53372 a 53877. Alle 21:17:02 UTC: CLI e plist `0.25.0`, firma valida, Gatekeeper `accepted`, `source=Notarized Developer ID`, snapshot `current=0.25.0`, `idle`, `up_to_date` ([dopo](mac/after.txt)). Il nome personale del certificato è omesso dalla ricevuta pubblica. Nessuna cattura Mac. Chiuso il solo processo di prova e rimosso il solo profilo temporaneo alle 21:18:17 UTC; Air liberato.

## Updater Ubuntu: 0.24.0 pubblicata → 0.25.0 pubblica

Guest Ubuntu 24.04 x64 dell'AX42, 4 vCPU e 8 GiB, accesso come utente `ubuntu`; nessun sudo sull'host. DEB ufficiale 0.24.0 scaricato anonimamente e verificato contro SHA-256 `79827d577e1720ee765d9b0c22b3ee5c21ee5a184d9c49b4e11ee8be89b9d0a8`.

Installati `pkexec` e gli strumenti di cattura nel solo guest. Una regola polkit temporanea autorizzava esclusivamente l'utente di prova e `/usr/bin/shiftanything --install-update-deb /tmp/.tmp…/shiftanything.deb <sha256> 0.25.0`. Il percorso temporaneo, l'hash esadecimale e la versione erano vincolati. Questa prova verifica il percorso di aggiornamento reale; non verifica il dialogo di autenticazione interattiva del desktop.

Avvio normale con HOME/XDG separati su Xvfb, senza opzioni che disabilitano l'updater. [Stato iniziale](linux/before.json): `current=0.24.0`, `available_version=0.25.0`. Letta la [cattura della sola finestra prima](linux/before.png), poi un solo click con xdotool su **Installa**, alle 21:26:29 UTC ([azione](linux/action.txt)).

L'updater ha scaricato il pacchetto pubblico firmato, installato il DEB e riavviato da PID 2484 a 3468. Alle 21:27:01 UTC: `dpkg-query` e CLI `0.25.0`; snapshot `current=0.25.0`, `idle`, `up_to_date`; binario SHA-256 `6e02e9e7f3a61ed41b29122954c13b70b4403533086e5c58db5fb92d49d3847a`, uguale alla build ([ricevuta finale](linux/after.txt)). Letta la [cattura della sola finestra dopo](linux/after.png): banner sparito, catalogo 618 e Creator disponibile.

Alle 21:28:02 UTC rimossi solo processi/display, profilo, DEB scaricato e regola polkit della prova ([pulizia](linux/cleanup.txt)). Per consegna al lavoro successivo, il guest è rimasto acceso con la 0.25.0 installata e il segnale `linux-done` di zero byte.

## Portatile Fedora 43

Archivio tar.gz con lo stesso hash del file pubblicato, avviato da utente non root in un container Fedora 43, con GTK/WebKit installati e Xvfb. [Ricevuta](fedora/receipt.json) con digest dell'immagine, pacchetti e ora; container rimosso al termine.

Letta la [cattura della sola finestra reale](fedora/window.png), ridimensionata a 1190×740: catalogo 618, Creator disponibile, piè di pagina con 311 app Linux. È una prova di avvio e rendering del portatile su Fedora; non è una prova updater o di un desktop Fedora completo.

## Note e conteggi

Le [note pubblicate](release-notes.md) sono state generate con `release-notes.py` **senza `--previous`**, come release di funzioni e correzioni. Nuove verifiche rispetto alla 0.24.0: **6**, meno delle 20 previste per una release del catalogo. Totali: Mac 176 (+3), Linux 311 (+0), Windows 91 (+3); catalogo 618 schede.

Le immagini allegate documentano soltanto finestre Linux, catturate tramite ID della finestra e aperte per verifica. Sono conservate qui come evidenze del mandato di release, coerentemente con le altre cartelle di verifica del repository; nessuna immagine Mac o schermata dell'intero desktop.
