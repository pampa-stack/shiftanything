# Cicli Linux — lotto linux-f (app «n–z», 8 dicembre 2026)

**Tre app con ciclo di pacchetto verificato su Ubuntu 24.04 x64**, tutte da Flathub: il `NativeBackend` del launcher ha installato la revisione corrente, l'ha riportata alla precedente firmata, l'ha aperta, aggiornata, riaperta e rimossa; un file e un'impostazione sintetici hanno lo stesso SHA-256 dopo ogni passo (righe `DATA` in `lifecycle.log`) e anche un file nel profilo dell'app. Le firme dei commit sono controllate con la chiave Flathub; Flathub non pubblica `SHA256SUMS`, quindi il riscontro è il commit OSTree firmato. Prova ripetuta sul codice delle ricette come arriva in `main` (commit `a8169a73`: dopo, la PR ha solo unito `main` e aggiunto questi referti, senza toccare ricette né catalogo); il commit della sonda è scritto in ogni `lifecycle.log` (`PROBE sha256 … commit …`).

| App | Ciclo | Referto |
|---|---|---|
| Wireshark | 4.6.10 → 5.0.0 | [referto](wireshark/README.md) |
| OpenRGB | 1.0 → 1.1 | [referto](openrgb/README.md) |
| Yubico Authenticator | 7.4.0 → 7.4.1 | [referto](yubico-authenticator/README.md) (nuova riga `distribution` nel catalogo) |

Non verificate: [Yakuake](non-verificate/yakuake/README.md) (esce con codice 139 senza il servizio `kglobalaccel` di KDE); le altre escluse, col motivo, in [non-verificate/escluse](non-verificate/escluse/README.md).

**L'obiettivo di almeno 10 app nuove non è raggiungibile con le iniziali «n–z»**: delle 55 schede desktop non verificate, 4 hanno un pacchetto Linux x64 che il launcher può installare (tutte Flathub), una è esclusa per runtime a fine vita (Speech Note) e una non si apre (Yakuake). Il conteggio di `release-notes.py` passa da 334 a 337 app Linux.

Strumento e limiti: [strumento](strumento/README.md). I referti non contengono immagini fatte sui Mac. Nessun sorgente letto: sono tutte GPL o BSD e si è descritto solo ciò che si vede.

## Parte 3 (9 dicembre 2026): programmi senza finestra «n–z»

**Due app nuove, entrambe server senza finestra installati da un archivio `.tar.gz` con ricevuta**, con il meccanismo delle PR #395 e #396 («apri» = risponde su `127.0.0.1`, [regole](../cicli-linux-linux-e/programmi-senza-finestra.md)). Ciclo nativo completo (installa la versione precedente, apri, aggiorna, riapri, rifiuto di un indirizzo di rete, rimuovi a servizio fermo, reinstalla e rimuovi a servizio acceso), con dati dell'utente uguali (SHA-256) dopo l'aggiornamento e dopo la rimozione. I log portano il commit del launcher da cui è costruita la sonda (riga `LAUNCHER` di ogni `lifecycle.log`: `ffbe062e`).

| App | Ciclo | Porta e percorso | Referto |
|---|---|---|---|
| Navidrome | v0.64.2 → v0.65.0 | 4533 `/ping` → 200 | [referto](navidrome/README.md) |
| Portainer Community Edition | 2.45.3 → 2.45.4 | 9000 `/api/system/status` → 200 (e 9443, 8000 su loopback) | [referto](portainer-ce/README.md) |

Provate e non accreditate: [Syncthing](non-verificate/syncthing/README.md) (apre `*:22000` e la scoperta locale: non si può tenere sul solo loopback). Escluse dalla sola lettura dei pacchetti, col motivo, in [escluse](non-verificate/escluse/README.md). Linux x64 verificate: 341 → 343. Anche qui l'obiettivo di 10 non si raggiunge con «n–z». Le release si sono lette dalle pagine web, mai dall'API GitHub; il digest di ogni archivio è la stessa cifra in quattro fonti ([hashes.tsv](navidrome/hashes.tsv)). Strumenti: [strumento](strumento/).
