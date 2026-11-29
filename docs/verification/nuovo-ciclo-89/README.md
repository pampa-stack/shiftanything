# Issue #89: 6 app riprovate con la versione nuova

Prove del 29 novembre 2026 sul ramo `f/nuovo-ciclo-6-app-89`. Ogni ciclo usa il motore nativo del launcher (`NativeBackend`) in un profilo o in una macchina usa e getta: installa la versione già verificata, apre, aggiorna alla nuova, apre, rimuove. Ogni PNG qui sotto è stato aperto e letto.

## Cosa entra in questa PR e cosa no

| App | Piattaforma | Esito |
|---|---|---|
| GridCraft | Windows x64 | v0.20.0 provata: ricevuta MSI nuova in `crates/core/src/release.rs` |
| GridCraft | Linux x64 | v0.20.0 provata: AppImage con il digest dell'editore e il `SHA256SUMS.txt` della release, nessuna modifica al codice |
| Floorp | Linux x64 | resta alla 12.21.2: Flathub non ha la 12.21.3 (sotto) |
| Magpie | macOS arm64 | nessuna modifica: il cancello con la firma Apple della #59 accetta già la v0.1.5076 (sotto) |
| Floorp, IINA, LocalAI, OpenClaw, GridCraft, Magpie | macOS arm64 | **non provate**: lo schermo dell'Air era bloccato. Le ricevute DMG di Floorp v12.21.3, IINA v1.5.2, LocalAI v5.1.0 e OpenClaw v2026.11.11 aspettano il loro ciclo sul ramo `f/nuovo-ciclo-mac-89`; qui non entrano, così nessuna versione Mac diventa installabile senza prova |

## Hash

Sull'AX42 ho scaricato dalle release ufficiali 11 pacchetti delle 6 app e i 2 `SHA256SUMS.txt` di GridCraft, e li ho misurati sul file: [hashes-computed.tsv](hashes-computed.tsv). Tutti i 13 file coincidono, byte e SHA-256, con il digest che GitHub pubblica per l'asset ([github-digests.tsv](github-digests.tsv), letto con `gh api`). I 6 pacchetti di GridCraft coincidono anche con il `SHA256SUMS.txt` della loro release ([sha256sums-check.txt](sha256sums-check.txt)). Come sono stati fatti, il 29 novembre tra le 12:00 e le 13:20 ora italiana: download con `curl -fsSL` e misura con `stat -c %s` e `sha256sum` in una cartella usa e getta dell'AX42; `sha256sum -c --ignore-missing SHA256SUMS.txt` nella cartella di ogni versione, sempre sull'AX42; i digest con `gh api repos/<repo>/releases/tags/<tag>` dal Mac di regia. In questa PR entra solo la ricevuta di `gridcraft-0.20.0-windows-x64.msi` (50.204.672 byte, sha256 `1c257edf…`); la 0.19.1 resta, così l'aggiornamento dalla versione precedente resta provabile.

**Magpie** non riceve ricevute: dalla #59 su Mac la garanzia è la firma Apple dell'autore (`magpie_mac_asset`: file, repository e forma del tag fissi, digest dell'editore, al massimo 96 MiB; a ogni installazione team `LY7MVTUDZG` e notarizzazione). La v0.1.5076 rientra in quelle regole: `magpie-darwin-arm64.dmg` di 47.767.880 byte, tag `v0.1.5076`, digest pubblicato `54bc967b…`, uguale al file scaricato. Il ciclo dal vivo su Mac resta da fare con le altre.

**GridCraft su Mac e Linux** usa il `SHA256SUMS.txt` della release e il digest dell'editore, senza ricevuta per versione. Su Mac la v0.20.0 è quindi già accettata dal codice, anche senza ciclo: lo segnalo, il ciclo è nel ramo Mac.

## Windows x64 (VM Windows 11 sull'AX42)

GridCraft v0.19.1 → v0.20.0, 29 novembre (catture alle 12:53 e alle 13:04 ora della VM). Strumento: [shift89_windows_msi.rs](windows/shift89_windows_msi.rs), copia di `crates/native/examples/verify_windows_msi.rs` con una sola differenza: `install <tag>` fissa quella release e la installa con `InstallChosen`. Il motivo: il catalogo dal vivo ora offre subito la release più recente rivista (0.20.0), quindi l'installazione «della vecchia» con il comando normale installava la 0.20.0 (primo tentativo: lo strumento se ne è accorto ed è uscito con errore, poi lo script ha aperto quella 0.20.0 una volta; la 0.20.0 è stata rimossa prima del ciclo registrato, [log](windows/gridcraft/first-attempt-and-reset.log)). Un secondo tentativo con `InstallChosen` senza aspettare la release fissata è stato rifiutato dal launcher («the selected version isn't available yet») e non ha installato niente (in fondo allo stesso log). Issue per lo strumento del repo: #103. Passi: [common.ps1](windows/common.ps1), [step-a.ps1](windows/step-a.ps1), [step-b.ps1](windows/step-b.ps1), [step-c.ps1](windows/step-c.ps1); catture via QMP con [qmpshot.py](windows/qmpshot.py). [Log](windows/gridcraft/cycle.log).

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

## Cosa non è provato

- Tutto il lato Mac (sopra).
- Funzioni delle app oltre l'apertura.
- Intel Mac, Linux ARM, Windows ARM.
