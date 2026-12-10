# Prova dal vivo: un file per ogni chiave, e «scarica la nuova versione» (#497, strada B)

9 dic 2026, Linux (AX42), Xvfb 1440×900 senza gestore di finestre, HOME usa e getta, `dbus-run-session`. App Tauri **di debug** del ramo, costruita con
`SHIFT_LAUNCHER_UPDATE_ENDPOINT=https://127.0.0.1:18497/latest.json` e `SHIFT_UPDATE_CHECK_PROOF=1`. Server HTTPS locale (`prova-dal-vivo/server.py`,
certificato fatto per la prova). **Chiavi di prova** fatte da `tools/chiave_di_prova.py` (ID `1111111111111111` = A e `2222222222222222` = B): nessuna chiave vera.
`SHIFT_UPDATE_PROOF_PUBKEY` mette la chiave di prova al posto di quella compilata (solo build di debug). Le catture sono della sola finestra
(a Xvfb senza gestore di finestre l'app riempie lo schermo), lette una per una; nessuna è di un Mac. Script: `prova-dal-vivo/` (`prepara.py`, `prova.sh`, `clic.py`).

| Caso | Che cosa serve il server | Finestra (letta) | `launcher_update` per gli agenti |
|---|---|---|---|
| Copia con chiave A, file giusto ([cattura](it-file-giusto-aggiorna.png)) | `latest-1111111111111111.json` firmato da A | fascia «Aggiornamento Sh*ftAnything 99.0.0 · Versione in uso: 0.27.1» con «Installa» | `status: available`, `available_version: 99.0.0` |
| Copia con chiave A, file firmato dalla chiave B ([cattura](it-firma-sbagliata.png)) | `latest-1111111111111111.json` firmato da B | «Questa versione non si può aggiornare da sola: scarica la nuova versione.» + link «Apri la pagina delle release»; barra: «Controllo aggiornamenti non riuscito · questa versione non si aggiorna da sola»; nessun «Installa» | `status: error`, `error: manual_update_needed`, `releases_url`, `last_check.reason: manual` |
| Copia con chiave A, file mancante, IT ([cattura](it-file-mancante.png)) e EN ([cattura](en-file-mancante.png)) | niente per la chiave A (404); c'è solo quello della B e un vecchio `latest.json` | lo stesso messaggio e il link, in italiano e in inglese («This version cannot update itself: download the new version.» / «Open the releases page») | come sopra |
| Copia con chiave B, stesso server del caso precedente | `latest-2222222222222222.json` firmato da B | offre la 99.0.0, come il primo caso (stessa immagine, non ripetuta) | `status: available` |
| Clic sul link ([cattura dopo il clic](it-firma-sbagliata-dopo-il-clic.png)) | | l'app chiede di aprire `https://github.com/pampa-stack/shiftanything/releases` (un `xdg-open` finto lo registra) | |

`esiti.txt`: richieste viste dal server e `launcher_update` letto da `snapshot.json` (quello che ricevono `/v1/inventory` e MCP) per ogni caso. Le due richieste
al file mancante sono il controllo del plugin e la sonda che distingue un 404 da un server in errore.

## Cosa non è provato dal vivo

- **L'installazione**: una build di debug rifiuta di installare (non è il pacchetto installato), per costruzione. «Il primo aggiorna» qui vuol dire: trova il suo file,
  riconosce la firma della sua chiave e offre l'aggiornamento. La firma che non verifica al download (stessa chiave, byte cambiati) è del plugin; la parola che ne esce è coperta
  da un test con gli errori veri del plugin (`a_signature_that_does_not_verify_is_told_apart_from_a_line_that_broke`).
- **macOS e Windows**: stesso codice, nessuna prova qui (e nessuna cattura di un Mac nel repo).
- **GitHub vero**: l'indirizzo con la chiave vera (`--check-update-channel` dà `…/releases/latest/download/latest-9BEADA6A1F5971CC.json`) non è stato letto dalla rete: il file non è ancora pubblicato (lo pubblica la release 0.28, vedi RELEASE.md).
- **Screen reader**: la fascia è già una regione `role=status`; il link ha il sottolineato per non dipendere dal colore; non provato con uno screen reader.
