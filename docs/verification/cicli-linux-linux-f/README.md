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
