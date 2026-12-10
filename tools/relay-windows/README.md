# Relay Windows A

`vmjob.sh <id> <file.ps1> [wait-secs]` invia un job e stampa l'esito senza sudo. Per una cartella diversa da quella della VM A, impostare `SHIFT_RELAY` al percorso del relay. Usare un ID nuovo per ogni job: un risultato precedente con lo stesso ID potrebbe essere letto prima della nuova esecuzione. Per la VM A usare il blocco `flock ~/lavori/vm-a.lock`.

Il server relay è un processo root e il suo avvio è fuori dal repository. La regia ha trasferito la proprietà del relay e delle sue sottocartelle a `ubuntu:ubuntu` il 10 dicembre 2026 alle 08:05 UTC. Questo client non modifica proprietà o permessi e non cambia l'utente del server.
