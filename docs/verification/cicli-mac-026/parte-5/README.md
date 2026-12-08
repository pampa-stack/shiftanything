# Cicli Mac 0.26, parte 5

Riallineata a main244bcf36 dopo il merge #330: Mac183/Linux349/Windows115. Quattro app della parte4 restano contate; LabPlot è esclusa. Nessuna nuova qualifica in parte5. MAIN2dff autorizza Wireshark, poi un ultimo tentativo ciascuna GRASS e JASP, con pacchetti scaricati e controllati prima.

Candidate mai verificate rimaste: Wireshark4.6.10→5.0.0, GRASS8.4.2→8.5.0 e JASP0.98.8→0.99.0. **Nessuna nuova qualifica in questa preparazione.** Wireshark è stata esclusa: [preferenze fuori profilo e finestra non identificata](wireshark-stop.txt), issue#438/#439. Installazione reale dopo fix#437 verde14.159s, nessun ciclo completo. GRASS ha una sola nuova prova con predownload e SHA-256 controllato, JASP una sola ultima prova alla fine. Scribus non viene riprovata: nessuna finestra corrente AX/CG. Clipy esclusa per Accessibilità.

Si riusano [strumenti e regole della parte4](../parte-4/README.md): solo Air, una app alla volta, profilo HOME/portachiavi/Cestino privati, inventario esteso anche preferenze ByHost e .config. STOP su voci preesistenti estranee alle eccezioni esatte del MAIN; nessun clic a dialoghi di sistema. Nessuna immagine Mac e nessuna lettura del sorgente GPL/LGPL/AGPL. Le sole verifiche iniziali macOS esatte possono sparire spontaneamente entro300s come documentato e provato su LabPlot; qualunque altro dialogo ferma le aperture.

Wireshark: i due pacchetti ufficiali sono universal, firmati Developer ID e notarizzati, senza permessi rilevati nelle ricevute statiche [4.6.10](../parte-3/wireshark-4.6.10-preflight.txt) e [5.0.0](../parte-3/wireshark-5.0.0-preflight.txt). Le copie native saranno ricontrollate prima di aprirle. Si copia soltanto Wireshark.app: nessun PKG, ChmodBPF, helper privilegiato o cattura di rete viene avviato. La finestra iniziale è l'unico comportamento da verificare.

I precedenti tentativi GRASS/JASP restano [documentati](../parte-4/README.md), senza attribuire il timeout di download o gli errori del nostro osservatore alle app. Gli aggiornamenti devono provenire dal controllo normale del backend, senza versione fissata. Una qualifica richiede due vere finestre AX oppure metadata CG dello stesso PID, chiusura/rimozione e controlli finali del profilo/portachiavi.

Osservatore #439: CG presente e AX vuoto bloccano ogni azione; lettura ripetuta per massimo3s. Solo dettaglio completo della verifica esatta autorizza l’attesa spontanea; finestra scomparsa prima di identificazione, proprietario errato o pulsanti estranei restano STOP. Test ROSSO reale poi31helper verdi sull’Air; nessuna app riaperta per il fix.

GRASS esclusa prima di avvio: [download lento e documentazione del controllo Terminale](grass-gis-not-tested.md), nessuna richiesta osservata in prova. Nessuna ricetta provvisoria GRASS è mantenuta nel prodotto. Rimane il solo ultimo tentativo JASP.

Main10b541bf (#401) unita prima di JASP, conteggi183Mac/351Linux/115Windows. Se JASP supera il ciclo, la versione del referto sarà registrata anche in `verified-versions.json` con `tools/versioni_provate.py set` e controllata con `check`. Due [statiche JASP fresche](preflight.md) verdi; nessuna qualifica dedotta dalle sole statiche.
