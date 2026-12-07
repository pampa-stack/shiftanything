# ReadAny — Linux x64, 7 dicembre 2026

Su Ubuntu 24.04 x64 in guest isolato, con il backend nativo ricompilato su main `0c6b1c3f`, il ciclo AppImage ufficiale 1.3.6 → 1.3.7 ha completato installazione, apertura, aggiornamento, riapertura e rimozione. Il [log](ciclo.txt) registra versioni, dimensioni e SHA-256: ricevuta, file scaricato separatamente e digest GitHub coincidono. Un file e un'impostazione sintetici hanno conservato lo stesso hash lungo il ciclo.

Le finestre sono state aperte sotto Xvfb con rete disattivata; entrambe le catture lette mostravano la schermata iniziale. Il convertitore del guest è stato adattato per la profondità X11 a 32 bit (issue #311). Non sono stati aggiunti libri né provati servizi esterni; le immagini restano fuori dal repository. Nessun sorgente GPL dell'app è stato letto.
