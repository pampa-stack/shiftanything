# Windows x64: cicli di installazione verso 50 app

Prove del 28 novembre 2026 nella VM Windows 11 Enterprise Evaluation x64 (build 26100) sull'AX42, la stessa delle [prove precedenti](../README.md). La VM gira in Audit Mode con l'account Administrator integrato; lo stato fuori da Audit Mode è conservato nello snapshot qcow2 `post-oobe-2026-11-28`.

Ogni ciclo usa il motore del launcher (`NativeBackend`) tramite l'esempio [`verify_windows_msi`](../../../../crates/native/examples/verify_windows_msi.rs), compilato nel guest in Release per `x86_64-pc-windows-msvc`. Nessun clic nell'interfaccia Tauri. I passi sono sempre gli stessi:

1. **Installa** la versione precedente: il runner mette in cache la release ufficiale di quel tag e il comando `Install` scarica l'MSI dalla release GitHub, ne controlla byte e SHA-256 contro la ricevuta in `crates/core/src/release.rs` e lo installa con Windows Installer.
2. Scrive un file sintetico in `%APPDATA%\ShiftQa50\<app>.txt`.
3. **Apre** l'app con il comando `Launch`; dopo 25 secondi la cattura dello schermo viene letta e il processo aperto viene registrato con la sua `FileVersion`, poi chiuso.
4. **Aggiorna** alla versione nuova con lo stesso comando `Install`, che sostituisce l'installazione Windows Installer precedente.
5. **Riapre** la versione nuova e la cattura viene letta.
6. **Rimuove** con il comando `Uninstall`; il controllo indipendente verifica che l'eseguibile non c'è più, che nessuna voce di disinstallazione punta ancora alla cartella e che il file sintetico è rimasto.

Il log completo di ogni app (`cycle.log`) riporta URL ufficiale, byte e SHA-256 di entrambi gli MSI, tempi, record di registro prima e dopo e i processi chiusi.

## Limiti dichiarati

- Il runner gira come Administrator con privilegi elevati: Windows Installer non mostra la richiesta UAC e le app si aprono con lo stesso account. Quello che vede un utente standard è nella sezione «Utente standard» in fondo.
- L'indirizzo IP dell'AX42 ha esaurito la quota anonima dell'API GitHub. La risposta JSON di ogni tag viene presa sul Mac con `gh api repos/<repo>/releases/tags/<tag>` e passata al runner (`SHIFT_WINDOWS_MSI_RELEASES`); l'MSI viene comunque scaricato dal suo URL ufficiale e confrontato con la ricevuta.
- Le due catture di una stessa app possono sembrare uguali: la versione aperta si legge nella colonna `FileVersion` del processo e nel registro.
- Deskreen CE ha aperto la richiesta di Windows Firewall «Do you want to allow public and private networks to access this app?». La finestra di Windows è rimasta aperta dopo la rimozione di Deskreen e si vede sopra le catture di SimpleX, Whispering, Meetily e VSCodium; l'app è dietro e il processo con la sua finestra è nel log. Da quel punto il passo di chiusura chiude anche questa richiesta.
- Flameshot non apre una finestra: parte nell'area di notifica di Windows. Le sue catture mostrano solo il desktop con il collegamento Flameshot; la prova che l'app gira è il processo `flameshot.exe` con `FileVersion` 14.0.0 e poi 15.0.0 nel log.
- Da QOwnNotes in poi si vede dietro le app la prima schermata di Microsoft Edge, aperta da Windows durante il lotto. Non copre le finestre delle app, che sono davanti; il ciclo di Flameshot è stato rifatto con Edge chiuso.
- Le prime catture di ScreenToGif e AniCraft erano nere perché lo schermo del guest era andato in standby. Lo standby è stato spento e i due cicli rifatti da capo.
- Licenze: Locally Uncensored è AGPL-3.0 e JASP AGPL-3.0-or-later. Il launcher scarica e installa i loro MSI ufficiali; il loro codice sorgente non è stato letto.
- JASP pesa 1,3 GB per versione e il suo aggiornamento con Windows Installer dura 935 secondi. Il primo tentativo ha superato il limite di 15 minuti del runner: il limite ora si sceglie con `SHIFT_WINDOWS_MSI_JOB_SECS` (nei cicli 3600), JASP è stato rimosso e il ciclo rifatto da capo.
- Le catture di AniCraft, Locally Uncensored e NormCap sono state rifatte con il dialogo «Sticky Keys» di Windows disattivato nel profilo di prova.

## Risultati

| App | Versioni | MSI installato per ultimo | Firma Authenticode | Cartella | Processo aperto (FileVersion) | Prove |
|---|---|---|---|---|---|---|
| VectorCraft | v0.24.0 → v0.24.1 | `vectorcraft-0.24.1-windows-x64.msi` 130.002.944 byte | Learning Machines Inc | `C:\Program Files\ArtCraft\VectorCraft` | versione dal registro | [prima](vectorcraft/open-old.png) · [dopo](vectorcraft/open-new.png) · [log](vectorcraft/cycle.log) |
| Craft Anything | v0.6.0 → v0.6.1 | `craft-anything-0.6.1-windows-x64.msi` 58.265.600 byte | Learning Machines Inc | `C:\Program Files\Craft Anything` | 0.6.0 / 0.6.1 | [prima](craft-anything/open-old.png) · [dopo](craft-anything/open-new.png) · [log](craft-anything/cycle.log) |
| FilmCraft | v0.20.0 → v0.20.1 | `filmcraft-0.20.1-windows-x64.msi` 93.388.800 byte | Learning Machines Inc | `C:\Program Files\ArtCraft\FilmCraft` | 0.20.0 / 0.20.1 | [prima](filmcraft/open-old.png) · [dopo](filmcraft/open-new.png) · [log](filmcraft/cycle.log) |
| PdfCraft | v0.21.1 → v0.22.0 | `pdfcraft-0.22.0-windows-x64.msi` 107.872.256 byte | Learning Machines Inc | `C:\Program Files\ArtCraft\PdfCraft` | 0.21.1 / 0.22.0 | [prima](pdfcraft/open-old.png) · [dopo](pdfcraft/open-new.png) · [log](pdfcraft/cycle.log) |
| EffectCraft | v0.24.1 → v0.25.1 | `effectcraft-0.25.1-windows-x64.msi` 70.451.200 byte | Learning Machines Inc | `C:\Program Files\ArtCraft\EffectCraft` | 0.24.1 / 0.25.1 | [prima](effectcraft/open-old.png) · [dopo](effectcraft/open-new.png) · [log](effectcraft/cycle.log) |
| DesignCraft | v0.20.1 → v0.21.1 | `designcraft-0.21.1-windows-x64.msi` 108.253.184 byte | Learning Machines Inc | `C:\Program Files\ArtCraft\DesignCraft` | 0.20.1 / 0.21.1 | [prima](designcraft/open-old.png) · [dopo](designcraft/open-new.png) · [log](designcraft/cycle.log) |
| FigCraft | v0.18.0 → v0.18.1 | `figcraft-0.18.1-windows-x64.msi` 81.408.000 byte | Learning Machines Inc | `C:\Program Files\ArtCraft\FigCraft` | 0.18.0 / 0.18.1 | [prima](figcraft/open-old.png) · [dopo](figcraft/open-new.png) · [log](figcraft/cycle.log) |
| DeckCraft | v0.18.1 → v0.19.1 | `deckcraft-0.19.1-windows-x64.msi` 84.463.616 byte | Learning Machines Inc | `C:\Program Files\ArtCraft\DeckCraft` | 0.18.1 / 0.19.1 | [prima](deckcraft/open-old.png) · [dopo](deckcraft/open-new.png) · [log](deckcraft/cycle.log) |
| CADCraft | v0.20.0 → v0.20.1 | `cadcraft-0.20.1-windows-x64.msi` 59.478.016 byte | Learning Machines Inc | `C:\Program Files\ArtCraft\CADCraft` | 0.20.0 / 0.20.1 | [prima](cadcraft/open-old.png) · [dopo](cadcraft/open-new.png) · [log](cadcraft/cycle.log) |
| GridCraft | v0.19.0 → v0.19.1 | `gridcraft-0.19.1-windows-x64.msi` 41.926.656 byte | Learning Machines Inc | `C:\Program Files\ArtCraft\GridCraft` | 0.19.0 / 0.19.1 | [prima](gridcraft/open-old.png) · [dopo](gridcraft/open-new.png) · [log](gridcraft/cycle.log) |
| SolidCraft | v0.51.1 → v0.51.2 | `solidcraft-0.51.2-windows-x64.msi` 182.046.720 byte | non firmato | `C:\Program Files\SolidCraft` | 0.51.1 / 0.51.2 | [prima](solidcraft/open-old.png) · [dopo](solidcraft/open-new.png) · [log](solidcraft/cycle.log) |
| NAPS2 | v8.6.0 → v8.6.1 | `naps2-8.6.1-win-x64.msi` 53.944.320 byte | NAPS2 Software | `C:\Program Files\NAPS2` | 8.6.0.0 / 8.6.1.0 | [prima](naps2/open-old.png) · [dopo](naps2/open-new.png) · [log](naps2/cycle.log) |
| OnionShare | v2.7.2 → v2.7.3 | `OnionShare-win64-2.7.3.msi` 146.554.880 byte | Lockdown Systems LLC | `C:\Program Files\OnionShare` | 2.7.2.0 / 2.7.3.0 | [prima](onionshare/open-old.png) · [dopo](onionshare/open-new.png) · [log](onionshare/cycle.log) |
| RapidRAW | v1.6.9 → v1.7.0 | `01_RapidRAW_v1.7.0_windows_x64.msi` 45.015.040 byte | non firmato | `C:\Program Files\RapidRAW` | 1.6.9 / 1.7.0 | [prima](rapidraw/open-old.png) · [dopo](rapidraw/open-new.png) · [log](rapidraw/cycle.log) |
| RustDesk | 1.5.1 → 1.5.3 | `rustdesk-1.5.3-x86_64.msi` 26.734.592 byte | PURSLANE | `C:\Program Files\RustDesk` | 1.5.1+68 / 1.5.3+71 | [prima](rustdesk/open-old.png) · [dopo](rustdesk/open-new.png) · [log](rustdesk/cycle.log) |
| Bruno | v4.3.0 → v4.4.0 | `bruno_4.4.0_x64_win.msi` 157.818.880 byte | Bruno Software Inc | `C:\Program Files\Bruno` | 4.3.0 / 4.4.0 | [prima](bruno/open-old.png) · [dopo](bruno/open-new.png) · [log](bruno/cycle.log) |
| Zulip | v5.14.2 → v5.14.3 | `Zulip-5.14.3-x64.msi` 128.995.328 byte | Kandra Labs, Inc. | `C:\Program Files\Zulip` | 5.14.2 / 5.14.3 | [prima](zulip/open-old.png) · [dopo](zulip/open-new.png) · [log](zulip/cycle.log) |
| Termix | v26.11.2 → v26.11.3 | `termix_windows_x64_msi.msi` 237.563.904 byte | Ember Swan | `C:\Program Files\Termix` | 26.11.2 / 26.11.3 | [prima](termix/open-old.png) · [dopo](termix/open-new.png) · [log](termix/cycle.log) |
| Cryptomator | 1.19.6 → 1.19.7 | `Cryptomator-1.19.7-x64.msi` 53.231.616 byte | Skymatic GmbH | `C:\Program Files\Cryptomator` | 1.19.6.6588 / 1.19.7.6591 | [prima](cryptomator/open-old.png) · [dopo](cryptomator/open-new.png) · [log](cryptomator/cycle.log) |
| ONLYOFFICE Desktop Editors | v9.3.1 → v9.4.0 | `DesktopEditors_x64.msi` 615.632.896 byte | Ascensio System SIA | `C:\Program Files\ONLYOFFICE\DesktopEditors` | 9.3.1.8 / 9.4.0.129 | [prima](onlyoffice/open-old.png) · [dopo](onlyoffice/open-new.png) · [log](onlyoffice/cycle.log) |
| Deskreen Community Edition | v3.2.15 → v3.2.16 | `deskreen-ce-3.2.16-x64.msi` 130.162.688 byte | SERVICES DE DÉVELOPPEMENT DE LOGICIELS EFFICACES | `C:\Program Files\deskreen-ce` | versione dal registro | [prima](deskreen/open-old.png) · [dopo](deskreen/open-new.png) · [log](deskreen/cycle.log) |
| SimpleX Chat | v7.1.4 → v7.1.5 | `simplex-desktop-windows-x86_64.msi` 224.718.848 byte | non firmato | `C:\Program Files\SimpleX` | 7.1.4 / 7.1.5 | [prima](simplex-chat/open-old.png) · [dopo](simplex-chat/open-new.png) · [log](simplex-chat/cycle.log) |
| Whispering | v7.9.0 → v7.11.0 | `Whispering_7.11.0_x64_en-US.msi` 23.764.992 byte | non firmato | `C:\Program Files\Whispering` | 7.9.0 / 7.11.0 | [prima](epicenter-whispering/open-old.png) · [dopo](epicenter-whispering/open-new.png) · [log](epicenter-whispering/cycle.log) |
| Meetily | v0.4.1 → v0.5.0 | `meetily_0.5.0_x64_en-US.msi` 68.816.896 byte | Zackriya Solutions Private Limited | `C:\Program Files\meetily` | 0.4.1 / 0.5.0 | [prima](meetily/open-old.png) · [dopo](meetily/open-new.png) · [log](meetily/cycle.log) |
| VSCodium | 1.143.17183 → 1.143.17232 | `VSCodium-x64-1.143.17232.msi` 186.118.144 byte | SignPath Foundation | `C:\Program Files\VSCodium` | 1.143.17183 / 1.143.17232 | [prima](vscodium/open-old.png) · [dopo](vscodium/open-new.png) · [log](vscodium/cycle.log) |
| Handy | v0.10.1 → v0.10.2 | `Handy_0.10.2_x64_en-US.msi` 32.935.936 byte | YNYNG LLC | `C:\Program Files\Handy` | 0.10.1 / 0.10.2 | [prima](handy/open-old.png) · [dopo](handy/open-new.png) · [log](handy/cycle.log) |
| Anki | 26.09.3 → 26.09.4 | `anki-26.09.4-win-x64.msi` 201.621.504 byte | Anki Software LLC | `C:\Program Files\Anki` | 26.9.3 / 26.9.4 | [prima](anki/open-old.png) · [dopo](anki/open-new.png) · [log](anki/cycle.log) |
| Audacity 4 | Audacity-4.0.1 → Audacity-4.0.2 | `audacity-win-4.0.2-x86_64.msi` 49.823.744 byte | MUSECY SM LTD | `C:\Program Files\Audacity 4\bin` | 4.0.1 / 4.0.2 | [prima](audacity/open-old.png) · [dopo](audacity/open-new.png) · [log](audacity/cycle.log) |
| MuseScore Studio | v4.7.6 → v4.7.7 | `MuseScore-Studio-4.7.7.261109195-x86_64.msi` 135.069.696 byte | MUSECY SM LTD | `C:\Program Files\MuseScore 4\bin` | versione dal registro | [prima](musescore/open-old.png) · [dopo](musescore/open-new.png) · [log](musescore/cycle.log) |
| OpenPencil | v0.16.0 → v0.17.0 | `OpenPencil_0.17.0_x64_en-US.msi` 19.308.544 byte | non firmato | `C:\Program Files\OpenPencil` | 0.16.0 / 0.17.0 | [prima](openpencil/open-old.png) · [dopo](openpencil/open-new.png) · [log](openpencil/cycle.log) |
| PDFsam Basic | v6.0.10 → v6.0.11 | `pdfsam-basic-6.0.11-windows-x64.msi` 96.948.224 byte | Sober Lemur S.r.l. | `C:\Program Files\PDFsam Basic` | 6.0.10 / 6.0.11 | [prima](pdfsam-basic/open-old.png) · [dopo](pdfsam-basic/open-new.png) · [log](pdfsam-basic/cycle.log) |
| Atomic Chat | v2.4.7 → v2.5.2 | `Atomic.Chat_2.5.2_x64_en-US.msi` 257.912.832 byte | AtomicMail Systems OU | `C:\Program Files\Atomic Chat` | 2.4.7 / 2.5.2 | [prima](atomic-chat/open-old.png) · [dopo](atomic-chat/open-new.png) · [log](atomic-chat/cycle.log) |
| QOwnNotes | v26.11.15 → v26.11.16 | `QOwnNotes.msi` 39.235.584 byte | non firmato | `C:\Program Files\QOwnNotes` | versione dal registro | [prima](qownnotes/open-old.png) · [dopo](qownnotes/open-new.png) · [log](qownnotes/cycle.log) |
| Drawpile | 2.3.0 → 2.3.1 | `Drawpile-2.3.1-x86_64.msi` 25.268.224 byte | SignPath Foundation | `C:\Program Files\Drawpile` | 2.3.0.99 / 2.3.1.99 | [prima](drawpile/open-old.png) · [dopo](drawpile/open-new.png) · [log](drawpile/cycle.log) |
| Flameshot | v14.0.0 → v15.0.0 | `Flameshot-15.0.0-win64.msi` 19.062.784 byte | SignPath Foundation | `C:\Program Files\Flameshot\bin` | 14.0.0 / 15.0.0 | [prima](flameshot/open-old.png) · [dopo](flameshot/open-new.png) · [log](flameshot/cycle.log) |
| nomacs | 3.22.4 → 3.22.5 | `nomacs-setup-x64.msi` 48.074.752 byte | non firmato | `C:\Program Files\nomacs\bin` | 3.22.4 / 3.22.5 | [prima](nomacs/open-old.png) · [dopo](nomacs/open-new.png) · [log](nomacs/cycle.log) |
| Qalculate! (GTK) | v5.11.0 → v5.12.0 | `qalculate-5.12.0-x64.msi` 70.448.128 byte | non firmato | `C:\Program Files\Qalculate` | versione dal registro | [prima](qalculate/open-old.png) · [dopo](qalculate/open-new.png) · [log](qalculate/cycle.log) |
| PDF Arranger | 1.13.0 → 1.14.0 | `pdfarranger-1.14.0-windows-installer.msi` 63.311.360 byte | non firmato | `C:\Program Files\PDF Arranger` | 1.13.0.0 / 1.14.0.0 | [prima](pdfarranger/open-old.png) · [dopo](pdfarranger/open-new.png) · [log](pdfarranger/cycle.log) |
| ScreenToGif | 2.43.1 → 2.43.2 | `ScreenToGif.2.43.2.Setup.x64.msi` 75.137.024 byte | N-Tech | `C:\Program Files\ScreenToGif` | 2.43.1 / 2.43.2 | [prima](screentogif/open-old.png) · [dopo](screentogif/open-new.png) · [log](screentogif/cycle.log) |
| AniCraft | v0.2.1 → v0.3.0 | `anicraft-0.3.0-windows-x64.msi` 29.470.720 byte | Learning Machines Inc | `C:\Program Files\ArtCraft\AniCraft` | 0.2.1 / 0.3.0 | [prima](anicraft/open-old.png) · [dopo](anicraft/open-new.png) · [log](anicraft/cycle.log) |
| Locally Uncensored | v3.1.2 → v3.1.3 | `Locally.Uncensored_3.1.3_x64_en-US.msi` 44.494.848 byte | non firmato | `C:\Program Files\Locally Uncensored` | 3.1.2 / 3.1.3 | [prima](locally-uncensored/open-old.png) · [dopo](locally-uncensored/open-new.png) · [log](locally-uncensored/cycle.log) |
| JASP | v0.98.8 → v0.99.0 | `JASP-0.99.0-Community.msi` 1.281.368.064 byte | JASP Services B.V. | `C:\Program Files\JASP` | versione dal registro | [prima](jasp/open-old.png) · [dopo](jasp/open-new.png) · [log](jasp/cycle.log) |

## App escluse

- **Sniffnet** 1.5.1 → 1.6.0: installazione, aggiornamento e rimozione dal motore sono riuscite, ma dopo `Launch` nessun processo Sniffnet era in esecuzione e nessuna finestra si è aperta, in nessuna delle due versioni. Non entra nel manifest e la sua ricetta MSI Windows è tolta. [Log](sniffnet-escluso.log)
- **Deskflow** 1.26.0: il suo MSI si ferma con l'errore 1603 perché richiede Microsoft Visual C++ Redistributable 14.50 già installato («Microsoft Visual C++ Redistributable v14.50 or later is required»). Un Windows appena installato non lo ha e il launcher non lo installa. Ricetta e ricevute tolte. [Log](deskflow-escluso.log)
- **NormCap** 0.6.0: installazione, apertura e rimozione dal motore sono riuscite, ma ha una sola release con MSI Windows x64, quindi l'aggiornamento non si può provare. Come OpenUtau su Linux, non entra nel manifest e la sua ricetta MSI Windows è tolta. [Prove](normcap/)

## Utente standard

Il setup del launcher costruito da `f734e24` (`ShiftAnything-0.21.0-windows-x64-setup.exe`, non firmato, SHA-256 `8886a297…6b9689`) è stato installato come `ShiftQa50`, un utente standard fuori dal gruppo Administrators. Il launcher si apre con la sua finestra vera ([cattura](utente-standard/1-launcher-aperto.png)) e lo stato del suo aggiornamento è `check_failed`, non `installation_unsupported`: la copia installata è riconosciuta e fallisce solo il server di prova della PR #17, che è spento. Dettagli in [prova.log](utente-standard/prova.log).

- **NAPS2** (MSI solo per tutto il computer): dopo «Install» e «Approve» nel launcher ([conferma](utente-standard/2-naps2-conferma.png)) Windows mostra l'UAC «Do you want to allow this app to make changes to your device?» con un nome di file a caso (`166e61c.msi`), «Verified publisher: NAPS2 Software» e «To continue, enter an admin username and password.» ([UAC](utente-standard/3-naps2-uac.png)).
- **Zulip** (MSI con doppio ambito): il launcher chiede comunque l'installazione per tutto il computer (`ALLUSERS=1`; il log di Windows Installer scrive «Modifying ALLUSERS property. Its current value is '2'. Its new value: '1'»), quindi appare la stessa richiesta UAC con «Verified publisher: Kandra Labs, Inc.» ([UAC](utente-standard/6-zulip-uac.png)).

Cosa vuol dire per chi installa: con un account standard ogni app nuova chiede nome e password di un amministratore. In questa VM l'unico amministratore è disattivato, quindi l'UAC offre solo «No». Dopo il «No» Windows Installer chiude con 1602 (annullata), non resta niente installato e il launcher torna a «Ready» con il pulsante «Install», senza dire che l'installazione non è avvenuta ([NAPS2](utente-standard/4-naps2-dopo-no.png), [Zulip](utente-standard/7-zulip-dopo-no.png)). Installazione, aggiornamento e rimozione dopo l'UAC sono provati dai cicli del runner qui sopra, che girano come amministratore.
