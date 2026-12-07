# Clypra — Linux x64, 7 dicembre 2026

Su Ubuntu 24.04 x64 in guest isolato, con il backend nativo ricompilato su main `0c6b1c3f`, il ciclo AppImage ufficiale 1.9.0 → 1.9.1 ha completato installazione, apertura, aggiornamento, riapertura e rimozione. Il [log](ciclo.txt) registra versioni, dimensioni e SHA-256: ricevuta, file scaricato separatamente e digest GitHub coincidono. Un file e un'impostazione sintetici hanno conservato lo stesso hash lungo il ciclo. Non si verifica il funzionamento dell'editor o dei servizi online.

Le finestre sono state aperte sotto Xvfb con rete disattivata e le catture lette. L'app non assegnava un titolo alla finestra; il titolo temporaneo `Clypra` è stato impostato nel guest per consentire al capturatore di selezionare la finestra identificata dalla classe `Clypra`. La prima apertura mostrava la schermata iniziale e una richiesta sulle statistiche; la seconda mostrava la schermata iniziale. Le immagini non sono incluse nel repository.
