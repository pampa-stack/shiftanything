# Issue #55: 11 app riprovate con la versione nuova

Prove del 29 novembre 2026 sul ramo `f/riprova-11-app-55`. Ogni ciclo usa il motore nativo del launcher (`NativeBackend`) in un profilo usa e getta: installa la versione già verificata, aggiorna alla nuova, apre l'app con il comando Apri del launcher, cattura la finestra, rimuove. Il file sintetico del profilo resta intatto in ogni ciclo. Ogni PNG qui sotto è stato aperto e letto.

## Hash e pesi

I pacchetti nuovi sono stati scaricati dalle release ufficiali su GitHub e misurati sul file: [hashes-computed.tsv](hashes-computed.tsv) (DMG sul MacBook Air, AppImage e MSI sull'AX42). Tutti i 16 file coincidono con il digest che GitHub pubblica per l'asset. Le ricevute nuove sono in `crates/core/src/release.rs`; le versioni vecchie restano, così l'aggiornamento dalla versione precedente resta provabile.

## Mac Apple Silicon (MacBook Air, macOS 26.6.2)

Strumenti: [shift55-cycle.rs](macos/shift55-cycle.rs) (da copiare in `crates/native/src/bin/`), [run.sh](macos/run.sh), metadati delle due versioni in [macos/packages](macos/packages). Dopo installazione e aggiornamento lo script controlla architettura ARM64, firma `codesign --deep --strict`, team Developer ID e Gatekeeper (`spctl`): tutti positivi per le 11 app. La cattura passa dal Terminale dell'Air, che ha il permesso di registrare lo schermo; una sessione ssh non ce l'ha.

| App | Versioni | Team | Cosa mostra la cattura |
|---|---|---|---|
| Blockbench | 5.2.2 → 5.2.3 | `5QMG7G7462` | [Configurazione rapida](macos/blockbench/open-new.png) |
| LightCraft | 0.21.1 → 0.22.0 | `DJ6XS33FX8` | [Libreria d'esempio e avviso «disco quasi pieno»](macos/lightcraft/open-new.png) (sull'Air restavano 14,6 GB) |
| Magpie | 0.1.5062 → 0.1.5063 | `LY7MVTUDZG` | [Get started](macos/magpie/open-new.png), con il cancello senza ricevuta (sotto) |
| Neovide | 0.17.4 → 0.17.5 | `X8CNW77992` | [Editor vuoto](macos/neovide/open-new.png), con Neovim 0.12.6 ufficiale passato come `--neovim-bin` |
| Ollama | 0.40.18 → 0.40.19 | `3MU9H2V9Y9` | [Dialogo «Move to Applications?» di Ollama](macos/ollama/open-new.png) (ritaglio dello schermo: Ollama vive nella barra dei menu e non apre una finestra) |
| OpenMausBot | 0.1.184 → 0.1.186 | `993D98NH4J` | [Avvio «Opening your workspace»](macos/openmausbot/open-new.png) |
| Orca | 1.4.280 → 1.4.281 | `6CX3WHS9HZ` | **Non provata a vista**: [finestra aperta ma nera](macos/orca/open-new.png), vedi sotto |
| OrcaSlicer | 2.5.2 → 2.5.3 | `XQK7C38HH5` | [Schermata iniziale](macos/orca-slicer/open-new.png) |
| Osaurus | 1.0.13 → 1.0.14 | `4W8QF9VR2F` | [Richiesta del portachiavi «device-key»](macos/osaurus/open-new.png): vedi sotto |
| SimpleX Chat | 7.1.4 → 7.1.5 | `5NN7GUYB6T` | [Benvenuto](macos/simplex-chat/open-new.png) |
| Super Productivity | 20.1.0 → 20.2.0 | `363FAFK383` | [Oggi](macos/super-productivity/open-new.png) |

Log di ogni ciclo: `macos/<app>/cycle.log`.

- **Orca: installata e firmata, non provata a vista.** Installazione, aggiornamento, firma, Gatekeeper, avvio e rimozione passano. La finestra di Orca 1.4.281 avviata nel profilo isolato resta nera in quattro catture (dopo 8, 40, 20 e 20 secondi, le ultime due con la finestra portata davanti). L'[elenco del window server](macos/orca/windows.txt) mostra la finestra «Orca» a schermo, 1470×840, opacità piena: esiste, ma il contenuto non è disegnato. L'elenco viene dal window server (`CGWindowListCopyWindowInfo`, [winlist.swift](macos/winlist.swift)) e non da System Events, che sull'Air avrebbe aperto una richiesta di permesso. Non so dire se dipenda dal profilo isolato o dalla cattura.
- **Osaurus.** Avviato nel profilo isolato, Osaurus chiede il suo portachiavi «device-key», che in un profilo nuovo non esiste: la cattura mostra quella richiesta con l'icona di Osaurus, non la sua interfaccia. Questa richiesta è l'avviso del portachiavi rimasto sullo schermo dell'Air durante la prova; si è chiusa con l'app.
- **Ollama.** Il server di Ollama non ha risposto su `127.0.0.1:11434` durante la prova: la cattura prova l'avvio dell'app, non il server.

### Magpie senza ricevuta per versione

Magpie pubblica una build stabile circa ogni 20 minuti (15 tra le 17:37 e le 00:12 UTC del 28-29 novembre): la v0.1.5061 chiesta dalla issue era già superata prima dell'unione. Su decisione di SHIFTANYTHING - MAIN, per Magpie su Mac la garanzia è la firma Apple dell'autore, non una ricevuta nostra:

- il cancello (`magpie_mac_asset`) accetta solo `magpie-darwin-arm64.dmg` del repository `yetone/magpie`, tag stabile `v<versione>`, URL della stessa release, digest SHA-256 dell'editore e al massimo 96 MiB; se una ricevuta esiste, peso e hash devono coincidere;
- a ogni installazione e aggiornamento il motore controlla firma Developer ID del team `LY7MVTUDZG` e notarizzazione; il test `magpie_without_a_receipt_still_needs_its_pinned_developer_team` fallisce se il controllo del team manca (provato togliendolo);
- senza quota dell'API di GitHub il digest arriva dal `SHA256SUMS` della release e il peso dal CDN di GitHub, come già per Termix.

Il ciclo è su due versioni consecutive senza ricevuta, 0.1.5062 → 0.1.5063 ([metadati](macos/magpie/packages.tsv)). La prima prova dell'aggiornamento era fallita proprio sulla strada senza quota: da lì è nata la terza correzione.

## Linux x64 (guest Ubuntu 24.04 sull'AX42)

AppImage: [shift55-appimage.rs](linux/shift55-appimage.rs), [run-appimage.sh](linux/run-appimage.sh), [xwd2png.py](linux/xwd2png.py). I metadati delle release sono stati letti sul Mac con `gh` e passati al guest, perché la quota anonima dell'API dall'AX42 è esaurita. Le aperture usano Xvfb con xfwm4; la rete non è isolata. Flatpak: lo script [after210](../pro-371-linux-after210/run.sh) con i due commit firmati da Flathub.

| App | Pacchetto | Versioni | Catture |
|---|---|---|---|
| LightCraft | AppImage | 0.21.1 → 0.22.0 | [prima](linux/lightcraft/open-old.png) · [dopo: libreria aggiornata per la 0.22](linux/lightcraft/open-new.png) |
| Neovide | AppImage | 0.17.4 → 0.17.5 | [prima](linux/neovide/open-old.png) · [dopo](linux/neovide/open-new.png) |
| Orca | AppImage | 1.4.280 → 1.4.281 | [prima](linux/orca/open-old.png) · [dopo: benvenuto](linux/orca/open-new.png) |
| OrcaSlicer | AppImage | 2.5.2 → 2.5.3 | [prima](linux/orca-slicer/open-old.png) · [dopo: dialogo dei certificati](linux/orca-slicer/open-new.png) |
| Super Productivity | Flathub | 20.1.0 → 20.2.0 | [prima](linux/super-productivity/previous.png) · [dopo](linux/super-productivity/current.png) · [firma](linux/super-productivity/current.signature.txt) |
| SimpleX Chat | Flathub | 7.1.4 → 7.1.5 | [prima](linux/simplex-chat/previous.png) · [dopo](linux/simplex-chat/current.png) · [firma](linux/simplex-chat/current.signature.txt) |
| Blockbench | Flathub | resta 5.2.2 | Flathub non ha ancora la 5.2.3: l'ultimo commit firmato è del 13 ottobre 2026. Il launcher su Linux installa ciò che Flathub serve; nessun ciclo nuovo possibile. |

- **OrcaSlicer 2.5.x** su Ubuntu ha bisogno di `libopengl0` (oltre a WebKitGTK 4.1, come nella prova del 27 novembre): senza, l'AppImage esce con «missing host OpenGL runtime library libOpenGL.so.0», e il launcher risponde comunque «avvio accettato». Nel guest è stato installato il pacchetto Ubuntu per la prova ([versione](linux/orca-slicer/opengl-runtime.txt)) e poi tolto. La scheda non lo dice: ticket #60.
- **Neovide** usa Neovim 0.12.6 dall'archivio ufficiale, controllato con il digest.
- **Orca** lascia processi in background che citano il profilo; il launcher rifiuta giustamente di rimuovere un'AppImage in uso, quindi lo script chiude tutto ciò che è partito dal profilo prima della rimozione.

### Guasto della 0.21.0: AppImage di OrcaSlicer, MuseScore e RustDesk rifiutate

Dal 27 novembre OrcaSlicer, MuseScore (`6171874`) e RustDesk (`8bf14bb`) hanno anche una ricetta DMG per Mac. Il controllo della versione (`bind_artifact_version`) applicava il cancello DMG anche alle loro AppImage Linux e le rifiutava con «download does not match the advertised version». Il guasto è nella beta 0.21.0 pubblicata e si chiude con la 0.22. Ora il cancello DMG giudica solo i file `.dmg` (`mac_dmg_gate`); un test scorre tutto il catalogo e uno usa le ricevute vere delle tre app, e fallisce con il codice di prima. Cicli dal vivo dopo la correzione:

| App | Versioni | Catture |
|---|---|---|
| MuseScore Studio | 4.7.6 → 4.7.7 | [prima](linux/musescore/open-old.png) · [dopo](linux/musescore/open-new.png) |
| RustDesk | 1.5.1 → 1.5.3 | [prima](linux/rustdesk/open-old.png) · [dopo](linux/rustdesk/open-new.png) (ID e password monouso del guest coperti) |

## Windows x64

LightCraft 0.21.1 → 0.22.0 nel guest Windows 11 dell'AX42, 29 novembre dalle 03:16 alle 03:21 ora del Mac. Il ciclo l'ha eseguito il lavoro Windows-50, che aveva la VM, con la ricevuta di questo ramo; [log](windows/cycle.log).

| Passo | Esito |
|---|---|
| Installazione 0.21.1 | 5,7 s; MSI di 99.999.744 byte, sha256 `16b8f4e1…` |
| Aggiornamento a 0.22.0 | 7,3 s; MSI di 108.363.776 byte, sha256 `4b5aac05…`; registro e `lightcraft.exe` alla versione 0.22.0 |
| Apertura | [0.21.1](windows/open-old.png), con l'offerta di aggiornamento a 0.22.0 · [0.22.0](windows/open-new.png), finestra «LightCraft — LightCraft Library» |
| Rimozione | 1,3 s; eseguibile assente, 0 voci di disinstallazione, file sintetico in `%APPDATA%` conservato |

Nella cattura della 0.22.0, sopra «What's New», c'è il dialogo «Settings file problem»: dice che la libreria è stata aggiornata per questa versione e che la copia vecchia resta accanto come `catalog.snap.v13-0`. È il messaggio della migrazione della libreria dalla 0.21.1, non un errore di avvio; lo stesso passaggio compare su Linux.

## Cosa non è provato

- Funzioni delle app oltre l'apertura (account, modelli, stampa, messaggi).
- La finestra disegnata di Orca su Mac e l'interfaccia di Osaurus su Mac (sopra).
- Intel Mac, Linux ARM, Windows ARM.
