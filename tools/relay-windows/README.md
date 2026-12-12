# Relay Windows A

`vmjob.sh <id> <file.ps1> [wait-secs]` invia un job e stampa l'esito senza sudo. Per una cartella diversa da quella della VM A, impostare `SHIFT_RELAY` al percorso del relay. Usare un ID nuovo per ogni job: il client rifiuta ID non validi, job in attesa e risultati già presenti. Attendere la fine del job prima di riutilizzare un ID: il relay rimuove il job quando lo prende, prima di scrivere il risultato. Per la VM A usare il blocco `flock ~/lavori/vm-a.lock`.

Il server relay è un processo root e il suo avvio è fuori dal repository. La regia ha trasferito la proprietà del relay e delle sue sottocartelle a `ubuntu:ubuntu` il 10 dicembre 2026 alle 08:05 UTC. Questo client non modifica proprietà o permessi e non cambia l'utente del server.

Il client richiede che il server pubblichi `out/<id>` solo quando il risultato è completo. Il server attualmente in esecuzione scrive prima `out/.<id>.part` e poi lo rinomina con `os.replace`; altri server relay devono rispettare lo stesso protocollo.

Se l'attesa locale scade, il client termina con codice 1 e non cancella il job né un eventuale risultato tardivo. Il timeout non dice se il guest abbia eseguito o annullato il job: il job può essere ancora in attesa, in esecuzione o terminato. Non inviare di nuovo lo stesso ID per cercare l'esito; quando il relay pubblica il risultato completo, leggerlo direttamente con `cat -- "$R/out/ID"`, dove `R` è il percorso del relay e `ID` è l'identificativo originale. L'assenza del file non prova che il job sia stato annullato.

Il client riserva ogni ID con una directory `jobs/.vmjob-ID.lock` permanente: anche dopo un timeout o la presa in carico del job serve un ID nuovo. Il relay e le sue directory devono essere affidabili e non modificabili da altri utenti; le verifiche sui link non proteggono da modifiche concorrenti da parte dello stesso utente. Il file sorgente viene inviato integralmente: scegliere solo script destinati al guest.
