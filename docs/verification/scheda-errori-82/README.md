# #82: la scheda dice perché installare non è riuscito

Linux x86_64 (VPS1), 29 nov 2026, app costruita da questo ramo (`cargo build --locked -p shiftanything-tauri-proof`), avviata su un display virtuale Xvfb 1440×900 con un profilo temporaneo (`<app> <profilo> en --lifecycle`). Le catture sono dell'intero schermo.

| Passo | Cosa si vede |
|---|---|
| Catalogo appena aperto | Handy ha «Install» e nessun messaggio ([prima](1-prima.png)) |
| La cartella `Applications` del profilo resa non scrivibile (`chmod 555`), poi Install su Handy e Approve | Il motore chiude con `failed: couldn't use install folder …/Applications: Permission denied (os error 13)`; sotto il pulsante la scheda dice «Failed: couldn't use install folder …/Applications: Permission denied (os error 13)» ([dopo](2-installazione-fallita.png)) |
| Cartella di nuovo scrivibile, Install e Approve su Handy | Handy installata (`completed: Handy installed: 0.10.2`), pulsante «Open», nessun messaggio ([dopo](3-installazione-riuscita.png)) |

Il codice che decide il testo è lo stesso su tutti i sistemi (`frontend/activity.js`, provato da `tools/tests/test_scheda.mjs`), quindi per Windows e macOS non serve una prova a parte nella VM: cambia solo l'origine del `failed: …`, non il modo in cui la scheda lo mostra.

Non provati dal vivo:

- Una rimozione o un aggiornamento che falliscono: passano dallo stesso risultato `failed: …` per app, coperti dal test ma non ripetuti nella finestra.
- L'annuncio nella barra di stato: con un profilo temporaneo la barra mostra sempre la riga «Temporary profile …», quindi l'annuncio si vede solo con l'avvio normale. Il test copre il testo, non la barra.
- Italiano: il testo italiano è coperto dal test, la cattura è in inglese.
