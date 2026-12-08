# Navidrome — Linux x64, v0.64.2 → v0.65.0 (archivio `.tar.gz`, senza finestra)

Ciclo completo riuscito l'8 dicembre 2026 su VPS1 (Ubuntu 24.04 x64, utente normale, senza VM e senza sudo), con il `NativeBackend` del launcher e un profilo usa e getta. La [sonda](../strumento/archivi-ciclo-servizi.rs) è costruita dal commit `ffbe062e` (ricette e catalogo uguali a quelli della PR; il commit è scritto in testa a [lifecycle.log](lifecycle.log), riga `LAUNCHER`).

Navidrome è un server musicale: non ha finestra. «Apri» vuol dire che risponde: `GET http://127.0.0.1:4533/ping` dà 200 ([risposta della 0.64.2](open-old-answer.txt), [della 0.65.0](open-new-answer.txt)). La ricetta lo mette su `127.0.0.1` con `--address` e tiene database, cache e plugin in `data/` della sua cartella (`--datafolder ./data`); la cartella della musica è `data/music`, che l'utente crea (finché non c'è, il programma scrive nel suo log «Scan failed» e continua a rispondere).

**Pacchetti.** `navidrome_0.64.2_linux_amd64.tar.gz` (24.712.357 byte, SHA-256 `fdd87fd1…2c53e`) e `navidrome_0.65.0_linux_amd64.tar.gz` (26.428.854 byte, `27a0509d…a3e8`). Il digest è uguale in quattro fonti: `sha256sum` di un download separato, la ricevuta nel codice, quello che il launcher usa e quello che la pagina della release mostra ([hashes.tsv](hashes.tsv), righe `DIGESTS` del log). La pagina si legge dal web (`releases/expanded_assets/<tag>`), non dall'API GitHub. Il programma dentro l'archivio è diverso fra le due versioni e l'installato è uguale, byte per byte, a quello dell'archivio (`entry-old.sha256`, `entry-new.sha256`).

**Cosa si è visto, nell'ordine** ([lifecycle.log](lifecycle.log)):
1. Installa la v0.64.2 e aprila: `ss` vede solo `127.0.0.1:4533` ([listen-old.txt](listen-old.txt); [listen-all-old.txt](listen-all-old.txt) elenca tutti i socket del processo e nessuno è fuori dal loopback). Chiuso il launcher, nessuno ascolta più e nessun processo resta nella cartella.
2. Il programma ha creato `data/navidrome.db`; si aggiunge un file di prova dell'utente. Aggiorna alla v0.65.0: il database, il file di prova, un file e un'impostazione sintetici fuori dall'app hanno lo stesso SHA-256 (`DATA SAME after update`, [prima](user-data-before.txt)). Riapri: risponde ancora, stesso controllo di ascolto e di arresto.
3. Un avvio con `--listen 0.0.0.0:4534` è rifiutato dal launcher e nessuno ascolta su `0.0.0.0` ([open-refused.txt](open-refused.txt)).
4. Rimozione a servizio fermo: i dati dell'utente restano e hanno lo stesso SHA-256 (`DATA SAME after removal`; [cosa resta](left-after-remove.txt)).
5. Reinstalla sui dati rimasti, apri e rimuovi con il servizio acceso: la rimozione lo ferma e riesce ([open-remove.txt](open-remove.txt)).

Nessuna voce di menu: il servizio non ne scrive ([desktop-entry.txt](desktop-entry.txt)). I file scritti nella cartella dopo l'installazione sono tutti in `data/` ([scritture.txt](scritture.txt)). Nessuna immagine: non c'è finestra; la prova è la risposta HTTP.

Licenza GPL-3.0: non si è letto nessun sorgente; ci si è limitati all'aiuto a riga di comando (`--help`) e a ciò che si vede in esecuzione.
