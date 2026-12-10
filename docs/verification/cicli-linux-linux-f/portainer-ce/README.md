# Portainer Community Edition — Linux x64, 2.45.3 → 2.45.4 (archivio `.tar.gz`, senza finestra)

Ciclo completo riuscito l'8 dicembre 2026 su VPS1 (Ubuntu 24.04 x64, utente normale, senza VM e senza sudo), con il `NativeBackend` del launcher e un profilo usa e getta. La [sonda](../strumento/archivi-ciclo-servizi.rs) è costruita dal commit `ffbe062e` (scritto nella riga `LAUNCHER` di [lifecycle.log](lifecycle.log)).

Portainer è un pannello web per i container: non ha finestra. «Apri» vuol dire che risponde: `GET http://127.0.0.1:9000/api/system/status` dà 200 con la versione in corpo: [2.45.3](open-old-answer.txt) poi [2.45.4](open-new-answer.txt), con lo stesso `InstanceID` (il programma riconosce i dati lasciati dalla versione prima). Senza Docker sul computer il pannello si apre e non ha ambienti da mostrare; la prova riguarda il ciclo del launcher, non la gestione di container.

**Tutti gli ascolti stanno su `127.0.0.1`.** Il programma apre tre porte e senza opzioni sarebbero aperte alla rete; la ricetta le sposta tutte: la web (`--bind 127.0.0.1:9000`), la HTTPS (`--bind-https 127.0.0.1:9443`) e quella del tunnel (`--tunnel-addr 127.0.0.1`, porta 8000). [listen-all-old.txt](listen-all-old.txt) e [listen-all-new.txt](listen-all-new.txt) mostrano tutti e tre i socket del processo su `127.0.0.1`; lo script fallisce se uno è altrove. I dati (database, chiavi e certificati che crea) stanno in `data/` della cartella (`--data ./data`). La ricetta non passa `--no-analytics` (è marcata obsoleta dal programma); non si è misurato quali connessioni in uscita faccia.

**Pacchetti.** `portainer-2.45.3-linux-amd64.tar.gz` (44.172.112 byte, SHA-256 `ab4ed7d5…b6a1`) e `portainer-2.45.4-linux-amd64.tar.gz` (44.210.087 byte, `785524df…c1dc`): `sha256sum` di un download separato, ricevuta nel codice, digest del launcher e digest mostrato dalla pagina della release sono uguali ([hashes.tsv](hashes.tsv)). L'archivio ha una cartella `portainer/` intorno al programma e a `public/`; il programma è diverso fra le due versioni e l'installato è uguale a quello dell'archivio.

**Cosa si è visto, nell'ordine** ([lifecycle.log](lifecycle.log)):
1. Installa la 2.45.3 e aprila: solo socket su `127.0.0.1`; chiuso il launcher nessuno ascolta più e nessun processo resta nella cartella.
2. Aggiorna alla 2.45.4: database, chiavi, certificati, un file dell'utente e i file sintetici fuori dall'app hanno lo stesso SHA-256 (`DATA SAME after update`, [prima](user-data-before.txt)). Riapri: stessa verifica.
3. Un avvio con `--listen 0.0.0.0:9001` è rifiutato e nessuno ascolta su `0.0.0.0` ([open-refused.txt](open-refused.txt)).
4. Rimozione a servizio fermo: i dati restano uguali (`DATA SAME after removal`).
5. **Secondo giro con la versione nuova.** Reinstalla sui dati rimasti, apri e rimuovi con il servizio acceso: la rimozione lo ferma e riesce ([open-remove.txt](open-remove.txt)). Questo giro parte dalla 2.45.4 e non dalla 2.45.3 perché Portainer 2.45.3 **rifiuta** i dati scritti dalla 2.45.4 («The database schema version does not align with the server version», uscita con codice 1: [prova](versione-vecchia-su-dati-nuovi.txt)); è il programma che protegge il proprio database, non un difetto del launcher, e il launcher lo ha detto all'utente («the program stopped on its own (exit status: 1) before it answered»).

Nessuna voce di menu ([desktop-entry.txt](desktop-entry.txt)). Nessuna immagine: non c'è finestra.
