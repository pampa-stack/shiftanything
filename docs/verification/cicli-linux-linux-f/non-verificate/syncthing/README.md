# Syncthing v2.2.0 — non verificata: apre porte fuori dal loopback

Il pacchetto c'è e funziona: `syncthing-linux-amd64-v2.2.0.tar.gz` (14.369.964 byte, SHA-256 `7482a957…dcda4`, uguale al digest della pagina della release), con la v2.1.7 come versione precedente. Il programma risponde sull'interfaccia: `syncthing serve --gui-address=http://127.0.0.1:8384` dà 200 su `/` e `/rest/noauth/health`.

Ma il launcher mette i programmi senza finestra **solo su `127.0.0.1`** ([regole](../../../cicli-linux-linux-e/programmi-senza-finestra.md)), e Syncthing non lo permette con le sue opzioni: l'indirizzo dell'interfaccia si sposta, quello di sincronizzazione no. [ascolto.txt](ascolto.txt) mostra, 14 secondi dopo l'avvio, `*:22000` in TCP e UDP (porta di sincronizzazione) e `0.0.0.0:21027` / `[::]:21027` (scoperta locale), più 40 socket UDP su porte casuali di `0.0.0.0`; [log-avvio.txt](log-avvio.txt) mostra che di default parla anche con i server di scoperta e i relay pubblici di Syncthing. Cambiare questi ascolti vuol dire scrivere il file di configurazione del programma, che la ricetta non può fare. Esclusa: aprirebbe il computer alla rete senza che l'utente lo sappia.

Misura fatta l'8 dicembre 2026 su VPS1, in una cartella a parte, con la v2.2.0 e un indirizzo dell'interfaccia sul loopback. Nessun sorgente letto.
