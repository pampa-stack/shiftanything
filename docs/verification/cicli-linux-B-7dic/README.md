# Cicli Linux B — 7 dicembre 2026

Lavoro in corso: 14 candidati del mandato Linux B, su Ubuntu 24.04 x64 in un guest separato. Un pacchetto disponibile non equivale a un ciclo verificato; le app entrano nel conteggio solo dopo installazione, apertura, aggiornamento, riapertura e rimozione verificati.

## Prime verifiche delle fonti

| App | Esito preliminare |
|---|---|
| Linux Command Library | Ciclo completato: vedi sotto. |
| Nimbalyst | Esclusa su indicazione del MAIN: una prova precedente non aveva ottenuto una finestra; il [referto](../cicli-linux-archivi/non-verificate/nimbalyst/riprova.txt) registra un modulo nativo mancante nella v0.84.5. Non si presume che il difetto riguardi altre versioni. |
| Sioyek | Flatpak escluso: usa `org.freedesktop.Platform 24.08`, a fine vita ([risposta del remoto](sioyek/runtime.txt)). La [release ufficiale 2.0.0](https://github.com/ahrm/sioyek/releases/tag/v2.0.0) offre anche ZIP Linux, che il launcher non installa; architettura e ciclo dello ZIP non verificati. |
| Meetily | La [v0.5.0](https://github.com/Zackriya-Solutions/meetily/releases/tag/v0.5.0) offre AppImage e deb amd64; la [v0.4.1](https://github.com/Zackriya-Solutions/meetily/releases/tag/v0.4.1) precedente non offre pacchetti Linux. Esclusa dal ciclo di aggiornamento per mancanza di una versione stabile precedente con pacchetto Linux. |
| Subtitle Edit | La [v5.4.0](https://github.com/SubtitleEdit/subtitleedit/releases/tag/v5.4.0) offre archivio e Flatpak Linux x64. Ciclo archivio completato: vedi sotto. |
| Open Brush | La [2.32.0](https://github.com/icosa-foundation/open-brush/releases/tag/2.32.0) offre uno ZIP contenente un eseguibile ELF Linux x86_64. Nell’anteprima su Xvfb/Mesa software nessuna finestra è risultata visibile dopo 90 secondi con 6 GiB; il launcher non installa ZIP Linux. Il guest non dispone di visore VR e il tentativo non distingue tale limite da un difetto dell’app. [Referto](non-verificate/open-brush/README.md). |
| OpenUtau | AppImage x64 e Flatpak disponibili; il remoto Flathub non mostra una revisione precedente, quindi il ciclo di aggiornamento non è dimostrabile con quel canale; non accreditata. |
| Restic Browser | Le release [0.3.2](https://github.com/emuell/restic-browser/releases/tag/v0.3.2) e [0.3.3](https://github.com/emuell/restic-browser/releases/tag/v0.3.3) offrono ZIP Linux con AppImage; il launcher non installa ZIP Linux, quindi il ciclo non è ancora eseguito. |
| Sunshine | La [release](https://github.com/SunshineStream/Sunshine/releases/tag/v2026.914.233613) offre deb amd64 per Ubuntu 24.04; Flathub offre due revisioni con runtime KDE 6.11. La [pagina Flathub](https://flathub.org/en/apps/dev.lizardbyte.app.Sunshine) richiede un passaggio aggiuntivo; il guest non ha hardware di cattura. Non verificata. |
| v2rayA | DEB x64 provato 2.5.16 → 2.5.17, non accreditato: il launcher non apre la pagina e non comunica la modalità lite. [Referto](non-verificate/v2raya/README.md) · [issue #288](https://github.com/pampa-stack/shiftanything/issues/288). |
| Meshroom | La [release 2025.1.0](https://github.com/alicevision/Meshroom/releases/tag/v2025.1.0) collega un archivio Linux da 14,3 GB su [Zenodo](https://zenodo.org/records/16887472); la release richiede CUDA per le funzioni indicate e il guest non ha GPU NVIDIA. Non verificata. |
| Timeshift | La [release mint22](https://github.com/linuxmint/timeshift/releases/tag/master.mint22) offre un archivio contenente il DEB amd64 26.11.2; Ubuntu 24.04 propone già `timeshift` 24.01.1. Il launcher non estrae DEB annidati e va rispettata la protezione sui pacchetti della distribuzione ([#161](https://github.com/pampa-stack/shiftanything/issues/161)); ciclo non eseguito. |
| Zoraxy | La [v3.3.5](https://github.com/tobychui/zoraxy/releases/tag/v3.3.5) offre un eseguibile Linux amd64 singolo, senza AppImage, Flatpak, deb o archivio nella release; esclusa dal lotto per mancanza di un pacchetto nel formato richiesto. |
| Magpie | La [v0.1.5910](https://github.com/yetone/magpie/releases/tag/v0.1.5910) offre un eseguibile Linux amd64 singolo, senza AppImage, Flatpak, deb o archivio nella release; esclusa dal lotto per mancanza di un pacchetto nel formato richiesto. |

Linux Command Library e Subtitle Edit sono le sole app aggiunte al conteggio dopo i cicli descritti sotto; le altre restano escluse o non verificate per i motivi indicati.

## Linux Command Library — 4.9.1 → 4.9.2

Il 7 dicembre il `NativeBackend` ha installato l'[AppImage 4.9.1](https://github.com/SimonSchubert/LinuxCommandLibrary/releases/tag/v4.9.1), aperto la finestra, aggiornato alla [4.9.2](https://github.com/SimonSchubert/LinuxCommandLibrary/releases/tag/v4.9.2), riaperto e rimosso l'app in Ubuntu 24.04 x64. Il file sintetico nel profilo è rimasto dopo aggiornamento e rimozione; la prova non verifica una modifica delle impostazioni dell'app. Il backend ha verificato dimensioni e SHA-256 dei file installati e l'assenza del record e della voce menu dopo la rimozione. [Hash](linux-command-library/hashes.tsv) · [Installazione e primo tentativo](linux-command-library/install-e-prima-cattura.log) · [Ripresa, aggiornamento e rimozione](linux-command-library/lifecycle.log) · [Voce menu](linux-command-library/desktop-entry.txt).

Le [finestre](linux-command-library/previous.png) [prima e dopo](linux-command-library/current.png) mostrano la stessa schermata; la versione è dimostrata dal record e dagli hash, non dal testo visibile. L'apertura era isolata con Bubblewrap senza rete e con profilo usa e getta, su Xvfb con Mesa software. Il primo tentativo di conversione della cattura XWD è fallito per un limite dello strumento di prova; dopo installazione di ImageMagick la prova è ripresa dalla versione già installata. I metadati delle due release sono stati ricostruiti dalle pagine ufficiali e dai byte scaricati: non è una prova della risposta live dell'API GitHub. Gli SHA-256 sono misurati sui download, non attribuiti a un checksum pubblicato dall'autore.

## Subtitle Edit — 5.3.0 → 5.4.0

Nel guest Ubuntu 24.04 x64 il NativeBackend ha installato, aperto, aggiornato, riaperto e rimosso gli archivi ufficiali. [Log](subtitle-edit/lifecycle.log) · [Titoli delle finestre](subtitle-edit/open-old-window.txt) e [dopo](subtitle-edit/open-new-window.txt) · [Cattura prima](subtitle-edit/previous.png) e [dopo](subtitle-edit/current.png). Gli hash degli archivi sono misurati sui download; il backend ha confrontato anche l'hash del programma installato con quello dell'archivio. I metadati release sono ricostruiti dalle pagine e dai byte, non da una risposta API live.

Il primo tentativo è stato [rifiutato](subtitle-edit/primo-tentativo.log) per i nomi tar `./`, problema segnalato nella #284 e corretto prima di ripetere il ciclo. Le aperture hanno usato Bubblewrap senza rete e un profilo isolato; un [file sintetico](subtitle-edit/marker.txt) nella configurazione dell'app ha mantenuto lo stesso hash fino alla rimozione. Il launcher richiede `libmpv2` e `ffmpeg`, come indicato dal produttore per le funzioni video; la riproduzione e l'editing video non sono stati provati. La compatibilità Mac già verificata resta abilitata.
