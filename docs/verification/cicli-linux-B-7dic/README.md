# Cicli Linux B — 7 dicembre 2026

Lavoro in corso: 14 candidati del mandato Linux B, su Ubuntu 24.04 x64 in un guest separato. Un pacchetto disponibile non equivale a un ciclo verificato; le app entrano nel conteggio solo dopo installazione, apertura, aggiornamento, riapertura e rimozione verificati.

## Prime verifiche delle fonti

| App | Esito preliminare |
|---|---|
| Nimbalyst | Esclusa su indicazione del MAIN: una prova precedente non aveva ottenuto una finestra; il [referto](../cicli-linux-archivi/non-verificate/nimbalyst/riprova.txt) registra un modulo nativo mancante nella v0.84.5. Non si presume che il difetto riguardi altre versioni. |
| Sioyek | Esclusa: la prova parallela ha rilevato che il Flatpak usa `org.freedesktop.Platform 24.08`, a fine vita. |
| Meetily | La [v0.5.0](https://github.com/Zackriya-Solutions/meetily/releases/tag/v0.5.0) offre AppImage e deb amd64. Ciclo non ancora eseguito. |
| Subtitle Edit | La [v5.4.0](https://github.com/SubtitleEdit/subtitleedit/releases/tag/v5.4.0) offre archivio e Flatpak Linux x64. Ciclo non ancora eseguito. |
| Open Brush | La [2.32.0](https://github.com/icosa-foundation/open-brush/releases/tag/2.32.0) offre uno ZIP Linux; architettura e ciclo ancora da verificare. |
| Magpie | La [v0.1.4915](https://github.com/yetone/magpie/releases/tag/v0.1.4915) offre un eseguibile Linux amd64; non è ancora stabilito se sia disponibile un pacchetto nel formato richiesto. |

Gli altri candidati sono ancora da esaminare. Linux Command Library è stata aggiunta al conteggio dopo il ciclo descritto sotto.

## Linux Command Library — 4.9.1 → 4.9.2

Il 7 dicembre il `NativeBackend` ha installato l'[AppImage 4.9.1](https://github.com/SimonSchubert/LinuxCommandLibrary/releases/tag/v4.9.1), aperto la finestra, aggiornato alla [4.9.2](https://github.com/SimonSchubert/LinuxCommandLibrary/releases/tag/v4.9.2), riaperto e rimosso l'app in Ubuntu 24.04 x64. Il file sintetico nel profilo è rimasto dopo aggiornamento e rimozione; la prova non verifica una modifica delle impostazioni dell'app. Il backend ha verificato dimensioni e SHA-256 dei file installati e l'assenza del record e della voce menu dopo la rimozione. [Hash](linux-command-library/hashes.tsv) · [Installazione e primo tentativo](linux-command-library/install-e-prima-cattura.log) · [Ripresa, aggiornamento e rimozione](linux-command-library/lifecycle.log) · [Voce menu](linux-command-library/desktop-entry.txt).

Le [finestre](linux-command-library/previous.png) [prima e dopo](linux-command-library/current.png) mostrano la stessa schermata; la versione è dimostrata dal record e dagli hash, non dal testo visibile. L'apertura era isolata con Bubblewrap senza rete e con profilo usa e getta, su Xvfb con Mesa software. Il primo tentativo di conversione della cattura XWD è fallito per un limite dello strumento di prova; dopo installazione di ImageMagick la prova è ripresa dalla versione già installata. I metadati delle due release sono stati ricostruiti dalle pagine ufficiali e dai byte scaricati: non è una prova della risposta live dell'API GitHub. Gli SHA-256 sono misurati sui download, non attribuiti a un checksum pubblicato dall'autore.
