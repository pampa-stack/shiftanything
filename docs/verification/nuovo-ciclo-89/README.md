# Issue #89: 6 app riprovate con la versione nuova

Prove del 29 novembre 2026 sul ramo `f/nuovo-ciclo-6-app-89`. Ogni ciclo usa il motore nativo del launcher (`NativeBackend`) in un profilo o in una macchina usa e getta: installa la versione già verificata, apre, aggiorna alla nuova, apre, rimuove. Ogni PNG qui sotto è stato aperto e letto.

## Hash e pesi

I 12 pacchetti sono stati scaricati dalle release ufficiali su GitHub sull'AX42 e misurati sul file: [hashes-computed.tsv](hashes-computed.tsv). Tutti coincidono con il digest che GitHub pubblica per l'asset; per GridCraft anche con il `SHA256SUMS.txt` della release (`sha256sum -c`, 3 file OK per versione). Le ricevute nuove sono in `crates/core/src/release.rs`; le vecchie restano, così l'aggiornamento dalla versione precedente resta provabile.

| App | Versione nuova | Pacchetto | Byte | SHA-256 |
|---|---|---|---|---|
| Floorp | v12.21.3 | `floorp-macOS-universal.dmg` | 263.902.666 | `455a419c…` |
| IINA | v1.5.2 | `IINA.v1.5.2.dmg` | 112.444.318 | `59f72c0c…` |
| LocalAI | v5.1.0 | `LocalAI.dmg` | 120.789.395 | `5d80bf4a…` |
| OpenClaw | v2026.11.11 | `OpenClaw-2026.11.11-arm64.dmg` | 249.192.004 | `7760af34…` |
| GridCraft | v0.20.0 | `gridcraft-0.20.0-windows-x64.msi` | 50.204.672 | `1c257edf…` |
| Magpie | v0.1.5076 | `magpie-darwin-arm64.dmg` | 47.767.880 | `54bc967b…` (nessuna ricevuta: vedi sotto) |

**Magpie** non riceve una ricevuta: dalla #59 su Mac la garanzia è la firma Apple dell'autore (`magpie_mac_asset`: file, repository e forma del tag fissi, digest dell'editore, al massimo 96 MiB; a ogni installazione team `LY7MVTUDZG` e notarizzazione). La v0.1.5076 rientra: 47.767.880 byte, tag `v0.1.5076`, digest pubblicato.

**GridCraft su Mac e Linux** usa il `SHA256SUMS.txt` della release e il digest dell'editore, senza ricevuta per versione: nessuna modifica al codice.

## Windows x64 (VM Windows 11 sull'AX42)

GridCraft v0.19.1 → v0.20.0, 29 novembre 13:00–13:05 ora della VM. Strumento: [shift89_windows_msi.rs](windows/shift89_windows_msi.rs), copia di `crates/native/examples/verify_windows_msi.rs` con una sola differenza: `install <tag>` fissa quella release e la installa con `InstallChosen`. Il motivo: il catalogo dal vivo ora offre subito la release più recente rivista (0.20.0), quindi l'installazione «della vecchia» con il comando normale installava la 0.20.0 (primo tentativo, scartato e rimosso). Passi: [common.ps1](windows/common.ps1), [step-a.ps1](windows/step-a.ps1), [step-b.ps1](windows/step-b.ps1), [step-c.ps1](windows/step-c.ps1); catture via QMP con [qmpshot.py](windows/qmpshot.py). [Log](windows/gridcraft/cycle.log).

| Passo | Esito |
|---|---|
| Installazione 0.19.1 | 5,7 s; MSI di 41.926.656 byte, sha256 `a6d8532f…`, uguale alla ricevuta |
| Apertura 0.19.1 | processo `gridcraft` FileVersion 0.19.1, finestra «Book1» ([cattura](windows/gridcraft/open-old.png)) |
| Aggiornamento a 0.20.0 | 4,7 s; MSI di 50.204.672 byte, sha256 `1c257edf…`; firma Authenticode valida, Learning Machines Inc |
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

## Mac Apple Silicon (MacBook Air)

MACOS_PENDING

## Cosa non è provato

- Funzioni delle app oltre l'apertura.
- Intel Mac, Linux ARM, Windows ARM.
