# Cicli Mac 0.26, parte 5

Base di preparazione: punta0b389de6 della parte4, cinque nuove app Mac già verificate e in revisione nella #330; nessuna di queste viene ricontata. Conteggi iniziali Mac184/Linux343/Windows108. Il ramo dipende dalla #330 e la PR ha base main.

Candidate mai verificate rimaste: Wireshark4.6.10→5.0.0, GRASS8.4.2→8.5.0 e JASP0.98.8→0.99.0. **Nessuna nuova qualifica in questa preparazione.** Wireshark viene prima; GRASS ha una sola nuova prova con predownload e SHA-256 controllato, JASP una sola ultima prova alla fine. Scribus non viene riprovata: nessuna finestra corrente AX/CG. Clipy esclusa per Accessibilità.

Si riusano [strumenti e regole della parte4](../parte-4/README.md): solo Air, una app alla volta, profilo HOME/portachiavi/Cestino privati, inventario esteso anche preferenze ByHost e .config. STOP su voci preesistenti estranee alle eccezioni esatte del MAIN; nessun clic a dialoghi di sistema. Nessuna immagine Mac e nessuna lettura del sorgente GPL/LGPL/AGPL. Le sole verifiche iniziali macOS esatte possono sparire spontaneamente entro300s come documentato e provato su LabPlot; qualunque altro dialogo ferma le aperture.

Wireshark: i due pacchetti ufficiali sono universal, firmati Developer ID e notarizzati, senza permessi rilevati nelle ricevute statiche [4.6.10](../parte-3/wireshark-4.6.10-preflight.txt) e [5.0.0](../parte-3/wireshark-5.0.0-preflight.txt). Le copie native saranno ricontrollate prima di aprirle. Si copia soltanto Wireshark.app: nessun PKG, ChmodBPF, helper privilegiato o cattura di rete viene avviato. La finestra iniziale è l'unico comportamento da verificare.

I precedenti tentativi GRASS/JASP restano [documentati](../parte-4/README.md), senza attribuire il timeout di download o gli errori del nostro osservatore alle app. Gli aggiornamenti devono provenire dal controllo normale del backend, senza versione fissata. Una qualifica richiede due vere finestre AX oppure metadata CG dello stesso PID, chiusura/rimozione e controlli finali del profilo/portachiavi.
