# Programmi senza finestra su Linux (#358, #395)

Il launcher installa da un archivio `.tar.gz` con ricevuta anche i programmi senza finestra (server, demoni). Regole, tutte provate da test e dal ciclo qui sotto:

- **«Apri» = risponde.** `GET http://127.0.0.1:<porta><percorso>` deve dare uno degli stati della ricetta entro 90 s, **e a rispondere deve essere il processo avviato dal launcher**: la porta deve essere libera prima dell'avvio, e il socket in ascolto deve essere un descrittore di quel processo (`/proc/net/tcp` e `/proc/<pid>/fd`). Un altro programma che già risponde, o che prende la porta dopo, non vale.
- **Solo loopback.** Gli argomenti della ricetta restano sempre e vengono dopo quelli dell'utente; l'utente non può ripetere un'opzione della ricetta (indirizzo, porta, cartella dei dati) né dare un indirizzo che non sia di loopback (`0.0.0.0`, `:porta`, `[::]`, un IP di rete): il lancio finisce in errore e non parte nulla.
- **Mai come amministratore.** Con UID 0 il lancio è rifiutato.
- **Si ferma.** Il processo parte in un suo gruppo, con l'output in `logs/apps/<app>.log`. Si ferma (SIGTERM, poi SIGKILL dopo 10 s) se il controllo fallisce o scade, prima di un aggiornamento o di una rimozione (che prima lo rifiutavano perché «in esecuzione»), e quando il backend del launcher si chiude. Un programma avviato da altri non si tocca e continua a bloccare aggiornamento e rimozione.
- **Interfaccia.** Il pulsante dice «Start without a window» (tradotto in tutte le lingue con menu completi) e il testo al passaggio del mouse dice che gira senza finestra, solo su `127.0.0.1:<porta>` e si ferma alla chiusura.

## Ciclo di Memos 26.11.2 → 26.11.3

Ospite QEMU/KVM Ubuntu 24.04 x64, sonda `archivi-ciclo` ([strumento/](strumento/)), nel profilo isolato, come utente normale. Passi e prove nel [lifecycle.log](memos/lifecycle.log):

1. installa la 26.11.2; apri (con il backend tenuto aperto): risponde 200 su `/healthz` ([risposta](memos/open-old-answer.txt)); `ss` mostra solo `127.0.0.1:5230` ([ascolto](memos/listen-old.txt)); chiuso il backend, **nessuno ascolta più e nessun processo resta nella cartella**;
2. aggiorna: database dell'app, file e impostazione sintetici hanno lo stesso SHA-256 (`DATA SAME after update`); apri la 26.11.3 e di nuovo chiusura che ferma;
3. lancio con `--listen 0.0.0.0:5231`: **rifiutato**, nessun ascolto su `0.0.0.0` ([prova](memos/open-refused.txt));
4. apri e rimuovi nella stessa sessione, con il servizio in funzione: la rimozione **lo ferma** e riesce; dati uguali dopo la rimozione ([prova](memos/open-remove.txt)).

SHA-256 degli archivi: uguale in `sha256sum` di un download separato, ricevuta nel codice, digest di GitHub e launcher ([hashes.tsv](memos/hashes.tsv)); il file che differisce fra le versioni è uguale a quello dell'archivio.

Codice provato: la punta di questa PR al momento dei referti (la sonda è compilata dallo stesso albero). Test: `servizio` (7 in native: UID 0, stesso processo, porta occupata, processo che prende la porta dopo, controllo fallito, arresto, chiusura), `command_line` e `Service::problem` (core), lettura dello stato HTTP.
