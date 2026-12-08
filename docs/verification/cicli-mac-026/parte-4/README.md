# Cicli Mac 0.26, parte 4

Il MAIN ha riaperto le prove alle12:35UTC dell’8 dicembre, dopo la prova updater. Una sola app alla volta, solo app mai verificate, HOME/portachiavi/Cestino privati. Nessun tocco a ShiftAnything installato o al suo profilo. Nessuna immagine Mac: soltanto testo AX. Una finestra di sistema ferma la prova, senza clic o risposta.

Inventario A prima/durante/dopo: preferenze anche ByHost, Application Support, Caches, Saved Application State, HTTPStorages, WebKit e `~/.config`. Voci preesistenti modificate o rimosse: STOP. Le nuove voci vengono tutte salvate e verificate prima di rimuovere soltanto gli esatti percorsi pianificati; ricontrollo dopo10s. Il metodo non è una sandbox e non osserva le modifiche dentro directory già presenti.

## Eccezione precisa per gli elementi recenti di macOS

Dopo lo STOP OpenRA, il MAIN (`msg_8d058d3f73c2`) autorizza **soltanto** la cartella reale `~/Library/Application Support/com.apple.sharedfilelist` e i suoi file: `sharedfilelistd` aggiorna gli elementi recenti quando LaunchServices apre una app. Una modifica osservata a questa voce già esistente viene registrata come **«modificata dal sistema, non toccata»**. Il helper non ne legge i valori, non cancella e non ripristina nulla. Non si attribuisce la scrittura alla app provata.

L’eccezione usa il percorso dell’account reale, non il suo prefisso né un nome simile. Symlink, cartelle omonime in altre radici e rimozione della voce restano STOP. Una nuova cartella degli elementi recenti non viene salvata o rimossa automaticamente: STOP. Le altre eccezioni ai soli plist Apple già approvate sono in `system_preferences.py`; ogni altra voce preesistente cambiata resta STOP. Lo snapshot attuale osserva la cartella al primo livello: la funzione di policy riconosce anche i suoi file, ma non aggiunge una scansione ricorsiva dei contenuti personali.

Due casi nuovi falliscono sulla vecchia versione del helper; la suite aggiornata richiede anche conservazione dei file sintetici, rifiuto di nomi vicini/symlink/altre radici, STOP per rimozione e per cartella nuova. Le fixture sono nostre, sotto cartelle temporanee; nessun test tocca una Library personale.

La ripresa OpenRA riparte dall’inizio con baseline nuova soltanto dopo questa decisione del MAIN e il passaggio dei test. I tentativi falliti restano nel referto. Una qualifica richiede installazione precedente, apertura AX, aggiornamento normale senza scelta della versione, nuova apertura AX, chiusura/rimozione e controlli finali del profilo/portachiavi.

Verifica Air: [due regressioni rosse sulla vecchia policy](sharedfilelist-red.txt), [24 casi cleanup verdi](sharedfilelist-green.txt) e [22 casi keychain/guardia verdi](sharedfilelist-keychain-green.txt). Nessuna apertura reale durante questi test sintetici.
