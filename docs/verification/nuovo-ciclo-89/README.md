# Issue #89: 6 app riprovate con la versione nuova

Prove del 29 novembre 2026 sui rami `f/nuovo-ciclo-6-app-89` (Windows e Linux, PR #102) e `f/nuovo-ciclo-mac-89b` (Mac). Ogni ciclo usa il motore nativo del launcher (`NativeBackend`) in un profilo o in una macchina usa e getta: installa la versione già verificata, apre, aggiorna alla nuova, apre, rimuove. Ogni PNG qui sotto è stato aperto e letto.

## Esito per app e piattaforma

| App | Piattaforma | Esito |
|---|---|---|
| GridCraft | Windows x64 | v0.20.0 provata (PR #102): ricevuta MSI nuova |
| GridCraft | Linux x64 | v0.20.0 provata (PR #102), nessuna modifica al codice |
| Floorp | Linux x64 | resta alla 12.21.2: Flathub non ha la 12.21.3 (sotto) |
| Floorp | macOS arm64 | v12.21.3 provata, dopo una correzione: la 12.21.3 scrive la versione del motore con due numeri (`12.21.3@161.0`) e il launcher la rifiutava |
| IINA | macOS arm64 | v1.5.2 provata |
| LocalAI | macOS arm64 | v5.1.0 provata, dopo una correzione: dalla 5.1.0 l'app si chiama `LocalAI.app` invece di `local-ai-launcher.app`. A vista si vede solo la sua richiesta del portachiavi (sotto) |
| Magpie | macOS arm64 | v0.1.5076 provata senza ricevuta (cancello con firma Apple della #59); mentre era aperta si è aggiornata da sola alla v0.1.5107 |
| OpenClaw | macOS arm64 | v2026.11.11 provata scegliendo la versione: la v2026.11.12 uscita dopo non ha un pacchetto Mac (#105) |
| GridCraft | macOS arm64 | v0.20.0 provata (#104), nessuna modifica al codice |

## Hash

Sull'AX42 ho scaricato dalle release ufficiali 11 pacchetti delle 6 app e i 2 `SHA256SUMS.txt` di GridCraft, e li ho misurati sul file: [hashes-computed.tsv](hashes-computed.tsv). Tutti i 13 file coincidono, byte e SHA-256, con il digest che GitHub pubblica per l'asset ([github-digests.tsv](github-digests.tsv), letto con `gh api`). I 6 pacchetti di GridCraft coincidono anche con il `SHA256SUMS.txt` della loro release ([sha256sums-check.txt](sha256sums-check.txt)). Come sono stati fatti, il 29 novembre tra le 12:00 e le 13:20 ora italiana: download con `curl -fsSL` e misura con `stat -c %s` e `sha256sum` in una cartella usa e getta dell'AX42; `sha256sum -c --ignore-missing SHA256SUMS.txt` nella cartella di ogni versione, sempre sull'AX42; i digest con `gh api repos/<repo>/releases/tags/<tag>` dal Mac di regia. Le ricevute nuove sono `gridcraft-0.20.0-windows-x64.msi` (PR #102) e, sul ramo Mac, i DMG di Floorp v12.21.3, IINA v1.5.2, LocalAI v5.1.0 e OpenClaw v2026.11.11; le versioni precedenti restano, così l'aggiornamento resta provabile.

**Magpie** non riceve ricevute: dalla #59 su Mac la garanzia è la firma Apple dell'autore (`magpie_mac_asset`: file, repository e forma del tag fissi, digest dell'editore, al massimo 96 MiB; a ogni installazione team `LY7MVTUDZG` e notarizzazione). La v0.1.5076 rientra in quelle regole: `magpie-darwin-arm64.dmg` di 47.767.880 byte, tag `v0.1.5076`, digest pubblicato `54bc967b…`, uguale al file scaricato, e ha passato il ciclo dal vivo (sotto).

**GridCraft su Mac e Linux** usa il `SHA256SUMS.txt` della release e il digest dell'editore, senza ricevuta per versione. Su Mac la v0.20.0 era quindi già accettata dal codice prima del ciclo (#104); il ciclo qui sotto la prova.

## Windows x64 (VM Windows 11 sull'AX42)

GridCraft v0.19.1 → v0.20.0, 29 novembre (catture alle 12:53 e alle 13:04 ora della VM). Strumento: `shift89_windows_msi.rs` ([com'era in quel ciclo](https://github.com/pampa-stack/shiftanything/blob/ebacb4ac/docs/verification/nuovo-ciclo-89/windows/shift89_windows_msi.rs); la #103 ha portato la correzione nell'esempio del repo e tolto la copia), copia di `crates/native/examples/verify_windows_msi.rs` con una sola differenza: `install <tag>` fissa quella release e la installa con `InstallChosen`. Il motivo: il catalogo dal vivo ora offre subito la release più recente rivista (0.20.0), quindi l'installazione «della vecchia» con il comando normale installava la 0.20.0 (primo tentativo: lo strumento se ne è accorto ed è uscito con errore, poi lo script ha aperto quella 0.20.0 una volta; la 0.20.0 è stata rimossa prima del ciclo registrato, [log](windows/gridcraft/first-attempt-and-reset.log)). Un secondo tentativo con `InstallChosen` senza aspettare la release fissata è stato rifiutato dal launcher («the selected version isn't available yet») e non ha installato niente (in fondo allo stesso log). Issue per lo strumento del repo: #103. Passi: [common.ps1](windows/common.ps1), [step-a.ps1](windows/step-a.ps1), [step-b.ps1](windows/step-b.ps1), [step-c.ps1](windows/step-c.ps1); catture via QMP con [qmpshot.py](windows/qmpshot.py). [Log](windows/gridcraft/cycle.log).

| Passo | Esito |
|---|---|
| Installazione 0.19.1 | 5,7 s; MSI di 41.926.656 byte. Il motore controlla byte e SHA-256 contro la ricevuta (`a6d8532f…`); la riga `VERIFIED` del log stampa il digest della release, non un hash ricalcolato nella VM (#103). L'hash calcolato sul file è quello dell'AX42 |
| Apertura 0.19.1 | processo `gridcraft` FileVersion 0.19.1, finestra «Book1» ([cattura](windows/gridcraft/open-old.png)) |
| Aggiornamento a 0.20.0 | 4,7 s; MSI di 50.204.672 byte, controllato contro la ricevuta nuova (`1c257edf…`); `gridcraft.exe` installato ha firma Authenticode valida, Learning Machines Inc |
| Apertura 0.20.0 | processo `gridcraft` FileVersion 0.20.0, finestra «Book1» ([cattura](windows/gridcraft/open-new.png)) |
| Rimozione | 1,3 s; eseguibile assente, 0 voci di disinstallazione, file sintetico in `%APPDATA%\ShiftQa89` conservato |

## Linux x64 (guest Ubuntu 24.04 usa e getta sull'AX42)

GridCraft AppImage v0.19.1 → v0.20.0. Strumento: [shift89-appimage.rs](linux/shift89-appimage.rs) e [run-appimage.sh](linux/run-appimage.sh), gli stessi della #55 con GridCraft al posto delle altre app; [xwd2png.py](linux/xwd2png.py). I metadati delle due release sono stati letti sul Mac con `gh` e passati al guest. Xvfb con xfwm4. [Log](linux/gridcraft/cycle.log).

| Passo | Esito |
|---|---|
| Installazione 0.19.1 | 0,8 s; AppImage di 50.297.336 byte, sha256 `5b1ce10a…` |
| Apertura 0.19.1 | finestra «Book1» con l'avviso di GridCraft «0.20.0 is available, v0.19.1 to 0.20.0» ([cattura](linux/gridcraft/open-old.png)) |
| Aggiornamento a 0.20.0 | 1,2 s; AppImage di 60.115.448 byte, sha256 `1dbbf8f1…` |
| Apertura 0.20.0 | finestra «Book1», senza avviso ([cattura](linux/gridcraft/open-new.png)) |
| Rimozione | voce di menu e record del launcher tolti, dati sintetici conservati |

**Floorp su Linux resta alla 12.21.2.** Il launcher su Linux installa Floorp da Flathub (`one.ablaze.floorp`), e Flathub non ha ancora la 12.21.3: l'ultimo commit firmato di `app/one.ablaze.floorp/x86_64/stable` è del 28 novembre alle 12:54 UTC (PR #200, «tag v12.21.1 → 12.21.2»), letto con `flatpak remote-info --log` nel guest il 29 novembre alle 11:13 UTC; il manifesto su GitHub scarica `v12.21.2/floorp-linux-x86_64.tar.xz`. Nessun ciclo nuovo possibile, come Blockbench nella #59.

## Mac Apple Silicon (MacBook Air, macOS 26.6.2)

29 novembre dalle 13:27 alle 14:20 ora dell'Air, dopo lo sblocco dello schermo (fino alle 13:20 era bloccato e le catture mostravano solo lo sfondo del blocco). Strumenti: [shift89-cycle.rs](macos/shift89-cycle.rs) (da copiare in `crates/native/src/bin/`), [run.sh](macos/run.sh), [winid.swift](macos/winid.swift), [winlist.swift](macos/winlist.swift), metadati delle due versioni in [macos/packages](macos/packages): gli stessi della #55, con quattro aggiunte. `SHIFT89_PIN_UPDATE=1` fa l'aggiornamento scegliendo la versione (versione fissata e `InstallChosen`, come «Scegli versione»), usato per OpenClaw e Magpie perché nel frattempo erano uscite versioni più nuove; LocalAI è trattata come le app senza finestra (cattura dello schermo intero); una cattura a schermo intero ora si salva fuori dalla cartella delle prove; la riga `VERSION AT CAPTURE` registra la versione del bundle nell'attimo della cattura. Le prime due righe `PASS OFFICIAL` di ogni log confrontano le release che lo script mette nella cache del profilo con [macos/packages](macos/packages); il confronto con GitHub è in [github-digests.tsv](github-digests.tsv). Dopo installazione e aggiornamento lo script controlla architettura ARM64, firma `codesign --deep --strict`, team Developer ID e Gatekeeper (`spctl`): tutti positivi. La cattura passa dal Terminale dell'Air, che ha il permesso di registrare lo schermo.

| App | Versioni | Team | Tempi (installa, aggiorna, rimuovi) | Cattura |
|---|---|---|---|---|
| Floorp | 12.21.2 → 12.21.3 | `DV2U35YBHT` | 47,3 s · 45,8 s · 0,1 s | [Welcome to Floorp](macos/floorp/open-new.png) |
| IINA | 1.5.1 → 1.5.2 | `67CQ77V27R` | 27,3 s · 20,1 s · 0,1 s | [Highlights in IINA v1.5.2](macos/iina/open-new.png) |
| LocalAI | 5.0.1 → 5.1.0 | `34F3GGU9A6` | 29,9 s · 22,1 s · 0,1 s | [Richiesta del portachiavi «LocalAI Launcher Key»](macos/localai/open-new.png) (ritaglio) |
| Magpie | 0.1.5061 → 0.1.5076 | `LY7MVTUDZG` | 21,3 s · 14,4 s · 0,2 s | [Get started](macos/magpie/open-new.png) (ritaglio) |
| OpenClaw | 2026.11.10 → 2026.11.11 | `FWJYW4S8P8` | 77,9 s · 73,1 s · 0,1 s | [Benvenuto in OpenClaw](macos/openclaw/open-new.png) |
| GridCraft | 0.19.1 → 0.20.0 | `DJ6XS33FX8` | 17,4 s · 24,8 s · 0,1 s | [Book1](macos/gridcraft/open-new.png) |

Log di ogni ciclo: `macos/<app>/cycle.log`. Floorp, IINA, LocalAI e GridCraft sono passati con una versione precedente dello script, non pubblicata: quella di `efa09035` con LocalAI già tra le app senza finestra, senza le righe `PIN UPDATE` e `VERSION AT CAPTURE` e con la cattura a schermo intero (usata solo da LocalAI) dentro la cartella delle prove. OpenClaw e Magpie sono stati rifatti con lo script pubblicato qui. Gli elenchi delle finestre (`windows.txt`) sono copiati dalla cartella di prova dell'Air; quello di LocalAI è vuoto perché non ha aperto finestre. La riga `CAPTURE` descrive il file originale; i PNG pubblicati sono ridimensionati a 1400 pixel sul lato lungo, tranne LocalAI, e quelli di LocalAI e Magpie sono ritagliati. Nei log dei test il percorso temporaneo è sostituito con `<tmp>`. Per OpenClaw e Magpie la riga `PIN UPDATE` segna l'aggiornamento scelto a mano e `VERSION AT CAPTURE` la versione del bundle nell'attimo della cattura.

**Catture e dati personali.** Le catture sono della sola finestra dell'app. Due sono ritagliate: LocalAI non apre finestre e lo schermo intero mostrava la scrivania dell'Air, quindi resta solo la richiesta del portachiavi; Magpie elenca nella finestra le app trovate sul computer, quindi resta la parte alta. Lo script ora salva una cattura a schermo intero fuori dalla cartella delle prove (`private-screen-<app>.png`), da ritagliare e rileggere prima di pubblicarla. In ogni ciclo il file sintetico del profilo resta intatto e la rimozione mette l'app nel Cestino del profilo.

- **Floorp 12.21.3: correzione in `crates/native/src/detect.rs`.** La 12.21.3 dichiara `CFBundleShortVersionString` = `12.21.3@161.0`: la versione del motore Firefox ha due numeri, mentre la regola ne voleva tre (`160.0.1`). L'aggiornamento era rifiutato con «the app inside isn't version 12.21.3» ([log](macos/floorp/before-fix.log)). Ora il motore può avere due o tre numeri, solo cifre; il test `reviewed_bundle_versions_match_their_publisher_tags` aggiunge `12.21.3@161.0` e quattro forme da rifiutare, e fallisce senza la correzione ([log sull'Air](macos/floorp/test-without-fix.log)).
- **LocalAI 5.1.0: correzione in `crates/core/src/curated.rs`.** Il DMG 5.1.0 contiene `LocalAI.app` (eseguibile `LocalAI`), la 5.0.1 `local-ai-launcher.app`; identificatore `io.localai.launcher`, team `34F3GGU9A6` e notarizzazione sono gli stessi ([log](macos/localai/before-fix.log)). Il nome del bundle ora è `LocalAI` e il vecchio resta tra i nomi precedenti, così si riconosce anche una 5.0.1 installata. Il test `localai_disk_images_yield_the_app_under_its_old_and_new_name` copia l'app da due immagini finte, una con `LocalAI.app` e una con `local-ai-launcher.app`, e fallisce senza la correzione con lo stesso errore visto dal vivo ([log](macos/localai/test-without-fix.log)). Il test copia su un Mac senza LocalAI installata; l'aggiornamento di una 5.0.1 già installata è provato solo dal ciclo dal vivo. Nell'aggiornamento il launcher scrive la 5.1.0 nella cartella già installata, che resta `local-ai-launcher.app` con dentro l'eseguibile `LocalAI`. Non provato: un Mac con sia `local-ai-launcher.app` sia un `LocalAI.app` messo a mano (il rilevamento troverebbe prima `LocalAI.app`, la rimozione usa il percorso del record). I nomi precedenti valgono anche per i record di disinstallazione di Windows; LocalAI non ha un MSI rivisto, quindi oggi non cambia niente.
- **LocalAI a vista.** Avviata nel profilo isolato, LocalAI 5.1.0 non apre una finestra in 60 secondi e chiede il suo portachiavi «LocalAI Launcher Key», che in un profilo nuovo non esiste: è lo stesso limite di Osaurus nella #59. La cattura ritagliata mostra quella richiesta con l'icona di LocalAI; la richiesta si è chiusa con l'app. Nessuna porta in ascolto durante la prova.
- **Magpie si aggiorna da sola.** Nell'attimo della cattura il bundle era la v0.1.5076 (`VERSION AT CAPTURE`); poco dopo, prima della rimozione, era la v0.1.5107: Magpie si aggiorna con il suo aggiornamento interno mentre è aperta. Il launcher l'ha riconosciuta e rimossa. Il primo giro si era fermato lì perché lo strumento si aspettava ancora la v0.1.5076; ora lo strumento accetta, solo per Magpie e solo se più nuova della v0.1.5076, la versione trovata e la scrive nel log (`SELF-UPDATED`).
- **OpenClaw v2026.11.12** (05:53 UTC) ha solo pacchetti Linux. L'aggiornamento normale legge quella release e non ripiega sulla v2026.11.11, quindi oggi un Mac con la 2026.11.10 non riceve la 11.11 da «Aggiorna»: issue #105. Dopo la prova macOS ha lasciato sullo schermo dell'Air la richiesta di sistema «Vuoi consentire a OpenClaw di trovare i dispositivi sulle reti locali?», non toccata.

## Cosa non è provato

- LocalAI su Mac oltre l'avvio (portachiavi del profilo isolato).
- Funzioni delle app oltre l'apertura.
- Intel Mac, Linux ARM, Windows ARM.
