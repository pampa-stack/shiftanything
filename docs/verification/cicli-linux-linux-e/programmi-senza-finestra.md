# Programmi senza finestra su Linux (#358, #395)

Il launcher installa da un archivio `.tar.gz` con ricevuta anche i programmi senza finestra (server, demoni). Regole, tutte provate da test e dal ciclo qui sotto:

- **«Apri» = risponde.** `GET http://127.0.0.1:<porta><percorso>` deve dare uno degli stati della ricetta entro 90 s, **e a rispondere deve essere il processo avviato dal launcher**: la porta deve essere libera prima dell'avvio, e il socket in ascolto deve essere un descrittore di quel processo (`/proc/net/tcp` e `/proc/<pid>/fd`). Un altro programma che già risponde, o che prende la porta dopo, non vale.
- **Solo loopback.** Gli argomenti della ricetta restano sempre e vengono dopo quelli dell'utente; l'utente non può ripetere un'opzione della ricetta (indirizzo, porta, cartella dei dati) né dare un indirizzo che non sia di loopback (`0.0.0.0`, `:porta`, `[::]`, un IP di rete): il lancio finisce in errore e non parte nulla.
- **Mai come amministratore.** Con UID 0 il lancio è rifiutato.
- **Si ferma.** Il processo parte in un suo gruppo, con l'output in `logs/apps/<app>.log`. Si ferma (SIGTERM, poi SIGKILL dopo 10 s) se il controllo fallisce o scade, prima di un aggiornamento o di una rimozione (che prima lo rifiutavano perché «in esecuzione»), e quando il backend del launcher si chiude. Un programma avviato da altri non si tocca e continua a bloccare aggiornamento e rimozione.
- **Interfaccia.** Il pulsante dice «Start without a window» (tradotto in tutte le lingue con menu completi) e il testo al passaggio del mouse dice che gira senza finestra, solo su `127.0.0.1:<porta>` e si ferma alla chiusura.

## Quattro app con ciclo verificato

Ciclo nativo (`NativeBackend`, profilo usa e getta, ospite QEMU/KVM Ubuntu 24.04 x64, utente normale, sonda [archivi-ciclo.rs](strumento/archivi-ciclo.rs)). Per ognuna, il [lifecycle.log](memos/lifecycle.log) mostra:

1. installa la versione precedente; apri con il backend tenuto aperto: risponde con lo stato atteso, `ss -ltn` mostra **solo `127.0.0.1:<porta>`** (`listen-old.txt`, `listen-new.txt`; lo script fallisce se vede un altro indirizzo); chiuso il backend **nessuno ascolta più e nessun processo resta nella cartella** (`STOPPED at close of the launcher`);
2. aggiorna: il database creato dall'app, un file e un'impostazione sintetici hanno lo stesso SHA-256 (`DATA SAME after update`); apri la nuova versione, stessa verifica di ascolto e di arresto;
3. lancio con `--listen 0.0.0.0:<porta+1>`: **rifiutato**, nessun ascolto su `0.0.0.0` (`open-refused.txt`);
4. rimozione a servizio fermo: i dati dell'app sono uguali (`DATA SAME after removal`);
5. reinstalla, apri e rimuovi nella stessa sessione con il servizio acceso: la rimozione **lo ferma** e riesce, nessuno ascolta più (`STOPPED before the removal`, `open-remove.txt`).

| App | Ciclo | Porta e percorso | Dati tenuti |
|---|---|---|---|
| Memos | 26.11.2 → 26.11.3 | 5230 `/healthz` → 200 | `data/` (SQLite) |
| Beszel | v0.21.1 → v0.21.2 | 8090 `/api/health` → 200 | `beszel_data/` |
| ezBookkeeping | v2.1.1 → v2.2.0 | 8080 `/` → 200 | `data/`, `storage/`, `conf/ezbookkeeping.ini` |
| Backrest | v1.14.0 → v1.14.1 | 9898 `/` → 200 | `data/` |

SHA-256 degli archivi: uguale in `sha256sum` di un download separato, ricevuta nel codice, digest di GitHub e launcher (`hashes.tsv` di ogni cartella); il file che differisce fra le versioni è uguale a quello dell'archivio. Nessuna finestra, quindi nessuna immagine: la prova è la risposta HTTP (`open-old-answer.txt`, `open-new-answer.txt`).

Versione provata: la punta della #396 al momento dei referti, con la sonda compilata dallo stesso albero (codice finale del meccanismo della #395 incluso). Esclusi con motivo: AdGuard Home (la prima partenza chiede l'amministratore), Casdoor (MySQL), Authelia (serve un file di configurazione), Docmost (solo Docker), Listmonk (solo beta), Certimate (ZIP); vedi [non-verificate](non-verificate/README.md).

Test: `servizio` (7 in native: UID 0, processo giusto, porta occupata, processo che prende la porta dopo, controllo fallito, arresto, chiusura), `command_line` e `Service::problem` (core), lettura dello stato HTTP.

## Nota dopo la revisione della #395 (9 dic)

Dopo i cicli la #395 ha tolto la voce di menu ai servizi (partirebbe fuori dal launcher), messo gli argomenti della ricetta
prima di quelli dell'utente, rifiutato un «--» dell'utente e fatto arrestare l'intero gruppo di processi. I file
`desktop-entry.txt` delle quattro app descrivono quindi il codice di prima: ora non c'è nessuna voce. I quattro cicli
**non sono stati rifatti** su questa punta (l'ospite è stato cancellato); i test nativi coprono le tre modifiche.
