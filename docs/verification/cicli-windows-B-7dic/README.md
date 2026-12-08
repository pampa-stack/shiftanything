# Cicli Windows B — 8 dicembre 2026

Prove nella VM B Windows 11 x64 in Audit Mode come amministratore. Il runner ha chiuso forzatamente i processi prima di aggiornare e rimuovere; la chiusura ordinaria non è verificata. Il file sintetico è esterno ai profili reali e la sua conservazione non prova quella dei dati dell’app.

I [job](strumenti/) usano il verificatore ottenuto applicando la [patch](strumenti/verifier.patch) all’esempio del repository. Il primo job di ogni app scarica il verificatore dal relay locale della VM B; `pencil_move.ps1` definisce anche il ridimensionamento delle finestre usato da alcuni job successivi.

## Notepad Next (escluso dal conteggio Windows)

Il runtime Visual C++ non è garantito: senza di esso l’app non parte (0xC0000135). La ricetta Windows è stata ritirata; il ciclo non viene conteggiato.

Nella VM Windows 11 x64 il motore ha installato lo ZIP ufficiale [0.14](https://github.com/dail8859/NotepadNext/releases/tag/v0.14), aperto l’app, aggiornato a [0.15](https://github.com/dail8859/NotepadNext/releases/tag/v0.15), riaperto e rimosso l’app. Entrambe le finestre sono state lette ([prima](notepadnext/open-old.png), [dopo](notepadnext/open-new.png)); il [log](notepadnext/cycle.log) registra la rimozione dell’eseguibile e il medesimo SHA-256 prima e dopo del file sintetico, separato dal profilo reale. Non sono state provate altre funzioni dell’editor.

Al primo avvio mancava il runtime Visual C++ nel guest, e l’eseguibile terminava con 0xC0000135. Il runtime x64 ufficiale Microsoft 14.52.37029.0, firma valida, SHA-256 `9c02c9ed120f671b900e6b9471d890e3b2414117a7e53f4ae2e855466fa2b7c9`, è stato installato nella VM prima dell’apertura riuscita. Le misure degli ZIP sono state ripetute su host e guest; il motore ha verificato i file scaricati. Il codice sorgente GPL dell’app non è stato letto.

## Sniffnet escluso

La versione 1.5.1 è stata installata e rimossa tramite il motore, ma non ha mostrato una finestra; nel guest mancava `wpcap.dll`. Il ciclo non è verificato e non viene contato.

## Pencil2D

Il motore ha installato lo ZIP Windows x64 ufficiale [0.7.1](https://github.com/pencil2d/pencil/releases/tag/v0.7.1), aperto Pencil2D, aggiornato a [0.7.2](https://github.com/pencil2d/pencil/releases/tag/v0.7.2), riaperto e rimosso l’app. Entrambe le catture della finestra sono state lette ([prima](pencil2d/open-old.png), [dopo](pencil2d/open-new.png)); il [log](pencil2d/cycle.log) registra la rimozione dell’eseguibile e lo stesso SHA-256 prima e dopo del file sintetico, separato dal profilo reale. Non sono state provate altre funzioni dell’app. I due ZIP sono stati misurati indipendentemente su host e guest e verificati dal motore; il sorgente GPL non è stato letto.

## Ruffle escluso

Il motore ha installato 0.7.1, mostrato la finestra, aggiornato a 0.8.0 e rimosso l’app con il file sintetico invariato. Dopo l’aggiornamento la finestra della nuova versione è rimasta nera: una ripetizione senza ridimensionamento ha dato lo stesso esito. L’interfaccia 0.8.0 è comparsa invece dopo una installazione separata. Il comportamento non è sufficiente per un ciclo verificato; Ruffle non è contato. [Issue #356](https://github.com/pampa-stack/shiftanything/issues/356) · [log](ruffle/cycle.log) · [finestra dopo aggiornamento](ruffle/after-update-black.png).

## Shotcut

Il motore ha installato lo ZIP Windows x64 ufficiale [26.9.27](https://github.com/mltframework/shotcut/releases/tag/v26.9.27), aperto Shotcut, aggiornato a [26.11.15](https://github.com/mltframework/shotcut/releases/tag/v26.11.15), riaperto e rimosso l’app. Entrambe le catture della finestra sono state lette ([prima](shotcut/open-old.png), [dopo](shotcut/open-new.png)); il [log](shotcut/cycle.log) registra la rimozione dell’eseguibile e lo stesso SHA-256 prima e dopo del file sintetico, separato dal profilo reale. Non sono stati caricati o esportati video. I due ZIP sono stati misurati indipendentemente su host e guest e verificati dal motore; il sorgente GPL non è stato letto.

## Pixelorama

Il motore ha installato lo ZIP Windows x64 ufficiale [1.2.3](https://github.com/Orama-Interactive/Pixelorama/releases/tag/v1.2.3), aperto Pixelorama, aggiornato a [1.2.4](https://github.com/Orama-Interactive/Pixelorama/releases/tag/v1.2.4), riaperto e rimosso l’app. Entrambe le catture sono state lette ([prima](pixelorama/open-old.png), [dopo](pixelorama/open-new.png)); il [log](pixelorama/cycle.log) registra la rimozione dell’eseguibile e lo stesso SHA-256 prima e dopo del file sintetico, separato dal profilo reale. La chiusura forzata prima dell’aggiornamento ha prodotto una richiesta di ripristino alla riapertura, visibile nella seconda cattura; non è stata provata la conservazione di un progetto. I due ZIP sono stati misurati indipendentemente su host e guest e verificati dal motore.

## Altri candidati esclusi

**Trilium**: lo ZIP 0.107.0 usa nomi con separatori inversi, rifiutati dal controllo di sicurezza dell’estrattore; l’installazione non è avvenuta. **qView**: gli ZIP 7.0 e 7.1 hanno due cartelle radice indipendenti, incompatibili con il layout ammesso dal motore. Nessuno dei due viene contato.

## PeaZip

Il motore ha installato lo ZIP Windows x64 ufficiale [11.4.0](https://github.com/peazip/PeaZip/releases/tag/11.4.0), aperto PeaZip, aggiornato a [11.5.0](https://github.com/peazip/PeaZip/releases/tag/11.5.0), riaperto e rimosso l’app. Le due catture ([prima](peazip/open-old.png), [dopo](peazip/open-new.png)) sono identiche e costituiscono una sola prova visiva; la riapertura della 11.5.0 è registrata soltanto nel log. Il [log](peazip/cycle.log) registra la rimozione dell’eseguibile e lo stesso SHA-256 prima e dopo del file sintetico, separato dal profilo reale. Non sono stati creati o estratti archivi. I due ZIP sono stati misurati indipendentemente su host e guest e verificati dal motore; il sorgente LGPL non è stato letto.
