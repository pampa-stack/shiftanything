# Cicli Linux x64 — 7 dicembre 2026

## OpenRGB — Flatpak 1.0 → 1.1

Guest Ubuntu 24.04 x64 su AX42, utente `ubuntu`, profilo XDG isolato e Xvfb; build Tauri di questo ramo con la ricetta OpenRGB in prova. Il pacchetto è [quello comunitario Flathub](https://flathub.org/apps/org.openrgb.OpenRGB), `org.openrgb.OpenRGB`, runtime KDE 6.10. La finestra dell'app dichiara GPL-2.0; non ne è stato letto il sorgente. Le catture, lette prima del commit, sono della sola finestra ottenuta con `xwd -id`.

| Passo | Risultato |
| --- | --- |
| Installa | Il launcher installa la 1.1 per utente da Flathub ([inventario](openrgb/installato.png)). |
| Prepara la versione precedente | Nel solo profilo usa e getta Flatpak ha riattivato il commit ufficiale `047348f191eacc14aa838fd20bfbf0f6afd4111b1057778d890060f9ffe7ac99` (1.0); il record di proprietà del launcher è stato riallineato manualmente all'identità del deployment. Non è un'installazione storica naturale. |
| Apri 1.0 | Il launcher apre la finestra; la scheda Information mostra [versione 1.0](openrgb/previous.png). |
| Aggiorna | Il launcher rileva una [nuova revisione](openrgb/aggiornamento-disponibile.png) e aggiorna alla [1.1](openrgb/aggiornato.png), commit `d31fbdcf941d13968283725f010b0517f450c1a9025319deb45ec7e8a4698e33`. |
| Apri 1.1 | Il launcher apre la finestra; Information mostra [versione 1.1](openrgb/current.png). |
| Rimuovi | Dopo la chiusura dell'app il launcher rimuove il deployment ([inventario](openrgb/rimosso.png)); `flatpak info --user` non lo trova. Un file sintetico di configurazione creato prima della rimozione mantiene SHA-256 `e35292ddea1f06bfddef0b6676355ee3a4efcee908a5109c5b6394f79ad5dddd`. Non è stata verificata la sua conservazione durante l'aggiornamento. |

**Limite:** il guest non ha dispositivi RGB e l'app segnala che le regole udev non sono installate; non sono stati verificati rilevamento o controllo di hardware. La prova copre il ciclo del pacchetto e l'apertura della finestra, non la funzione hardware.
