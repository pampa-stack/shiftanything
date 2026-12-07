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

Gli altri candidati sono ancora da esaminare. Nessuna app di questo lotto è stata aggiunta al conteggio.
